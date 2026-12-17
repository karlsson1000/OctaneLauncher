use super::*;

#[test]
fn scan_content_filters_extensions_and_tracks_disabled_mods() {
    let dir = std::env::temp_dir().join(format!(
        "karlsson1000_scan_test_{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("karlsson1000.jar"), b"mod").unwrap();
    std::fs::write(dir.join("karlsson1000.jar.disabled"), b"disabled").unwrap();
    std::fs::write(dir.join("readme.txt"), b"ignored").unwrap();

    let cache = dir.join(".mod_cache.json");
    let extensions = vec![".jar".to_string(), ".jar.disabled".to_string()];
    let (items, disk_cache, hashes) = scan_content(&dir, &cache, &extensions, true).unwrap();

    assert_eq!(items.len(), 2);
    assert!(items
        .iter()
        .any(|item| item.filename == "karlsson1000.jar.disabled" && item.disabled));
    assert!(items
        .iter()
        .any(|item| item.filename == "karlsson1000.jar" && !item.disabled));
    assert_eq!(disk_cache.len(), 2);
    assert_eq!(hashes.len(), 2);

    let _ = std::fs::remove_dir_all(&dir);
}
