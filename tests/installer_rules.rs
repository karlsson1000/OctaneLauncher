use super::*;

fn rule(action: &str, os: Option<&str>) -> Rule {
    Rule {
        action: action.to_string(),
        os: os.map(|name| OsRule {
            name: Some(name.to_string()),
        }),
    }
}

#[test]
fn library_rules_match_os_and_last_action() {
    let rules = vec![rule("allow", None), rule("disallow", Some("osx"))];
    assert!(should_include_library(&rules, "windows"));
    assert!(should_include_library(&rules, "linux"));
    assert!(!should_include_library(&rules, "osx"));

    let windows_only = vec![rule("allow", Some("windows"))];
    assert!(should_include_library(&windows_only, "windows"));
    assert!(!should_include_library(&windows_only, "linux"));
    assert!(!should_include_library(&[], "windows"));
}
