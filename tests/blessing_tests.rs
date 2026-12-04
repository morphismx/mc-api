mod common;

use common::{MockResponse, MockServer};
use mcapi::blessing::BlessingClient;
use mcapi::blessing::models::{
    ClosetCategory, ClosetQuery, CslProfile, SkinlibFilter, SkinlibQuery, TextureModel,
    TextureSlot, UploadTextureRequest,
};
use mcapi::{Error, HttpClient};
use serde_json::json;

#[tokio::test]
async fn blessing_csl_auth_closet_players_and_upload_endpoints() {
    let mock = MockServer::start().await;

    mock.on_get("/Steve.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "username": "Steve",
                "skins": { "default": "hash123", "slim": null },
                "cape": "cape456"
            }),
        )
    });
    mock.on_get("/%E5%8F%B2%E8%92%82%E5%A4%AB.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "username": "史蒂夫",
                "skins": []
            }),
        )
    });

    mock.on_post("/api/auth/login", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        if body["password"] == "bad" {
            MockResponse::json(
                200,
                &json!({
                    "code": 1,
                    "message": "Invalid email or password"
                }),
            )
        } else {
            MockResponse::json(
                200,
                &json!({
                    "code": 0,
                    "message": "",
                    "data": { "token": "bs-jwt-token" }
                }),
            )
        }
    });

    mock.on_get("/skinlib/info/42", |_| {
        MockResponse::json(
            200,
            &json!({
                "tid": 42,
                "name": "Cool Steve",
                "type": "steve",
                "hash": "deadbeef",
                "size": 2048,
                "uploader": 1,
                "public": true,
                "likes": 99
            }),
        )
    });
    mock.on_get_prefix("/skinlib/list", |req| {
        assert!(req.path.contains("filter=steve"));
        MockResponse::json(
            200,
            &json!({
                "current_page": 1,
                "last_page": 1,
                "per_page": 20,
                "total": 1,
                "data": [{
                    "tid": 42,
                    "name": "Cool Steve",
                    "type": "steve",
                    "uploader": 1,
                    "public": true,
                    "likes": 99
                }]
            }),
        )
    });

    mock.on_post("/api/skinlib", |req| {
        assert_eq!(req.header("authorization"), Some("Bearer bs-jwt-token"));
        assert_eq!(req.header("accept"), Some("application/json"));
        let body = req.body_text();
        assert!(body.contains("My Alex Skin"));
        assert!(body.contains("alex"));
        assert!(body.contains("name=\"public\"\r\n\r\n1\r\n"));
        MockResponse::json(
            200,
            &json!({
                "code": 0,
                "message": "ok",
                "data": {
                    "tid": 77,
                    "name": "My Alex Skin",
                    "type": "alex",
                    "hash": "cafebabe",
                    "public": true
                }
            }),
        )
    });

    mock.on_get_prefix("/api/closet", |req| {
        assert_eq!(req.header("authorization"), Some("Bearer bs-jwt-token"));
        assert!(req.path.contains("category=skin"));
        MockResponse::json(
            200,
            &json!({
                "code": 0,
                "message": "",
                "data": {
                    "current_page": 1,
                    "last_page": 1,
                    "per_page": 20,
                    "total": 1,
                    "data": [{
                        "tid": 77,
                        "name": "My Alex Skin",
                        "type": "alex",
                        "hash": "cafebabe"
                    }]
                }
            }),
        )
    });

    mock.on_put("/api/players/10/textures", |req| {
        assert_eq!(req.header("authorization"), Some("Bearer bs-jwt-token"));
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["skin"], 77);
        MockResponse::json(200, &json!({ "code": 0, "message": "ok" }))
    });
    mock.on_route(Some("DELETE".into()), "/api/players/10/textures", |req| {
        assert_eq!(req.header("authorization"), Some("Bearer bs-jwt-token"));
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["type"], json!(["skin", "cape"]));
        MockResponse::json(200, &json!({ "code": 0, "message": "ok" }))
    });

    let client = BlessingClient::new(mock.base_url()).unwrap();
    assert!(matches!(
        BlessingClient::from_http(HttpClient::new().unwrap(), "littleskin.cn"),
        Err(Error::Url(_))
    ));
    assert!(matches!(
        BlessingClient::from_http(HttpClient::new().unwrap(), "ftp://littleskin.cn"),
        Err(Error::InvalidInput(_))
    ));

    // CSL lookup (null slot + PHP empty array + Unicode player name)
    let csl = client.csl_profile("Steve").await.unwrap().unwrap();
    assert_eq!(csl.cape.as_deref(), Some("cape456"));
    assert_eq!(
        csl.skins.get("default").map(String::as_str),
        Some("hash123")
    );
    assert!(!csl.skins.contains_key("slim"));

    let empty_csl: CslProfile = client.csl_profile("史蒂夫").await.unwrap().unwrap();
    assert!(empty_csl.skins.is_empty());
    assert!(
        serde_json::from_value::<CslProfile>(json!({
            "username": "Steve",
            "skins": ["unexpected"]
        }))
        .is_err()
    );

    // Login error mapped from HTTP 200 + code != 0
    let err = client.login("user@example.com", "bad").await.unwrap_err();
    assert!(matches!(err, Error::BlessingApi { code: 1, .. }));

    // Successful login + Debug token redaction + public skinlib
    let login = client.login("user@example.com", "good").await.unwrap();
    assert_eq!(login.token, "bs-jwt-token");
    assert!(!format!("{login:?}").contains("bs-jwt-token"));

    let list = client
        .skinlib(&SkinlibQuery::new().filter(SkinlibFilter::Steve))
        .await
        .unwrap();
    assert_eq!(list.data[0].tid, 42);
    let detail = client.skinlib_info(42).await.unwrap();
    assert_eq!(detail.hash, "deadbeef");

    // Authed operations
    let authed = client.authed(&login.token);
    let uploaded = authed
        .upload_texture(UploadTextureRequest::new(
            "My Alex Skin",
            TextureModel::Alex,
            "alex.png",
            vec![0x89, b'P', b'N', b'G'],
        ))
        .await
        .unwrap();
    assert_eq!(uploaded.tid, 77);

    let closet = authed
        .closet(&ClosetQuery::new().category(ClosetCategory::Skin))
        .await
        .unwrap();
    assert_eq!(closet.data[0].name, "My Alex Skin");

    authed
        .set_player_textures(10, Some(77), None)
        .await
        .unwrap();
    authed
        .clear_player_textures(10, &[TextureSlot::Skin, TextureSlot::Cape])
        .await
        .unwrap();

    // code == 0 without data payload maps into Error::BlessingApi { code: 0, .. }
    mock.on_get("/api/players", |_| {
        MockResponse::json(200, &json!({ "code": 0, "message": "" }))
    });
    let missing = authed.players().await.unwrap_err();
    assert!(matches!(missing, Error::BlessingApi { code: 0, .. }));
}
