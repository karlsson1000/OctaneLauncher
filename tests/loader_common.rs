use super::*;

#[test]
fn validates_version_json_and_install_marker() {
    let dir = std::env::temp_dir().join(format!(
        "karlsson1000_loader_test_{}",
        uuid::Uuid::new_v4().simple()
    ));
    std::fs::create_dir_all(&dir).unwrap();

    let valid_path = dir.join("26.4.json");
    std::fs::write(
        &valid_path,
        r#"{"mainClass":"net.minecraft.client.main.Main","libraries":[{"name":"net.minecraft:client:26.4"}]}"#,
    )
    .unwrap();
    assert!(validate_version_json(&valid_path).is_ok());

    let invalid_path = dir.join("incomplete.json");
    std::fs::write(&invalid_path, r#"{"mainClass":"","libraries":[]}"#).unwrap();
    assert!(validate_version_json(&invalid_path).is_err());

    assert!(!is_version_install_complete(&dir));
    mark_version_install_complete(&dir).unwrap();
    assert!(is_version_install_complete(&dir));

    let _ = std::fs::remove_dir_all(&dir);
}
