use super::*;

/// List files in an instance content folder matching any of the allowed extensions.
pub fn list_content_files(
    instance_name: &str,
    folder: &str,
    allowed_extensions: &[&str],
) -> Result<Vec<(String, u64)>, String> {
    let safe_name = sanitize_instance_name(instance_name)?;
    let content_dir = get_instance_dir(&safe_name).join(folder);

    if !content_dir.exists() {
        return Ok(Vec::new());
    }

    let mut files = Vec::new();
    for entry in std::fs::read_dir(&content_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(filename) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !allowed_extensions.iter().any(|ext| filename.ends_with(ext)) {
            continue;
        }
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        files.push((filename.to_string(), metadata.len()));
    }

    files.sort_by_cached_key(|(name, _)| name.to_lowercase());
    Ok(files)
}

#[tauri::command]
pub async fn get_installed_mods(instance_name: String) -> Result<Vec<ModFile>, String> {
    let files = list_content_files(&instance_name, "mods", &[".jar", ".jar.disabled"])?;
    Ok(files
        .into_iter()
        .map(|(filename, size)| ModFile { filename, size })
        .collect())
}

#[tauri::command]
pub async fn get_installed_mods_with_metadata(instance_name: String) -> Result<Vec<ModFileWithMetadata>, String> {
    get_installed_content_with_metadata(instance_name, "mods", "mod", &[".jar", ".jar.disabled"], true).await
}

pub async fn get_installed_content_with_metadata(
    instance_name: String,
    folder: &str,
    cache_kind: &str,
    allowed_extensions: &[&str],
    supports_disabled: bool,
) -> Result<Vec<ModFileWithMetadata>, String> {
    let safe_name = sanitize_instance_name(&instance_name)?;
    let instance_dir = get_instance_dir(&safe_name);
    let content_dir = instance_dir.join(folder);

    if !content_dir.exists() {
        return Ok(Vec::new());
    }

    let cache_file = instance_dir.join(format!(".{}_cache.json", cache_kind));
    let extensions: Vec<String> = allowed_extensions.iter().map(|e| e.to_string()).collect();
    let scan_cache = cache_file.clone();

    let (mut items, mut disk_cache, hashes_needing_metadata) =
        tauri::async_runtime::spawn_blocking(move || {
            scan_content(&content_dir, &scan_cache, &extensions, supports_disabled)
        })
        .await
        .map_err(|e| e.to_string())??;

    if !hashes_needing_metadata.is_empty() {
        match enrich_with_modrinth_metadata(&mut disk_cache, &mut items, &hashes_needing_metadata).await {
            Ok(()) => {
                if let Ok(json) = serde_json::to_string(&disk_cache) {
                    let _ = std::fs::write(&cache_file, json);
                }
            }
            Err(e) => eprintln!("Failed to fetch Modrinth metadata for {} items: {}", hashes_needing_metadata.len(), e),
        }
    }

    items.sort_by_cached_key(|i| i.filename.to_lowercase());
    Ok(items)
}

type ScannedContent = (Vec<ModFileWithMetadata>, HashMap<String, CacheEntry>, Vec<String>);

fn scan_content(
    content_dir: &std::path::Path,
    cache_file: &std::path::Path,
    allowed_extensions: &[String],
    supports_disabled: bool,
) -> Result<ScannedContent, String> {
    let mut disk_cache: HashMap<String, CacheEntry> = if cache_file.exists() {
        std::fs::read_to_string(cache_file)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    } else {
        HashMap::new()
    };

    let mut items = Vec::new();
    let mut hashes_needing_metadata: Vec<String> = Vec::new();

    for entry in std::fs::read_dir(content_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if !path.is_file() { continue; }

        let filename = match path.file_name().and_then(|n| n.to_str()) {
            Some(f) if allowed_extensions.iter().any(|ext| f.ends_with(ext)) => f.to_string(),
            _ => continue,
        };

        let meta = match std::fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let size = meta.len();
        let mtime = meta.modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let disabled = supports_disabled && filename.ends_with(".disabled");

        let (_, metadata) = match disk_cache.get(&filename) {
            Some(entry) if entry.mtime == mtime && entry.size == size => {
                let hash = entry.sha1_hash.clone();
                let meta = entry.metadata.clone();
                (hash, meta)
            }
            _ => {
                let hash = match std::fs::read(&path) {
                    Ok(bytes) => crate::utils::hash::sha1_hex(&bytes),
                    Err(_) => continue,
                };
                hashes_needing_metadata.push(hash.clone());
                let existing_meta = disk_cache.get(&filename).and_then(|e| e.metadata.clone());
                disk_cache.insert(filename.clone(), CacheEntry {
                    mtime,
                    size,
                    sha1_hash: hash.clone(),
                    metadata: existing_meta.clone(),
                });
                (hash, existing_meta)
            }
        };

        items.push(ModFileWithMetadata {
            filename: filename.clone(),
            size,
            project_id: metadata.as_ref().and_then(|m| m.project_id.clone()),
            name: metadata.as_ref().and_then(|m| m.name.clone()),
            description: metadata.as_ref().and_then(|m| m.description.clone()),
            icon_url: metadata.as_ref().and_then(|m| m.icon_url.clone()),
            author: metadata.as_ref().and_then(|m| m.author.clone()),
            downloads: metadata.as_ref().and_then(|m| m.downloads),
            disabled,
            current_version_id: metadata.as_ref().and_then(|m| m.current_version_id.clone()),
        });
    }

    Ok((items, disk_cache, hashes_needing_metadata))
}

#[cfg(test)]
#[path = "../../../../tests/content_listing.rs"]
mod tests;

async fn enrich_with_modrinth_metadata(
    disk_cache: &mut HashMap<String, CacheEntry>,
    items: &mut [ModFileWithMetadata],
    hashes_needing_metadata: &[String],
) -> Result<(), String> {
    let client = ModrinthClient::new().map_err(|e| e.to_string())?;
    let mut project_ids: Vec<String> = Vec::new();
    let mut hash_to_version_and_project: HashMap<String, (String, String)> = HashMap::new();

    for chunk in hashes_needing_metadata.chunks(100) {
        let version_files = client
            .get_version_files_by_hashes(chunk)
            .await
            .map_err(|e| e.to_string())?;
        for (hash, vf) in &version_files {
            hash_to_version_and_project.insert(hash.clone(), (vf.project_id.clone(), vf.id.clone()));
            if !project_ids.contains(&vf.project_id) {
                project_ids.push(vf.project_id.clone());
            }
        }
    }

    if project_ids.is_empty() {
        return Ok(());
    }

    let projects = client
        .get_projects_batch(&project_ids)
        .await
        .map_err(|e| e.to_string())?;
    let project_map: HashMap<String, ModrinthProjectDetails> =
        projects.into_iter().map(|p| (p.id.clone(), p)).collect();

    for (hash, (proj_id, version_id)) in &hash_to_version_and_project {
        if let Some(project) = project_map.get(proj_id) {
            let metadata = ModFileWithMetadata {
                filename: String::new(),
                size: 0,
                project_id: Some(proj_id.clone()),
                name: Some(project.title.clone()),
                description: Some(project.description.clone()),
                icon_url: project.icon_url.clone(),
                author: None,
                downloads: Some(project.downloads),
                disabled: false,
                current_version_id: Some(version_id.clone()),
            };

            for entry in disk_cache.values_mut() {
                if entry.sha1_hash == *hash {
                    entry.metadata = Some(ModFileWithMetadata {
                        filename: String::new(),
                        size: entry.size,
                        ..metadata.clone()
                    });
                }
            }

            for item in items.iter_mut() {
                if disk_cache.get(&item.filename)
                    .map(|e| e.sha1_hash == *hash)
                    .unwrap_or(false)
                {
                    item.project_id = Some(proj_id.clone());
                    item.name = Some(project.title.clone());
                    item.description = Some(project.description.clone());
                    item.icon_url = project.icon_url.clone();
                    item.author = None;
                    item.downloads = Some(project.downloads);
                    item.current_version_id = Some(version_id.clone());
                }
            }
        }
    }

    Ok(())
}
