mod common;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use common::{MockResponse, MockServer};
use mcapi::yggdrasil::YggdrasilClient;
#[cfg(feature = "yggdrasil-authlib")]
use mcapi::yggdrasil::authlib_injector::AuthlibInjectorClient;
use mcapi::yggdrasil::models::{
    AuthenticateRequest, RefreshRequest, SignoutRequest, SkinModel, TextureType, TokenPairRequest,
};
use mcapi::{Error, HttpClient, McUuid};
#[cfg(feature = "yggdrasil-authlib")]
use mcapi::{Mirror, RewriteRule};
use serde_json::json;

#[tokio::test]
async fn yggdrasil_client_auth_session_profile_and_texture_endpoints() {
    let mock = MockServer::start().await;
    let profile_uuid = McUuid::offline_player("Steve");
    let textures_b64 = STANDARD.encode(
        serde_json::to_vec(&json!({
            "timestamp": 1700000000000_u64,
            "profileId": profile_uuid.to_undashed(),
            "profileName": "Steve",
            "textures": {
                "SKIN": {
                    "url": "https://textures.example.com/skin.png",
                    "metadata": { "model": "slim" }
                }
            }
        }))
        .unwrap(),
    );

    mock.on_post("/authserver/authenticate", move |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        if body["password"] == "wrong" {
            MockResponse::json(
                403,
                &json!({
                    "error": "ForbiddenOperationException",
                    "errorMessage": "Invalid credentials."
                }),
            )
        } else {
            MockResponse::json(
                200,
                &json!({
                    "accessToken": "access-1",
                    "clientToken": "client-1",
                    "availableProfiles": [{ "id": profile_uuid.to_undashed(), "name": "Steve" }],
                    "selectedProfile": { "id": profile_uuid.to_undashed(), "name": "Steve" },
                    "user": { "id": "acc-1", "properties": [] }
                }),
            )
        }
    });

    mock.on_post("/authserver/validate", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        if body["accessToken"] == "access-1" {
            MockResponse::empty(204)
        } else {
            MockResponse::json(
                403,
                &json!({
                    "error": "ForbiddenOperationException",
                    "errorMessage": "Invalid token."
                }),
            )
        }
    });

    mock.on_post("/authserver/refresh", |_| {
        MockResponse::json(
            200,
            &json!({
                "accessToken": "access-2",
                "clientToken": "client-1"
            }),
        )
    });

    mock.on_post("/authserver/signout", |_| MockResponse::empty(204));

    mock.on_route(
        Some("POST".into()),
        "/sessionserver/session/minecraft/join",
        |req| {
            let body: serde_json::Value = req.json_body().unwrap();
            assert_eq!(body["accessToken"], "access-1");
            assert_eq!(body["serverId"], "srv-hash-123");
            MockResponse::empty(204)
        },
    );

    let tex_for_has_joined = textures_b64.clone();
    mock.on_route(
        Some("GET".into()),
        "/sessionserver/session/minecraft/hasJoined?username=Steve&serverId=srv-hash-123",
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": profile_uuid.to_undashed(),
                    "name": "Steve",
                    "properties": [{ "name": "textures", "value": tex_for_has_joined, "signature": "sig" }]
                }),
            )
        },
    );

    let tex_for_unsigned = textures_b64.clone();
    mock.on_route(
        Some("GET".into()),
        format!(
            "/sessionserver/session/minecraft/profile/{}?unsigned=true",
            profile_uuid.to_undashed()
        ),
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": profile_uuid.to_undashed(),
                    "name": "Steve",
                    "properties": [{ "name": "textures", "value": tex_for_unsigned }]
                }),
            )
        },
    );

    let tex_for_profile = textures_b64.clone();
    mock.on_route(
        Some("GET".into()),
        format!(
            "/sessionserver/session/minecraft/profile/{}?unsigned=false",
            profile_uuid.to_undashed()
        ),
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": profile_uuid.to_undashed(),
                    "name": "Steve",
                    "properties": [{ "name": "textures", "value": tex_for_profile, "signature": "sig" }]
                }),
            )
        },
    );

    mock.on_post("/api/profiles/minecraft", move |_| {
        MockResponse::json(
            200,
            &json!([{ "id": profile_uuid.to_undashed(), "name": "Steve" }]),
        )
    });

    mock.on_route(
        Some("PUT".into()),
        format!("/api/user/profile/{}/skin", profile_uuid.to_undashed()),
        |req| {
            assert_eq!(req.header("authorization"), Some("Bearer access-1"));
            assert!(req.body_text().contains("slim"));
            MockResponse::empty(204)
        },
    );

    mock.on_route(
        Some("DELETE".into()),
        format!("/api/user/profile/{}/skin", profile_uuid.to_undashed()),
        |req| {
            assert_eq!(req.header("authorization"), Some("Bearer access-1"));
            MockResponse::empty(204)
        },
    );

    let client = YggdrasilClient::new(mock.base_url()).unwrap();
    assert!(matches!(
        YggdrasilClient::from_http(HttpClient::new().unwrap(), "example.com/yggdrasil"),
        Err(Error::Url(_))
    ));
    assert!(matches!(
        YggdrasilClient::from_http(HttpClient::new().unwrap(), "ftp://example.com/yggdrasil"),
        Err(Error::InvalidInput(_))
    ));

    let auth = client
        .authenticate(
            &AuthenticateRequest::new("steve@example.com", "secret")
                .client_token("client-1")
                .request_user(true),
        )
        .await
        .unwrap();
    assert_eq!(auth.client_token, "client-1");
    assert_eq!(auth.selected_profile.as_ref().unwrap().id, profile_uuid);
    assert_eq!(auth.user.as_ref().unwrap().id, "acc-1");
    let dbg = format!("{auth:?}");
    assert!(!dbg.contains("access-1"));
    assert!(dbg.contains("[REDACTED]"));

    let err = client
        .authenticate(&AuthenticateRequest::new("steve@example.com", "wrong"))
        .await
        .unwrap_err();
    assert!(err.yggdrasil_error().is_some());
    assert!(matches!(err, Error::Yggdrasil(_)));

    assert!(
        client
            .validate(&TokenPairRequest::new("access-1").client_token("client-1"))
            .await
            .unwrap()
    );
    assert!(
        !client
            .validate(&TokenPairRequest::new("invalid"))
            .await
            .unwrap()
    );

    let authed = client.authed(&auth.access_token);
    authed
        .upload_texture(
            profile_uuid,
            TextureType::Skin,
            SkinModel::Slim,
            vec![0x89, b'P', b'N', b'G'],
        )
        .await
        .unwrap();
    authed
        .join_server(profile_uuid, "srv-hash-123")
        .await
        .unwrap();

    let joined = client
        .has_joined("Steve", "srv-hash-123", None)
        .await
        .unwrap()
        .expect("player should have joined");
    let tex = joined.decode_textures().unwrap();
    assert_eq!(
        tex.textures[&TextureType::Skin]
            .metadata
            .as_ref()
            .and_then(|m| m.model.as_deref()),
        Some("slim")
    );

    let fetched = client
        .signed_profile(profile_uuid)
        .await
        .unwrap()
        .expect("profile should exist");
    assert!(fetched.properties[0].signature.is_some());

    let unsigned_fetched = client
        .profile(profile_uuid)
        .await
        .unwrap()
        .expect("unsigned profile should exist");
    assert!(unsigned_fetched.properties[0].signature.is_none());

    let owned_names = vec!["Steve".to_string(), "Nobody".to_string()];
    let looked_up = client.profiles_by_names(&owned_names).await.unwrap();
    assert_eq!(looked_up.len(), 1);
    assert_eq!(looked_up[0].id, profile_uuid);

    authed
        .delete_texture(profile_uuid, TextureType::Skin)
        .await
        .unwrap();

    let refreshed = client
        .refresh(&RefreshRequest::new("access-1").client_token("client-1"))
        .await
        .unwrap();
    assert_eq!(refreshed.access_token, "access-2");

    client
        .signout(&SignoutRequest::new("steve@example.com", "secret"))
        .await
        .unwrap();
}

#[tokio::test]
async fn ali_discovery_follows_header_and_metadata_endpoints() {
    let mock = MockServer::start().await;
    let base = mock.base_url();

    mock.on_get("/site", |_| {
        MockResponse::text(200, "welcome")
            .with_header("X-Authlib-Injector-API-Location", "/api/yggdrasil/")
    });
    mock.on_get("/api/yggdrasil/", |_| {
        MockResponse::json(
            200,
            &json!({
                "meta": { "serverName": "BlessingTest" },
                "skinDomains": ["example.com"],
                "signaturePublickey": "-----BEGIN PUBLIC KEY-----\nABC\n-----END PUBLIC KEY-----"
            }),
        )
    });

    let client = YggdrasilClient::discover(&format!("{base}/site"))
        .await
        .unwrap();
    assert_eq!(client.api_root(), format!("{base}/api/yggdrasil"));
    let doc = client.metadata_document().await.unwrap();
    assert_eq!(
        doc.metadata.meta.server_name.as_deref(),
        Some("BlessingTest")
    );
    assert!(
        doc.metadata
            .signature_public_key
            .contains("BEGIN PUBLIC KEY")
    );

    let req = AuthenticateRequest::new("user", "super-secret-pw");
    assert!(!format!("{req:?}").contains("super-secret-pw"));

    let downgrade_err = YggdrasilClient::discover("ftp://example.com")
        .await
        .unwrap_err();
    assert!(matches!(downgrade_err, Error::InvalidAliLocation));

    // A <-> B ALI cycle must fail immediately instead of stopping silently after 5 hops
    let cycle_mock = MockServer::start().await;
    let cycle_base = cycle_mock.base_url();
    cycle_mock.on_get("/a", |_| {
        MockResponse::text(200, "a").with_header("X-Authlib-Injector-API-Location", "/b")
    });
    cycle_mock.on_get("/b", |_| {
        MockResponse::text(200, "b").with_header("X-Authlib-Injector-API-Location", "/a")
    });
    let cycle_err = YggdrasilClient::discover(&format!("{cycle_base}/a"))
        .await
        .unwrap_err();
    assert!(matches!(cycle_err, Error::InvalidAliLocation));
    assert_eq!(cycle_mock.recorded_requests().len(), 2);

    // >5 hops without converging must fail rather than accepting an unverified hop
    let chain_mock = MockServer::start().await;
    let chain_base = chain_mock.base_url();
    for i in 0..6 {
        let next = format!("/hop{}", i + 1);
        chain_mock.on_get(format!("/hop{i}"), move |_| {
            MockResponse::text(200, "hop").with_header("X-Authlib-Injector-API-Location", &next)
        });
    }
    let chain_err = YggdrasilClient::discover(&format!("{chain_base}/hop0"))
        .await
        .unwrap_err();
    assert!(matches!(chain_err, Error::InvalidAliLocation));

    // Invalid bearer token characters return Error::InvalidHeader instead of panicking
    let client = YggdrasilClient::new(format!("{base}/api/yggdrasil")).unwrap();
    let header_err = client
        .authed("bad\ntoken")
        .delete_texture(McUuid::offline_player("Steve"), TextureType::Skin)
        .await
        .unwrap_err();
    assert!(matches!(header_err, Error::InvalidHeader(_)));
}

#[cfg(feature = "yggdrasil-authlib")]
#[tokio::test]
async fn authlib_injector_client_and_bmclapi_mirror() {
    let mock = MockServer::start().await;
    mock.on_route(
        Some("GET".into()),
        "/mirrors/authlib-injector/artifact/latest.json",
        |_| {
            MockResponse::json(
                200,
                &json!({
                    "build_number": 52,
                    "version": "1.2.5",
                    "download_url": "https://authlib-injector.yushi.moe/artifact/52/authlib-injector-1.2.5.jar",
                    "checksums": { "sha256": "deadbeef" }
                }),
            )
        },
    );

    let custom_mirror = Mirror::Custom(vec![RewriteRule::new(
        "https://authlib-injector.yushi.moe",
        format!("{}/mirrors/authlib-injector", mock.base_url()),
    )]);
    let ali = AuthlibInjectorClient::from_http(
        HttpClient::builder().mirror(custom_mirror).build().unwrap(),
    );
    assert_eq!(
        ali.http()
            .mirror()
            .rewrite_url("https://authlib-injector.yushi.moe/artifact/latest.json"),
        format!(
            "{}/mirrors/authlib-injector/artifact/latest.json",
            mock.base_url()
        )
    );
    let latest = ali.latest().await.unwrap();
    assert_eq!(latest.build_number, 52);
    assert_eq!(latest.version, "1.2.5");
}

#[cfg(feature = "yggdrasil-verify")]
#[test]
fn rsa_sha1_signature_verification_accepts_valid_and_rejects_tampering() {
    use mcapi::yggdrasil::models::{GameProfile, ProfileProperty};
    use rsa::pkcs8::{EncodePublicKey, LineEnding};
    use rsa::{Generate, PrivateKey, PublicKey};
    use sha1::Sha1;

    let private_key = PrivateKey::generate();
    let public_key_pem = PublicKey::from(&private_key)
        .to_public_key_pem(LineEnding::LF)
        .unwrap();

    let id = McUuid::offline_player("Notch");
    let value = STANDARD.encode(
        serde_json::to_vec(&json!({
            "timestamp": 1700000000000_u64,
            "profileId": id.to_undashed(),
            "profileName": "Notch",
            "textures": {}
        }))
        .unwrap(),
    );
    let sig_bytes = private_key.pkcs1v15_sign::<Sha1>(value.as_bytes()).unwrap();
    let signature = STANDARD.encode(sig_bytes);

    let profile = GameProfile {
        id,
        name: "Notch".to_string(),
        properties: vec![ProfileProperty {
            name: "textures".to_string(),
            value: value.clone(),
            signature: Some(signature),
        }],
    };

    profile.verify_properties(&public_key_pem).unwrap();
    let textures = profile.decode_and_verify_textures(&public_key_pem).unwrap();
    assert_eq!(textures.profile_name, "Notch");

    // Unsigned property returns MissingSignature.
    let unsigned = GameProfile {
        id,
        name: "Notch".to_string(),
        properties: vec![ProfileProperty {
            name: "textures".to_string(),
            value,
            signature: None,
        }],
    };
    let unsigned_err = unsigned
        .decode_and_verify_textures(&public_key_pem)
        .unwrap_err();
    assert!(matches!(unsigned_err, Error::MissingSignature(_)));

    // Tampered payload fails RSA-SHA1 verification.
    let mut tampered = profile;
    tampered.properties[0].value.push('A');
    let err = tampered
        .decode_and_verify_textures(&public_key_pem)
        .unwrap_err();
    assert!(matches!(err, Error::InvalidSignature(_)));
}
