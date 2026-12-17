use crate::commands::mods::ModFileWithMetadata;
use crate::commands::validation::{sanitize_instance_name, sanitize_resourcepack_filename, sanitize_shaderpack_filename};
use crate::utils::{get_instance_dir, open_folder};

const PACK_EXTENSIONS: &[&str] = &[".zip", ".jar"];

fn list_packs(instance_name: &str, folder: &str) -> Result<Vec<String>, String> {
    let files = crate::commands::mods::list_content_files(instance_name, folder, PACK_EXTENSIONS)?;
    Ok(files.into_iter().map(|(filename, _)| filename).collect())
}

fn open_content_folder(instance_name: &str, folder: &str) -> Result<(), String> {
    let safe_name = sanitize_instance_name(instance_name)?;
    let content_dir = get_instance_dir(&safe_name).join(folder);

    if !content_dir.exists() {
        std::fs::create_dir_all(&content_dir).map_err(|e| e.to_string())?;
    }

    open_folder(content_dir).map_err(|e| e.to_string())
}

// Resource Packs

#[tauri::command]
pub async fn get_installed_resourcepacks(instance_name: String) -> Result<Vec<String>, String> {
    list_packs(&instance_name, "resourcepacks")
}

#[tauri::command]
pub async fn download_resourcepack(
    instance_name: String,
    download_url: String,
    filename: String,
    expected_sha1: Option<String>,
) -> Result<(), String> {
    let safe_name = sanitize_instance_name(&instance_name)?;
    let safe_filename = sanitize_resourcepack_filename(&filename)?;

    crate::commands::mods::download_into_content_dir(
        &safe_name,
        "resourcepacks",
        &download_url,
        &safe_filename,
        expected_sha1.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn delete_resourcepack(instance_name: String, filename: String) -> Result<(), String> {
    let safe_name = sanitize_instance_name(&instance_name)?;
    let safe_filename = sanitize_resourcepack_filename(&filename)?;

    crate::commands::mods::delete_content_file(&safe_name, "resourcepacks", "resourcepack", &safe_filename, "Resource pack")
}

#[tauri::command]
pub fn open_resourcepacks_folder(instance_name: String) -> Result<(), String> {
    open_content_folder(&instance_name, "resourcepacks")
}

// Shader Packs

#[tauri::command]
pub async fn get_installed_shaderpacks(instance_name: String) -> Result<Vec<String>, String> {
    list_packs(&instance_name, "shaderpacks")
}

#[tauri::command]
pub async fn download_shaderpack(
    instance_name: String,
    download_url: String,
    filename: String,
    expected_sha1: Option<String>,
) -> Result<(), String> {
    let safe_name = sanitize_instance_name(&instance_name)?;
    let safe_filename = sanitize_shaderpack_filename(&filename)?;

    crate::commands::mods::download_into_content_dir(
        &safe_name,
        "shaderpacks",
        &download_url,
        &safe_filename,
        expected_sha1.as_deref(),
    )
    .await
}

#[tauri::command]
pub async fn delete_shaderpack(instance_name: String, filename: String) -> Result<(), String> {
    let safe_name = sanitize_instance_name(&instance_name)?;
    let safe_filename = sanitize_shaderpack_filename(&filename)?;

    crate::commands::mods::delete_content_file(&safe_name, "shaderpacks", "shaderpack", &safe_filename, "Shader pack")
}

#[tauri::command]
pub fn open_shaderpacks_folder(instance_name: String) -> Result<(), String> {
    open_content_folder(&instance_name, "shaderpacks")
}

#[tauri::command]
pub async fn get_installed_resourcepacks_with_metadata(
    instance_name: String,
) -> Result<Vec<ModFileWithMetadata>, String> {
    crate::commands::mods::get_installed_content_with_metadata(
        instance_name,
        "resourcepacks",
        "resourcepack",
        PACK_EXTENSIONS,
        false,
    )
    .await
}

#[tauri::command]
pub async fn get_installed_shaderpacks_with_metadata(
    instance_name: String,
) -> Result<Vec<ModFileWithMetadata>, String> {
    crate::commands::mods::get_installed_content_with_metadata(
        instance_name,
        "shaderpacks",
        "shaderpack",
        PACK_EXTENSIONS,
        false,
    )
    .await
}
