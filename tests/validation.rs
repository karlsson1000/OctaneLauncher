use super::*;

#[test]
fn version_tokens_allow_expected_characters() {
    assert!(is_valid_version_token("26.4", true));
    assert!(is_valid_version_token("fabric-loader-0.20.1", false));
    assert!(is_valid_version_token("26.4_snapshot", true));
    assert!(!is_valid_version_token("26.4_snapshot", false));
    assert!(!is_valid_version_token("../26.4", true));
    assert!(!is_valid_version_token("26.4 beta", true));
}
