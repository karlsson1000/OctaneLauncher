use super::extract_minecraft_version;

#[test]
fn extract_minecraft_version_handles_fabric_forge_and_vanilla() {
    assert_eq!(extract_minecraft_version("26.4", None), "26.4");
    assert_eq!(
        extract_minecraft_version("fabric-loader-0.20.1-26.4", None),
        "26.4"
    );
    assert_eq!(extract_minecraft_version("26.4-forge-67.0.6", None), "26.4");
    assert_eq!(
        extract_minecraft_version("26.4-forge-67.0.6", Some("forge")),
        "26.4"
    );
}
