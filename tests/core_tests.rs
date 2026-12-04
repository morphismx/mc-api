mod common;

use std::time::Duration;

use common::{MockResponse, MockServer};
use mcapi::{Error, HttpCore, McUuid, Mirror, ResiliencePolicy, RewriteRule, encode_path_segment};
use serde_json::json;

#[test]
fn mc_uuid_roundtrip_and_offline_player() {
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
}

#[test]
fn mirror_rewrites_respect_segment_boundaries() {
    assert_eq!(
        Mirror::Bmclapi
            .rewrite_url("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"),
        "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url("https://resources.download.minecraft.net/ab/abcd"),
        "https://bmclapi2.bangbang93.com/assets/ab/abcd"
    );
    assert_eq!(
        Mirror::Mcim.rewrite_url("https://api.modrinth.com/v2/search?query=sodium"),
        "https://mod.mcimirror.top/modrinth/v2/search?query=sodium"
    );
    assert_eq!(
        Mirror::China.rewrite_url("https://api.curseforge.com/v1/mods/123"),
        "https://mod.mcimirror.top/curseforge/v1/mods/123"
    );
    // Should not rewrite unrelated host sharing prefix
    assert_eq!(
        Mirror::Mcim.rewrite_url("https://api.modrinth.com.evil.example/v2/project/a"),
        "https://api.modrinth.com.evil.example/v2/project/a"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url("https://meta.quiltmc.org/v3/versions/loader"),
        "https://bmclapi2.bangbang93.com/quilt-meta/v3/versions/loader"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url("https://dl.liteloader.com/versions/versions.json"),
        "https://bmclapi2.bangbang93.com/maven/com/mumfrey/liteloader/versions.json"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(
            "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json"
        ),
        "https://bmclapi2.bangbang93.com/forge/promos"
    );
    // MCIM download CDN rules
    assert_eq!(
        Mirror::Mcim.rewrite_url("https://cdn.modrinth.com/data/AANobbMI/versions/1/sodium.jar"),
        "https://mod.mcimirror.top/data/AANobbMI/versions/1/sodium.jar"
    );
    assert_eq!(
        Mirror::China.rewrite_url("https://edge.forgecdn.net/files/4690/208/jei.jar"),
        "https://mod.mcimirror.top/files/4690/208/jei.jar"
    );
    assert_eq!(
        Mirror::China.rewrite_url("https://mediafilez.forgecdn.net/files/4690/208/jei.jar"),
        "https://mod.mcimirror.top/files/4690/208/jei.jar"
    );
    assert_eq!(
        Mirror::Mcim.rewrite_url("https://cdn.modrinth.com.evil.example/data/x"),
        "https://cdn.modrinth.com.evil.example/data/x"
    );
}

#[test]
fn mirror_candidate_urls_orders_mirrors_and_deduplicates() {
    let official = "https://cdn.modrinth.com/data/AANobbMI/versions/1/sodium.jar";
    assert_eq!(Mirror::Official.candidate_urls(official), vec![official]);
    assert_eq!(
        Mirror::Mcim.candidate_urls(official),
        vec![
            "https://mod.mcimirror.top/data/AANobbMI/versions/1/sodium.jar".to_string(),
            official.to_string(),
        ]
    );

    let combined = Mirror::Combined(vec![
        Mirror::Custom(vec![RewriteRule::new(
            "https://cdn.modrinth.com",
            "https://mirror-a.example",
        )]),
        Mirror::China,
        Mirror::Mcim, // duplicate of China's MCIM target
    ]);
    let candidates = combined.candidate_urls(official);
    assert_eq!(
        candidates,
        vec![
            "https://mirror-a.example/data/AANobbMI/versions/1/sodium.jar".to_string(),
            "https://mod.mcimirror.top/data/AANobbMI/versions/1/sodium.jar".to_string(),
            official.to_string(),
        ]
    );
    assert_eq!(candidates[0], combined.rewrite_url(official));
}

#[tokio::test]
async fn rate_limit_fast_fail_and_auto_retry() {
    let server = MockServer::start().await;
    server.enqueue(
        MockResponse::text(429, "slow down")
            .with_header("Retry-After", "0")
            .with_header("X-Ratelimit-Limit", "300")
            .with_header("X-Ratelimit-Remaining", "0"),
    );

    let core = HttpCore::new().unwrap();
    let url = format!("{}/test", server.base_url());
    let err = core.get_text(&url).await.unwrap_err();
    match err {
        Error::RateLimitExceeded {
            retry_after_secs,
            limit,
            remaining,
        } => {
            assert_eq!(retry_after_secs, 0);
            assert_eq!(limit, Some(300));
            assert_eq!(remaining, Some(0));
        }
        other => panic!("expected RateLimitExceeded, got {other:?}"),
    }

    // Now test auto retry
    server.enqueue(MockResponse::text(429, "slow down").with_header("Retry-After", "0"));
    server.enqueue(MockResponse::json(200, &json!({ "ok": true })));

    let retrying = HttpCore::builder()
        .resilience(ResiliencePolicy {
            auto_retry_rate_limit: true,
            max_retries: 2,
            max_retry_wait: Duration::from_secs(1),
            ..Default::default()
        })
        .build()
        .unwrap();

    let val: serde_json::Value = retrying.get_json(&url).await.unwrap();
    assert_eq!(val["ok"], true);
}

#[tokio::test]
async fn mirror_fallback_to_official_when_enabled() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;

    mirror_srv.on_get("/data.json", |_| MockResponse::text(502, "bad gateway"));
    official_srv.on_get("/data.json", |_| {
        MockResponse::json(200, &json!({ "source": "official" }))
    });

    let core = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(ResiliencePolicy {
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();

    let val: serde_json::Value = core
        .get_json(&format!("{}/data.json", official_srv.base_url()))
        .await
        .unwrap();
    assert_eq!(val["source"], "official");
    assert_eq!(mirror_srv.recorded_requests().len(), 1);
    assert_eq!(official_srv.recorded_requests().len(), 1);
}

#[tokio::test]
async fn optional_json_404_falls_back_to_official_and_direct_bypasses_mirror() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;

    mirror_srv.on_get("/item.json", |_| MockResponse::empty(404));
    official_srv.on_get("/item.json", |_| {
        MockResponse::json(200, &json!({ "from": "official" }))
    });
    official_srv.on_post("/secret", |req| {
        MockResponse::json(200, &json!({ "body": req.body_text() }))
    });

    let core = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(ResiliencePolicy {
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();

    let url = format!("{}/item.json", official_srv.base_url());
    let val: Option<serde_json::Value> = core
        .send_optional_json(&url, |c, target| c.get(target))
        .await
        .unwrap();
    assert_eq!(val.unwrap()["from"], "official");

    let direct_url = format!("{}/secret", official_srv.base_url());
    let resp: serde_json::Value = core
        .post_direct_json(&direct_url, &json!({ "tok": "abc" }))
        .await
        .unwrap();
    assert!(resp["body"].as_str().unwrap().contains("abc"));
    assert_eq!(mirror_srv.recorded_requests().len(), 1);
}

#[tokio::test]
async fn utf8_error_truncation_authed_debug_and_path_encoding() {
    let server = MockServer::start().await;
    let chinese_err = "错误".repeat(100); // 600 UTF-8 bytes, 240th byte is inside a 3-byte char
    server.enqueue(MockResponse::text(500, chinese_err));

    let core = HttpCore::new().unwrap();
    let err = core
        .get_text(&format!("{}/utf8", server.base_url()))
        .await
        .unwrap_err();
    match err {
        Error::ApiStatus { message, .. } => assert!(message.ends_with("...")),
        other => panic!("expected ApiStatus, got {other:?}"),
    }

    assert_eq!(
        encode_path_segment("1.0.0+fabric").unwrap(),
        "1.0.0%2Bfabric"
    );
    assert_eq!(
        encode_path_segment("史蒂夫").unwrap(),
        "%E5%8F%B2%E8%92%82%E5%A4%AB"
    );
    assert!(encode_path_segment("../etc").is_err());
    assert!(encode_path_segment("..").is_err());
    assert!(encode_path_segment("").is_err());
}

#[tokio::test]
async fn get_stream_routes_through_mirror_and_falls_back_to_official() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;
    let payload = b"minecraft-library-jar-bytes".repeat(16);

    mirror_srv.enqueue(MockResponse::empty(503));
    let payload_clone = payload.clone();
    official_srv.on_get("/libs/example.jar", move |_| MockResponse {
        status: 200,
        headers: vec![("Content-Type".into(), "application/octet-stream".into())],
        body: payload_clone.clone(),
    });

    let core = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(ResiliencePolicy {
            max_retries: 0,
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();

    let official_url = format!("{}/libs/example.jar", official_srv.base_url());
    let mut resp = core.get_stream(&official_url).await.unwrap();
    let mut collected = Vec::new();
    while let Some(chunk) = resp.chunk().await.unwrap() {
        collected.extend_from_slice(&chunk);
    }
    assert_eq!(collected, payload);
}

#[tokio::test]
async fn mirror_json_parse_failure_falls_back_to_official() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;

    mirror_srv.on_get("/data.json", |_| {
        MockResponse::text(200, "<html><body>Mirror WAF challenge</body></html>")
    });
    official_srv.on_get("/data.json", |_| {
        MockResponse::json(200, &json!({ "source": "official-get" }))
    });
    mirror_srv.on_post("/batch", |_| MockResponse::text(200, "{\"truncated\":"));
    official_srv.on_post("/batch", |_| {
        MockResponse::json(200, &json!({ "source": "official-post" }))
    });
    mirror_srv.on_get("/optional.json", |_| {
        MockResponse::text(200, "<html>not json</html>")
    });
    official_srv.on_get("/optional.json", |_| {
        MockResponse::json(200, &json!({ "source": "official-opt" }))
    });

    let core = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(ResiliencePolicy {
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();

    let v_get: serde_json::Value = core
        .get_json(&format!("{}/data.json", official_srv.base_url()))
        .await
        .unwrap();
    assert_eq!(v_get["source"], "official-get");

    let v_post: serde_json::Value = core
        .post_json(
            &format!("{}/batch", official_srv.base_url()),
            &json!({ "ids": [1] }),
        )
        .await
        .unwrap();
    assert_eq!(v_post["source"], "official-post");

    let v_opt: Option<serde_json::Value> = core
        .send_optional_json(
            &format!("{}/optional.json", official_srv.base_url()),
            |c, u| c.get(u),
        )
        .await
        .unwrap();
    assert_eq!(v_opt.unwrap()["source"], "official-opt");

    // Disabled fallback surfaces the decode error directly
    let no_fallback = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .build()
        .unwrap();
    assert!(
        no_fallback
            .get_json::<serde_json::Value>(&format!("{}/data.json", official_srv.base_url()))
            .await
            .is_err()
    );
}

#[test]
fn error_status_code_and_helpers() {
    let not_found = Error::ApiStatus {
        status: 404,
        url: "https://api.modrinth.com/v2/project/missing".to_string(),
        message: "Not Found".to_string(),
        body: String::new(),
    };
    assert_eq!(not_found.status_code(), Some(404));
    assert!(not_found.is_not_found());
    assert!(!not_found.is_rate_limited());

    let rate = Error::RateLimitExceeded {
        retry_after_secs: 30,
        limit: Some(300),
        remaining: Some(0),
    };
    assert_eq!(rate.status_code(), Some(429));
    assert!(rate.is_rate_limited());
    assert!(!rate.is_not_found());

    let invalid = Error::InvalidInput("bad".to_string());
    assert_eq!(invalid.status_code(), None);
    assert!(!invalid.is_not_found());
}
