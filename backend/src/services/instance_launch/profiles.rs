use super::args::process_arguments_args;
use super::*;

#[derive(Clone, Copy)]
enum OverlayLoader {
    Forge,
    NeoForge,
}

impl OverlayLoader {
    fn label(self) -> &'static str {
        match self {
            OverlayLoader::Forge => "Forge",
            OverlayLoader::NeoForge => "NeoForge",
        }
    }
}

fn lib_key(name: &str) -> Option<String> {
    let mut parts = name.split(':');
    let group = parts.next()?;
    let artifact = parts.next()?;
    Some(format!("{}:{}", group, artifact))
}

impl InstanceManager {
    pub(super) fn step_resolve_profile(
        instance_name: &str,
        version: &str,
        meta_dir: &PathBuf,
        app_handle: &tauri::AppHandle,
    ) -> Result<ResolvedProfile, Box<dyn std::error::Error>> {
        let is_fabric = version.contains("fabric-loader");
        let is_neoforge = version.starts_with("neoforge-");
        let is_forge = version.contains("-forge-");

        let versions_dir = meta_dir.join("versions").join(version);
        let json_path = versions_dir.join(format!("{}.json", version));

        if !json_path.exists() {
            let err_msg = format!("Version {} is not installed!", version);
            Self::emit_error_log(app_handle, instance_name, &err_msg);
            return Err(err_msg.into());
        }

        let json_content = fs::read_to_string(&json_path)
            .map_err(|e| format!("Failed to read version JSON: {}", e))?;

        let current_os = get_current_os();

        if is_fabric {
            Self::resolve_fabric_profile(instance_name, &json_content, &current_os, meta_dir, app_handle)
        } else if is_neoforge {
            Self::resolve_overlay_profile(
                instance_name,
                &json_content,
                &current_os,
                meta_dir,
                app_handle,
                OverlayLoader::NeoForge,
            )
        } else if is_forge {
            Self::resolve_overlay_profile(
                instance_name,
                &json_content,
                &current_os,
                meta_dir,
                app_handle,
                OverlayLoader::Forge,
            )
        } else {
            Self::resolve_vanilla_profile(&json_content)
        }
    }

    fn load_base_version(
        instance_name: &str,
        inherits_from: &str,
        meta_dir: &PathBuf,
        app_handle: &tauri::AppHandle,
    ) -> Result<VersionDetails, Box<dyn std::error::Error>> {
        let base_json_path = meta_dir.join("versions").join(inherits_from).join(format!("{}.json", inherits_from));

        if !base_json_path.exists() {
            let err_msg = format!(
                "Base Minecraft version {} not found! Please install it first.",
                inherits_from
            );
            Self::emit_error_log(app_handle, instance_name, &err_msg);
            return Err(err_msg.into());
        }

        let base_json_content = fs::read_to_string(&base_json_path)
            .map_err(|e| format!("Failed to read base version JSON: {}", e))?;

        serde_json::from_str(&base_json_content)
            .map_err(|e| format!("Failed to parse base version: {}", e).into())
    }

    fn resolve_fabric_profile(
        instance_name: &str,
        json_content: &str,
        current_os: &str,
        meta_dir: &PathBuf,
        app_handle: &tauri::AppHandle,
    ) -> Result<ResolvedProfile, Box<dyn std::error::Error>> {
        let fabric_profile: FabricProfileJson = serde_json::from_str(json_content)
            .map_err(|e| format!("Failed to parse Fabric profile: {}", e))?;

        let base_version = Self::load_base_version(
            instance_name,
            &fabric_profile.inherits_from,
            meta_dir,
            app_handle,
        )?;
        let assets_id = base_version.assets.clone();

        let mut combined_libs = Vec::new();
        let mut base_lib_names = HashSet::new();

        for lib in &base_version.libraries {
            if lib.name.contains(":natives-") {
                continue;
            }
            if let Some(rules) = &lib.rules {
                if !should_include_library(rules, current_os) {
                    continue;
                }
            }
            if let Some(key) = lib_key(&lib.name) {
                base_lib_names.insert(key);
            }
        }

        for lib in &fabric_profile.libraries {
            if let Some(key) = lib_key(&lib.name) {
                if base_lib_names.contains(&key) {
                    continue;
                }
            }
            combined_libs.push((lib.name.clone(), lib.url.clone(), None));
        }

        for lib in &base_version.libraries {
            if lib.name.contains(":natives-") {
                continue;
            }
            if let Some(rules) = &lib.rules {
                if !should_include_library(rules, current_os) {
                    continue;
                }
            }
            if let Some(downloads) = &lib.downloads {
                if let Some(artifact) = &downloads.artifact {
                    combined_libs.push((lib.name.clone(), String::new(), Some(artifact.path.clone())));
                }
            } else {
                combined_libs.push((lib.name.clone(), String::new(), None));
            }
        }

        Ok(ResolvedProfile {
            main_class: fabric_profile.main_class,
            base_version_id: fabric_profile.inherits_from,
            base_version,
            libraries: combined_libs,
            assets_id,
            is_neoforge: false,
            is_forge: false,
            jvm_arguments: Vec::new(),
            game_arguments: Vec::new(),
        })
    }

    fn resolve_overlay_profile(
        instance_name: &str,
        json_content: &str,
        current_os: &str,
        meta_dir: &PathBuf,
        app_handle: &tauri::AppHandle,
        loader: OverlayLoader,
    ) -> Result<ResolvedProfile, Box<dyn std::error::Error>> {
        let profile: ForgeProfileJson = serde_json::from_str(json_content)
            .map_err(|e| format!("Failed to parse {} profile: {}", loader.label(), e))?;

        let base_version = Self::load_base_version(
            instance_name,
            &profile.inherits_from,
            meta_dir,
            app_handle,
        )?;
        let assets_id = base_version.assets.clone();

        let mut combined_libs = Vec::new();
        let mut overlay_lib_keys = HashSet::new();

        for lib in &profile.libraries {
            if let Some(key) = lib_key(&lib.name) {
                overlay_lib_keys.insert(key);
            }
            combined_libs.push((lib.name.clone(), lib.url.clone().unwrap_or_default(), None));
        }

        for lib in &base_version.libraries {
            if lib.name.contains(":natives-") {
                continue;
            }
            if let Some(rules) = &lib.rules {
                if !should_include_library(rules, current_os) {
                    continue;
                }
            }
            if let Some(key) = lib_key(&lib.name) {
                if overlay_lib_keys.contains(&key) {
                    continue;
                }
            }
            if let Some(downloads) = &lib.downloads {
                if let Some(artifact) = &downloads.artifact {
                    combined_libs.push((lib.name.clone(), String::new(), Some(artifact.path.clone())));
                }
            } else {
                combined_libs.push((lib.name.clone(), String::new(), None));
            }
        }

        let (jvm_arguments, game_arguments) = if let Some(args) = &profile.arguments {
            (
                process_arguments_args(&args.jvm, current_os),
                process_arguments_args(&args.game, current_os),
            )
        } else {
            (Vec::new(), Vec::new())
        };

        let (is_forge, is_neoforge) = match loader {
            OverlayLoader::Forge => (true, false),
            OverlayLoader::NeoForge => (false, true),
        };

        Ok(ResolvedProfile {
            main_class: profile.main_class,
            base_version_id: profile.inherits_from,
            base_version,
            libraries: combined_libs,
            assets_id,
            is_neoforge,
            is_forge,
            jvm_arguments,
            game_arguments,
        })
    }

    fn resolve_vanilla_profile(json_content: &str) -> Result<ResolvedProfile, Box<dyn std::error::Error>> {
        let version_details: VersionDetails = serde_json::from_str(json_content)
            .map_err(|e| format!("Failed to parse Minecraft profile: {}", e))?;

        let current_os = get_current_os();
        let main_class = version_details.main_class.clone();
        let base_version_id = version_details.id.clone();
        let assets_id = version_details.assets.clone();

        let mut libs = Vec::new();
        for lib in &version_details.libraries {
            if lib.name.contains(":natives-") {
                continue;
            }
            if let Some(rules) = &lib.rules {
                if !should_include_library(rules, &current_os) {
                    continue;
                }
            }
            if let Some(downloads) = &lib.downloads {
                if let Some(artifact) = &downloads.artifact {
                    libs.push((lib.name.clone(), String::new(), Some(artifact.path.clone())));
                }
            } else {
                libs.push((lib.name.clone(), String::new(), None));
            }
        }

        Ok(ResolvedProfile {
            main_class,
            base_version_id,
            base_version: version_details,
            libraries: libs,
            assets_id,
            is_neoforge: false,
            is_forge: false,
            jvm_arguments: Vec::new(),
            game_arguments: Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "../../../../tests/profiles.rs"]
mod tests;
