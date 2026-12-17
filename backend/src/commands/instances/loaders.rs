use super::*;
use crate::commands::validation::is_valid_version_token;

fn emit_version_progress(
    app_handle: &tauri::AppHandle,
    instance_name: &str,
    stage: impl Into<String>,
) {
    let _ = app_handle.emit("version-update-progress", serde_json::json!({
        "instance": instance_name,
        "stage": stage.into()
    }));
}

fn load_instance_for_loader_update(
    instance_name: &str,
    expected_loader: &str,
    loader_label: &str,
    version_value: &str,
    version_label: &str,
) -> Result<(std::path::PathBuf, Instance), String> {
    let safe_name = sanitize_instance_name(instance_name)?;

    if !is_valid_version_token(version_value, false) {
        return Err(format!("Invalid {} version format", version_label));
    }

    let instance_dir = get_instance_dir(&safe_name);

    if !instance_dir.exists() {
        return Err(format!("Instance '{}' does not exist", safe_name));
    }

    let instance_json_path = instance_dir.join("instance.json");
    let content = std::fs::read_to_string(&instance_json_path)
        .map_err(|e| e.to_string())?;

    let instance: Instance = serde_json::from_str(&content)
        .map_err(|e| e.to_string())?;

    if instance.loader.as_deref() != Some(expected_loader) {
        return Err(format!("This instance is not using {} loader", loader_label));
    }

    Ok((instance_json_path, instance))
}

fn save_instance_metadata(path: &std::path::Path, instance: &Instance) -> Result<(), String> {
    let updated_json = serde_json::to_string_pretty(instance)
        .map_err(|e| e.to_string())?;
    std::fs::write(path, updated_json)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_instance_fabric_loader(
    instance_name: String,
    fabric_version: String,
) -> Result<(), String> {
    let (instance_json_path, mut instance) = load_instance_for_loader_update(
        &instance_name,
        "fabric",
        "Fabric",
        &fabric_version,
        "fabric",
    )?;

    let minecraft_version = if instance.version.contains("fabric-loader") {
        instance.version.rsplit('-').next()
            .ok_or("Could not determine Minecraft version")?
            .to_string()
    } else {
        instance.version.clone()
    };

    let meta_dir = get_meta_dir();
    let fabric_installer = FabricInstaller::new(meta_dir)
        .map_err(|e| e.to_string())?;

    let new_fabric_version_id = fabric_installer
        .install_fabric(&minecraft_version, &fabric_version)
        .await
        .map_err(|e| e.to_string())?;

    instance.version = new_fabric_version_id;
    instance.loader_version = Some(fabric_version);

    save_instance_metadata(&instance_json_path, &instance)
}

#[tauri::command]
pub async fn update_instance_neoforge_loader(
    instance_name: String,
    neoforge_version: String,
) -> Result<(), String> {
    let (instance_json_path, mut instance) = load_instance_for_loader_update(
        &instance_name,
        "neoforge",
        "NeoForge",
        &neoforge_version,
        "NeoForge",
    )?;

    let meta_dir = get_meta_dir();
    let neoforge_installer = crate::services::neoforge::NeoForgeInstaller::new(meta_dir)
        .map_err(|e| e.to_string())?;

    let new_version_id = neoforge_installer
        .install_neoforge(&neoforge_version)
        .await
        .map_err(|e| e.to_string())?;

    instance.version = new_version_id;
    instance.loader_version = Some(neoforge_version);

    save_instance_metadata(&instance_json_path, &instance)
}

#[tauri::command]
pub async fn update_instance_forge_loader(
    instance_name: String,
    forge_full_version: String,
) -> Result<(), String> {
    let (instance_json_path, mut instance) = load_instance_for_loader_update(
        &instance_name,
        "forge",
        "Forge",
        &forge_full_version,
        "Forge",
    )?;

    let meta_dir = get_meta_dir();
    let forge_installer = crate::services::forge::ForgeInstaller::new(meta_dir)
        .map_err(|e| e.to_string())?;

    let new_version_id = forge_installer
        .install_forge(&forge_full_version)
        .await
        .map_err(|e| e.to_string())?;

    instance.version = new_version_id;
    instance.loader_version = Some(forge_full_version);

    save_instance_metadata(&instance_json_path, &instance)
}

#[tauri::command]
pub async fn update_instance_minecraft_version(
    instance_name: String,
    new_minecraft_version: String,
    app_handle: tauri::AppHandle,
) -> Result<(), String> {
    let safe_name = sanitize_instance_name(&instance_name)?;

    if !is_valid_version_token(&new_minecraft_version, true) {
        return Err("Invalid Minecraft version format".to_string());
    }

    let instance_dir = get_instance_dir(&safe_name);

    if !instance_dir.exists() {
        return Err(format!("Instance '{}' does not exist", safe_name));
    }

    let instance_json_path = instance_dir.join("instance.json");
    let content = std::fs::read_to_string(&instance_json_path)
        .map_err(|e| e.to_string())?;

    let mut instance: Instance = serde_json::from_str(&content)
        .map_err(|e| e.to_string())?;

    let meta_dir = get_meta_dir();

    emit_version_progress(
        &app_handle,
        &safe_name,
        format!("Installing Minecraft {}...", new_minecraft_version),
    );
    let installer = MinecraftInstaller::new(meta_dir.clone())
        .map_err(|e| e.to_string())?;
    installer
        .install_version(&new_minecraft_version)
        .await
        .map_err(|e| e.to_string())?;

    match instance.loader.as_deref() {
        Some("fabric") => {
            emit_version_progress(&app_handle, &safe_name, "Finding compatible Fabric loader...");
            let fabric_installer = FabricInstaller::new(meta_dir)
                .map_err(|e| e.to_string())?;
            let compatible_loader = fabric_installer
                .get_compatible_loader_for_minecraft(&new_minecraft_version)
                .await
                .map_err(|e| e.to_string())?;

            emit_version_progress(
                &app_handle,
                &safe_name,
                format!("Installing Fabric loader {}...", compatible_loader),
            );
            let new_version_id = fabric_installer
                .install_fabric(&new_minecraft_version, &compatible_loader)
                .await
                .map_err(|e| e.to_string())?;

            instance.version = new_version_id;
            instance.loader_version = Some(compatible_loader);
        }
        Some("neoforge") => {
            emit_version_progress(&app_handle, &safe_name, "Finding compatible NeoForge loader...");
            let neoforge_installer = crate::services::neoforge::NeoForgeInstaller::new(meta_dir)
                .map_err(|e| e.to_string())?;
            let compatible_loader = neoforge_installer
                .get_compatible_loader_for_minecraft(&new_minecraft_version)
                .await
                .map_err(|e| e.to_string())?;

            emit_version_progress(
                &app_handle,
                &safe_name,
                format!("Installing NeoForge loader {}...", compatible_loader),
            );
            let new_version_id = neoforge_installer
                .install_neoforge(&compatible_loader)
                .await
                .map_err(|e| e.to_string())?;

            instance.version = new_version_id;
            instance.loader_version = Some(compatible_loader);
        }
        Some("forge") => {
            emit_version_progress(&app_handle, &safe_name, "Finding compatible Forge loader...");
            let forge_installer = crate::services::forge::ForgeInstaller::new(meta_dir)
                .map_err(|e| e.to_string())?;
            let compatible_forge_ver = forge_installer
                .get_compatible_loader_for_minecraft(&new_minecraft_version)
                .await
                .map_err(|e| e.to_string())?;
            let full_version = format!("{}-{}", new_minecraft_version, compatible_forge_ver);

            emit_version_progress(
                &app_handle,
                &safe_name,
                format!("Installing Forge loader {}...", compatible_forge_ver),
            );
            let new_version_id = forge_installer
                .install_forge(&full_version)
                .await
                .map_err(|e| e.to_string())?;

            instance.version = new_version_id;
            instance.loader_version = Some(full_version);
        }
        _ => {
            instance.version = new_minecraft_version;
            instance.loader_version = None;
        }
    }

    emit_version_progress(&app_handle, &safe_name, "Updating instance metadata...");

    let natives_dir = instance_dir.join("natives");
    if natives_dir.exists() {
        std::fs::remove_dir_all(&natives_dir)
            .map_err(|e| e.to_string())?;
    }

    save_instance_metadata(&instance_json_path, &instance)?;

    emit_version_progress(&app_handle, &safe_name, "Complete!");

    Ok(())
}
