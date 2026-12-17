use super::*;

#[test]
fn legacy_token_fields_are_not_kept_when_loading_accounts() {
    let legacy = r#"{
        "accounts": {
            "5487e8c6-ef7f-4c4f-bb8f-9f0766259f6d": {
                "uuid": "5487e8c6-ef7f-4c4f-bb8f-9f0766259f6d",
                "username": "karlsson1000",
                "access_token": "legacy-access-token",
                "refresh_token": "legacy-refresh-token",
                "token_expiry": "2030-01-01T00:00:00Z",
                "added_at": "2026-03-10T12:00:00Z",
                "last_used": null
            }
        },
        "active_account_uuid": "5487e8c6-ef7f-4c4f-bb8f-9f0766259f6d"
    }"#;

    let data: AccountsData = serde_json::from_str(legacy).unwrap();
    let account = data
        .accounts
        .get("5487e8c6-ef7f-4c4f-bb8f-9f0766259f6d")
        .unwrap();
    assert_eq!(account.username, "karlsson1000");

    let serialized = serde_json::to_string(&data).unwrap();
    assert!(!serialized.contains("access_token"));
    assert!(!serialized.contains("refresh_token"));
    assert!(!serialized.contains("token_expiry"));
}
