use super::lib_key;

#[test]
fn lib_key_keeps_group_and_artifact_only() {
    assert_eq!(
        lib_key("net.minecraft:client:26.4").as_deref(),
        Some("net.minecraft:client")
    );
    assert_eq!(
        lib_key("org.lwjgl:lwjgl:3.4.3:natives-windows").as_deref(),
        Some("org.lwjgl:lwjgl")
    );
    assert_eq!(lib_key("not-a-coordinate"), None);
}
