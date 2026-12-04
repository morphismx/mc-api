use mcapi::McUuid;

#[test]
fn roundtrip_and_offline_player() {
    let dashed = "069a79f4-44e9-4726-a5be-fca90e38aaf5";
    let undashed = "069a79f444e94726a5befca90e38aaf5";

    let u1: McUuid = dashed.parse().unwrap();
    let u2: McUuid = undashed.parse().unwrap();
    assert_eq!(u1, u2);
    assert_eq!(u1.to_undashed(), undashed);
    assert_eq!(u1.to_hyphenated(), dashed);

    let json_val = serde_json::to_string(&u1).unwrap();
    assert_eq!(json_val, format!("\"{undashed}\""));

    let parsed_dashed: McUuid = serde_json::from_str(&format!("\"{dashed}\"")).unwrap();
    assert_eq!(parsed_dashed, u1);

    let offline = McUuid::offline_player("Notch");
    assert_eq!(
        offline.to_hyphenated(),
        "b50ad385-829d-3141-a216-7e7d7539ba7f"
    );

    let raw_uuid: mcapi::uuid::Uuid = *offline.as_ref();
    assert_eq!(offline, raw_uuid);
    assert_eq!(raw_uuid, offline);
    let _reexport_uuid: mcapi::reexports::uuid::Uuid = raw_uuid;
}
