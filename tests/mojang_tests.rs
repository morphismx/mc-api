mod common;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use common::{MockResponse, MockServer};
use mcapi::mojang::models::{
    AssetIndex, Blocklist, ContentImage, DeviceCodePollStatus, PlayerAttributes,
    ProfanityFilterPreferences, ReleaseType, SkinVariant, TextureType,
    UpdatePlayerAttributesRequest,
};
use mcapi::mojang::{DEFAULT_LAUNCHER_CONTENT_URL, MojangClient, XstsErrorKind};
use mcapi::{Error, McUuid, Mirror};
use serde_json::json;

#[tokio::test]
async fn microsoft_to_minecraft_login_chain_and_xsts_errors() {
    let mock = MockServer::start().await;
    let player_uuid = McUuid::offline_player("Alex");

    mock.on_route(
        Some("POST".into()),
        "/consumers/oauth2/v2.0/devicecode",
        |_| {
            MockResponse::json(
                200,
                &json!({
                    "user_code": "ABCD-1234",
                    "device_code": "dev-code-xyz",
                    "verification_uri": "https://www.microsoft.com/link",
                    "expires_in": 900,
                    "interval": 1
                }),
            )
        },
    );
    mock.enqueue(MockResponse::json(
        400,
        &json!({ "error": "authorization_pending" }),
    ));
    mock.enqueue(MockResponse::json(
        200,
        &json!({
            "token_type": "Bearer",
            "scope": "XboxLive.signin offline_access",
            "expires_in": 3600,
            "access_token": "ms-access-token",
            "refresh_token": "ms-refresh-token"
        }),
    ));

    mock.on_post("/user/authenticate", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["Properties"]["RpsTicket"], "d=ms-access-token");
        MockResponse::json(
            200,
            &json!({
                "IssueInstant": "2026-01-01T00:00:00Z",
                "NotAfter": "2026-01-02T00:00:00Z",
                "Token": "xbl-tok",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-12345" }] }
            }),
        )
    });

    mock.on_post("/xsts/authorize", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        let tok = body["Properties"]["UserTokens"][0].as_str().unwrap();
        match tok {
            "xbl-no-xbox" => MockResponse::json(
                401,
                &json!({
                    "XErr": 2148916233_u64,
                    "Message": "No Xbox account",
                    "Redirect": "https://start.ui.xboxlive.com"
                }),
            ),
            "xbl-child" => MockResponse::json(
                401,
                &json!({
                    "XErr": 2148916238_u64,
                    "Message": "Child account",
                    "Redirect": "https://start.ui.xboxlive.com"
                }),
            ),
            _ => MockResponse::json(
                200,
                &json!({
                    "IssueInstant": "2026-01-01T00:00:00Z",
                    "NotAfter": "2026-01-01T16:00:00Z",
                    "Token": "xsts-tok",
                    "DisplayClaims": { "xui": [{ "uhs": "uhs-12345" }] }
                }),
            ),
        }
    });

    mock.on_route(
        Some("POST".into()),
        "/authentication/login_with_xbox",
        |req| {
            let body: serde_json::Value = req.json_body().unwrap();
            assert_eq!(body["identityToken"], "XBL3.0 x=uhs-12345;xsts-tok");
            MockResponse::json(
                200,
                &json!({
                    "username": "uuid-sub",
                    "roles": [],
                    "access_token": "mc-jwt-token",
                    "token_type": "Bearer",
                    "expires_in": 86400
                }),
            )
        },
    );

    mock.on_get("/entitlements/mcstore", |req| {
        assert_eq!(req.header("authorization"), Some("Bearer mc-jwt-token"));
        MockResponse::json(
            200,
            &json!({
                "items": [{ "name": "product_minecraft" }, { "name": "game_minecraft" }]
            }),
        )
    });

    mock.on_get("/minecraft/profile", move |req| {
        assert_eq!(req.header("authorization"), Some("Bearer mc-jwt-token"));
        MockResponse::json(
            200,
            &json!({
                "id": player_uuid.to_undashed(),
                "name": "Alex",
                "skins": [{
                    "id": "skin-classic-1",
                    "state": "ACTIVE",
                    "url": "https://textures.minecraft.net/texture/abc123",
                    "textureKey": "abc123",
                    "variant": "CLASSIC",
                    "alias": "STEVE"
                }],
                "capes": []
            }),
        )
    });

    let client = MojangClient::new().unwrap().with_base_url(mock.base_url());

    let device = client.request_ms_device_code("client-id").await.unwrap();
    assert_eq!(device.user_code, "ABCD-1234");
    assert!(matches!(
        client
            .poll_ms_device_code_once("client-id", &device.device_code)
            .await
            .unwrap(),
        DeviceCodePollStatus::Pending
    ));
    let ms_tok = match client
        .poll_ms_device_code_once("client-id", &device.device_code)
        .await
        .unwrap()
    {
        DeviceCodePollStatus::Authorized(t) => t,
        other => panic!("expected Authorized, got {other:?}"),
    };

    let session = client
        .login_full_from_ms_token(&ms_tok.access_token)
        .await
        .unwrap();
    assert_eq!(session.minecraft.access_token, "mc-jwt-token");
    assert!(session.entitlements.unwrap().owns_minecraft_java());
    let prof = session.profile.unwrap();
    assert_eq!(prof.name, "Alex");
    assert_eq!(prof.skins[0].variant, SkinVariant::Classic);
    assert_eq!(prof.skins[0].texture_key.as_deref(), Some("abc123"));
    assert_eq!(prof.skins[0].alias.as_deref(), Some("STEVE"));

    let err1 = client.authorize_xsts("xbl-no-xbox").await.unwrap_err();
    assert_eq!(
        err1.xsts_error().map(|e| e.kind),
        Some(XstsErrorKind::NoXboxAccount)
    );
    assert!(matches!(
        err1,
        Error::XstsRejected(e) if e.kind == XstsErrorKind::NoXboxAccount
    ));
    let err2 = client.authorize_xsts("xbl-child").await.unwrap_err();
    assert!(matches!(
        err2,
        Error::XstsRejected(e) if e.kind == XstsErrorKind::ChildAccountRequiresFamily
    ));
}

#[tokio::test]
async fn mojang_public_and_authenticated_services() {
    let mock = MockServer::start().await;
    let uuid = McUuid::offline_player("Steve");

    let textures_b64 = STANDARD.encode(
        serde_json::to_vec(&json!({
            "timestamp": 1700000000000_u64,
            "profileId": uuid.to_undashed(),
            "profileName": "Steve",
            "textures": {
                "SKIN": {
                    "url": "https://textures.minecraft.net/texture/abcd",
                    "metadata": { "model": "slim" }
                }
            }
        }))
        .unwrap(),
    );

    mock.on_route(
        Some("GET".into()),
        "/minecraft/profile/lookup/name/Steve",
        move |_| MockResponse::json(200, &json!({ "id": uuid.to_undashed(), "name": "Steve" })),
    );

    mock.on_route(
        Some("GET".into()),
        format!("/minecraft/profile/lookup/{}", uuid.to_undashed()),
        move |_| MockResponse::json(200, &json!({ "id": uuid.to_undashed(), "name": "Steve" })),
    );

    mock.on_route(
        Some("GET".into()),
        format!(
            "/session/minecraft/profile/{}?unsigned=true",
            uuid.to_undashed()
        ),
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": uuid.to_undashed(),
                    "name": "Steve",
                    "properties": []
                }),
            )
        },
    );
    mock.on_route(
        Some("GET".into()),
        format!("/session/minecraft/profile/{}?unsigned=false", uuid.to_undashed()),
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": uuid.to_undashed(),
                    "name": "Steve",
                    "properties": [{ "name": "textures", "value": textures_b64, "signature": "sig" }]
                }),
            )
        },
    );

    mock.on_route(
        Some("POST".into()),
        "/minecraft/profile/skins",
        move |req| {
            assert_eq!(req.header("authorization"), Some("Bearer mc-tok"));
            assert!(req.body_text().contains("slim"));
            MockResponse::json(
                200,
                &json!({
                    "id": uuid.to_undashed(),
                    "name": "Steve",
                    "skins": [{
                        "id": "skin-1",
                        "state": "ACTIVE",
                        "url": "https://textures.minecraft.net/texture/new",
                        "textureKey": "newkey",
                        "variant": "SLIM",
                        "alias": "ALEX"
                    }],
                    "capes": []
                }),
            )
        },
    );

    mock.on_route(
        Some("PUT".into()),
        "/minecraft/profile/capes/active",
        move |req| {
            let body: serde_json::Value = req.json_body().unwrap();
            assert_eq!(body["capeId"], "cape-1");
            MockResponse::json(
                200,
                &json!({
                    "id": uuid.to_undashed(),
                    "name": "Steve",
                    "skins": [],
                    "capes": [{
                        "id": "cape-1",
                        "state": "ACTIVE",
                        "url": "https://textures.minecraft.net/texture/cape",
                        "alias": "Migrator"
                    }]
                }),
            )
        },
    );

    let client = MojangClient::new().unwrap().with_base_url(mock.base_url());
    let entry = client.uuid_by_username("Steve").await.unwrap().unwrap();
    assert_eq!(entry.id, uuid);
    let reverse_entry = client.username_by_uuid(uuid).await.unwrap().unwrap();
    assert_eq!(reverse_entry.name, "Steve");

    let session_prof = client.signed_profile(uuid).await.unwrap().unwrap();
    let unsigned_prof = client.profile(uuid).await.unwrap().unwrap();
    assert!(unsigned_prof.properties.is_empty());
    let decoded = session_prof.decode_textures().unwrap();
    assert_eq!(
        decoded.textures[&TextureType::Skin]
            .metadata
            .as_ref()
            .and_then(|m| m.model.as_deref()),
        Some("slim")
    );

    let authed = client.authed("mc-tok");
    let updated_skin = authed
        .upload_skin_bytes(SkinVariant::Slim, vec![0x89, b'P', b'N', b'G'])
        .await
        .unwrap();
    assert_eq!(updated_skin.skins[0].variant, SkinVariant::Slim);
    assert_eq!(updated_skin.skins[0].texture_key.as_deref(), Some("newkey"));
    assert_eq!(updated_skin.skins[0].alias.as_deref(), Some("ALEX"));

    let updated_cape = authed.show_cape("cape-1").await.unwrap();
    assert_eq!(updated_cape.capes[0].alias.as_deref(), Some("Migrator"));

    mock.on_route(
        Some("DELETE".into()),
        "/minecraft/profile/capes/active",
        |_| MockResponse::empty(200),
    );
    authed.hide_cape().await.unwrap();
}

#[tokio::test]
async fn piston_version_manifest_rules_and_bmclapi_assets() {
    let mock = MockServer::start().await;
    let base = mock.base_url();

    mock.on_get("/mc/game/version_manifest_v2.json", {
        let base = base.clone();
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "latest": { "release": "1.20.4", "snapshot": "24w10a" },
                    "versions": [{
                        "id": "1.20.4",
                        "type": "release",
                        "url": format!("{base}/v1/packages/1.20.4.json"),
                        "time": "2023-12-07T12:00:00+00:00",
                        "releaseTime": "2023-12-07T12:00:00Z",
                        "sha1": "deadbeef",
                        "complianceLevel": 1
                    }]
                }),
            )
        }
    });

    mock.on_get("/v1/packages/1.20.4.json", {
        let base = base.clone();
        move |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": "1.20.4",
                    "type": "release",
                    "mainClass": "net.minecraft.client.main.Main",
                    "arguments": {
                        "game": ["--username", "${auth_player_name}"],
                        "jvm": [
                            {
                                "rules": [{ "action": "allow", "os": { "name": "windows" } }],
                                "value": "-XX:HeapDumpPath=MojangTricksIntelDriversForPerformance_javaw.exe_minecraft.exe.heapdump"
                            },
                            "-Xmx2G"
                        ]
                    },
                    "assetIndex": {
                        "id": "12",
                        "sha1": "aaa",
                        "size": 100,
                        "totalSize": 2000,
                        "url": format!("{base}/v1/packages/assets-12.json")
                    },
                    "assets": "12",
                    "downloads": {
                        "client": {
                            "sha1": "bbb",
                            "size": 1234,
                            "url": "https://piston-data.mojang.com/v1/objects/bbb/client.jar"
                        }
                    },
                    "javaVersion": { "component": "java-runtime-gamma", "majorVersion": 17 },
                    "libraries": [
                        {
                            "name": "org.lwjgl:lwjgl:3.3.2",
                            "rules": [{ "action": "allow", "os": { "name": "linux" } }]
                        },
                        {
                            "name": "com.mojang:brigadier:1.2.9",
                            "extract": { "exclude": ["META-INF/"] }
                        }
                    ],
                    "releaseTime": "2023-12-07T12:00:00Z",
                    "time": "2023-12-07T12:00:00Z"
                }),
            )
        }
    });

    mock.on_get("/v1/packages/assets-12.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "objects": {
                    "minecraft/lang/zh_cn.json": {
                        "hash": "abcdef0123456789",
                        "size": 4096
                    }
                }
            }),
        )
    });

    let client = MojangClient::new().unwrap().with_base_url(base);
    let manifest = client.version_manifest().await.unwrap();
    assert_eq!(manifest.latest.release, "1.20.4");
    assert_eq!(manifest.versions[0].release_type, ReleaseType::Release);
    assert_eq!(
        manifest.versions[0].time,
        "2023-12-07T12:00:00Z"
            .parse::<mcapi::reexports::jiff::Timestamp>()
            .unwrap()
    );

    let meta = client
        .version_metadata(&manifest.versions[0])
        .await
        .unwrap();
    assert_eq!(meta.java_version.as_ref().unwrap().major_version, 17);
    assert_eq!(meta.libraries.len(), 2);
    assert_eq!(
        meta.libraries[1].extract.as_ref().unwrap().exclude,
        vec!["META-INF/"]
    );

    let assets = client.asset_index(&meta.asset_index).await.unwrap();
    let obj = &assets.objects["minecraft/lang/zh_cn.json"];
    let asset_url = obj.download_url().unwrap();
    assert_eq!(
        asset_url.as_str(),
        "https://resources.download.minecraft.net/ab/abcdef0123456789"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(asset_url.as_str()),
        "https://bmclapi2.bangbang93.com/assets/ab/abcdef0123456789"
    );
}

#[tokio::test]
async fn login_full_handles_new_account_404_profile_and_redacts_debug() {
    let mock = MockServer::start().await;
    mock.on_post("/user/authenticate", |_| {
        MockResponse::json(
            200,
            &json!({
                "IssueInstant": "2026-01-01T00:00:00Z",
                "NotAfter": "2026-01-02T00:00:00Z",
                "Token": "secret-xbl-tok",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-1" }] }
            }),
        )
    });
    mock.on_post("/xsts/authorize", |_| {
        MockResponse::json(
            200,
            &json!({
                "IssueInstant": "2026-01-01T00:00:00Z",
                "NotAfter": "2026-01-02T00:00:00Z",
                "Token": "secret-xsts-tok",
                "DisplayClaims": { "xui": [{ "uhs": "uhs-1" }] }
            }),
        )
    });
    mock.on_route(
        Some("POST".into()),
        "/authentication/login_with_xbox",
        |_| {
            MockResponse::json(
                200,
                &json!({
                    "username": "sub",
                    "roles": [],
                    "access_token": "secret-mc-jwt",
                    "token_type": "Bearer",
                    "expires_in": 86400
                }),
            )
        },
    );
    mock.on_get("/minecraft/profile", |_| {
        MockResponse::json(404, &json!({ "error": "NOT_FOUND" }))
    });

    let client = MojangClient::new().unwrap().with_base_url(mock.base_url());
    let session = client
        .login_full_from_ms_token_unchecked("ms-tok")
        .await
        .unwrap();
    assert!(session.profile.is_none());
    let dbg = format!("{session:?}");
    assert!(!dbg.contains("secret-xbl-tok"));
    assert!(!dbg.contains("secret-xsts-tok"));
    assert!(!dbg.contains("secret-mc-jwt"));
    assert!(dbg.contains("[REDACTED]"));
}

#[test]
fn piston_legacy_asset_index_fields_deserialize() {
    let asset_idx: AssetIndex = serde_json::from_value(json!({
        "virtual": true,
        "map_to_resources": false,
        "objects": {
            "icons/icon.png": {
                "hash": "ab1234567890abcdef",
                "size": 512
            }
        }
    }))
    .unwrap();
    assert!(asset_idx.is_virtual);
    assert!(!asset_idx.map_to_resources);
    assert_eq!(
        asset_idx.objects["icons/icon.png"]
            .relative_path()
            .as_deref(),
        Some("ab/ab1234567890abcdef")
    );
}

#[tokio::test]
async fn pkce_rfc7636_vector_and_auto_chunked_uuids_by_usernames() {
    use mcapi::mojang::models::PkcePair;

    // RFC 7636 Appendix B test vector.
    let pkce = PkcePair::from_verifier("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk").unwrap();
    assert_eq!(
        pkce.code_challenge,
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
    let dbg = format!("{pkce:?}");
    assert!(!dbg.contains(&pkce.code_verifier));
    assert!(dbg.contains("[REDACTED]"));

    let generated = PkcePair::generate();
    assert_eq!(generated.code_verifier.len(), 43);
    let generated_two = PkcePair::generate();
    assert_ne!(generated.code_verifier, generated_two.code_verifier);

    let client = MojangClient::new().unwrap();
    let auth_url = client
        .ms_authorize_url(
            "client-id-123",
            "https://login.live.com/oauth20_desktop.srf",
            Some(&pkce),
            Some("csrf-state"),
        )
        .unwrap();
    let qs = auth_url.query().unwrap();
    assert!(qs.contains("code_challenge_method=S256"));
    assert!(qs.contains("code_challenge=E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"));
    assert!(qs.contains("state=csrf-state"));

    let mock = MockServer::start().await;
    mock.enqueue(MockResponse::json(
        200,
        &json!([
            { "id": "069a79f444e94726a5befca90e38aaf5", "name": "n0" },
            { "id": "853c80ef3c3749fdaa49938b674adae6", "name": "n9" }
        ]),
    ));
    mock.enqueue(MockResponse::json(
        200,
        &json!([
            { "id": "61699b2ed3274a019f1e0ea8c3f06bc6", "name": "n10" }
        ]),
    ));

    let mocked = MojangClient::new().unwrap().with_base_url(mock.base_url());
    assert!(
        mocked
            .uuids_by_usernames(&[] as &[&str])
            .await
            .unwrap()
            .is_empty()
    );
    assert!(mock.recorded_requests().is_empty());

    let names: Vec<String> = [
        "n0", "n1", "n2", "n3", "n4", "n5", "n6", "n7", "n8", "n9", "n10", "n11",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    let entries = mocked.uuids_by_usernames(&names).await.unwrap();
    assert_eq!(entries.len(), 3);
    let recorded = mock.recorded_requests();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].path, "/minecraft/profile/lookup/bulk/byname");
}

#[tokio::test]
async fn launcher_news_and_java_patch_notes() {
    let mock = MockServer::start().await;

    mock.on_get("/v2/news.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "version": 1,
                "entries": [{
                    "id": "news-1",
                    "title": "Deep Freeze Drop",
                    "tag": "news",
                    "category": "Minecraft: Java Edition",
                    "date": "2026-12-04",
                    "text": "Summary",
                    "playPageImage": {
                        "title": "hero.png",
                        "url": "/v2/images/hero.png"
                    },
                    "readMoreLink": "https://www.minecraft.net/article/deep-freeze",
                    "newsType": ["News page"]
                }]
            }),
        )
    });

    mock.on_get("/v2/javaPatchNotes.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "version": 1,
                "entries": [{
                    "id": "1-21-4",
                    "title": "Minecraft 1.21.4",
                    "version": "1.21.4",
                    "type": "release",
                    "image": {
                        "title": "1.21.4.jpg",
                        "url": "/v2/images/1-21-4.jpg"
                    },
                    "contentPath": "javaPatchNotes/1-21-4.json",
                    "date": "2024-12-03T12:00:00Z",
                    "shortText": "The Garden Awakens"
                }]
            }),
        )
    });

    mock.on_get("/v2/javaPatchNotes/1-21-4.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "id": "1-21-4",
                "title": "Minecraft 1.21.4",
                "version": "1.21.4",
                "type": "release",
                "body": "<p>Full changelog HTML</p>"
            }),
        )
    });

    let client = MojangClient::new().unwrap().with_base_url(mock.base_url());
    let news = client.launcher_news().await.unwrap();
    assert_eq!(news.entries.len(), 1);
    assert_eq!(
        news.entries[0]
            .play_page_image
            .as_ref()
            .and_then(|img| img.resolved_url(DEFAULT_LAUNCHER_CONTENT_URL))
            .unwrap()
            .as_str(),
        "https://launchercontent.mojang.com/v2/images/hero.png"
    );

    let notes = client.java_patch_notes().await.unwrap();
    assert_eq!(notes.entries[0].patch_type, ReleaseType::Release);

    let detail = client
        .java_patch_note_detail(&notes.entries[0].content_path)
        .await
        .unwrap();
    assert!(detail.body.contains("Full changelog HTML"));

    let img = ContentImage {
        title: "icon".to_string(),
        url: "/v2/images/icon.png".to_string(),
        dimensions: None,
    };
    assert_eq!(
        img.resolved_url(DEFAULT_LAUNCHER_CONTENT_URL)
            .unwrap()
            .as_str(),
        "https://launchercontent.mojang.com/v2/images/icon.png"
    );

    // Path traversal or full URL injection must be rejected before network
    assert!(matches!(
        client
            .java_patch_note_detail("../secret")
            .await
            .unwrap_err(),
        Error::InvalidInput(_)
    ));
    assert!(matches!(
        client
            .java_patch_note_detail("https://evil.example/a.json")
            .await
            .unwrap_err(),
        Error::InvalidInput(_)
    ));
}

#[tokio::test]
async fn mojang_skin_variant_aliases_typed_attributes_blocklist_and_base64_error() {
    assert_eq!(
        serde_json::from_value::<SkinVariant>(json!("CLASSIC")).unwrap(),
        SkinVariant::Classic
    );
    assert_eq!(
        serde_json::from_value::<SkinVariant>(json!("SLIM")).unwrap(),
        SkinVariant::Slim
    );
    assert_eq!(
        serde_json::from_value::<SkinVariant>(json!("classic")).unwrap(),
        SkinVariant::Classic
    );
    assert_eq!(
        serde_json::from_value::<SkinVariant>(json!("slim")).unwrap(),
        SkinVariant::Slim
    );

    assert!(matches!(
        mcapi::profile::decode_textures_value("not!valid!base64"),
        Err(Error::Base64(_))
    ));

    let mock = MockServer::start().await;
    let blocked_uuid = McUuid::offline_player("Griefer");

    mock.on_get("/privacy/blocklist", move |req| {
        assert_eq!(req.header("authorization"), Some("Bearer mc-tok"));
        MockResponse::json(
            200,
            &json!({ "blockedProfiles": [blocked_uuid.to_undashed()] }),
        )
    });

    mock.on_get("/player/attributes", |_| {
        MockResponse::json(
            200,
            &json!({
                "privileges": {
                    "onlineChat": { "enabled": true },
                    "multiplayerServer": { "enabled": true },
                    "futurePrivilege": { "enabled": false }
                },
                "profanityFilterPreferences": {
                    "profanityFilterOn": true
                },
                "banStatus": {
                    "bannedScopes": {}
                }
            }),
        )
    });

    mock.on_post("/player/attributes", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(
            body["profanityFilterPreferences"]["profanityFilterOn"],
            false
        );
        assert!(body.get("privileges").is_none());
        MockResponse::json(
            200,
            &json!({
                "privileges": {
                    "onlineChat": { "enabled": true }
                },
                "profanityFilterPreferences": {
                    "profanityFilterOn": false
                },
                "banStatus": {
                    "bannedScopes": {
                        "MULTIPLAYER": {
                            "banId": "ban-1",
                            "reason": "test"
                        }
                    }
                }
            }),
        )
    });

    let client = MojangClient::new().unwrap().with_base_url(mock.base_url());
    let authed = client.authed("mc-tok");

    let blocklist: Blocklist = authed.blocklist().await.unwrap();
    assert_eq!(blocklist.blocked_profiles, vec![blocked_uuid]);

    let attrs: PlayerAttributes = authed.player_attributes().await.unwrap();
    assert!(attrs.privileges.online_chat.unwrap().enabled);
    assert_eq!(attrs.privileges.extra["futurePrivilege"]["enabled"], false);
    assert_eq!(
        attrs.profanity_filter_preferences.profanity_filter_on,
        Some(true)
    );
    assert!(attrs.ban_status.banned_scopes.is_empty());

    let updated = authed
        .update_player_attributes(
            &UpdatePlayerAttributesRequest::new().profanity_filter_preferences(
                ProfanityFilterPreferences {
                    profanity_filter_on: Some(false),
                    ..Default::default()
                },
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        updated.profanity_filter_preferences.profanity_filter_on,
        Some(false)
    );
    assert_eq!(
        updated.ban_status.banned_scopes["MULTIPLAYER"]
            .ban_id
            .as_deref(),
        Some("ban-1")
    );
}
