use super::*;

const MAIN_UUID: &str = "5487e8c6-ef7f-4c4f-bb8f-9f0766259f6d";

#[test]
fn fallback_active_account_uses_saved_account() {
    let mut data = AccountsData::default();
    data.accounts.insert(
        MAIN_UUID.to_string(),
        StoredAccount {
            uuid: MAIN_UUID.to_string(),
            username: "karlsson1000".to_string(),
            added_at: "2026-03-10".to_string(),
            last_used: Some("2026-11-01".to_string()),
        },
    );

    assert_eq!(fallback_active_uuid(&data).as_deref(), Some(MAIN_UUID));
    assert_eq!(fallback_active_uuid(&AccountsData::default()), None);
}
