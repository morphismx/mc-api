mod common;

use common::{MockResponse, MockServer};
use mcapi::{
    ApiStatusError, Error, HttpClient, McApi, McUuid, Mirror, ResiliencePolicy, RewriteRule,
};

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

    let raw_uuid: mcapi::uuid::Uuid = *offline.as_ref();
    assert_eq!(offline, raw_uuid);
    assert_eq!(raw_uuid, offline);
    let _reexport_uuid: mcapi::reexports::uuid::Uuid = raw_uuid;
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
async fn stream_routes_through_mirror_and_falls_back_to_official() {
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

    let http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(
            ResiliencePolicy::new()
                .max_retries(0)
                .fallback_to_official(true),
        )
        .build()
        .unwrap();

    let official_url = format!("{}/libs/example.jar", official_srv.base_url());
    let mut resp = http.stream(&official_url).await.unwrap();
    let mut collected = Vec::new();
    while let Some(chunk) = resp.chunk().await.unwrap() {
        collected.extend_from_slice(&chunk);
    }
    assert_eq!(collected, payload);
}

#[test]
fn mcapi_builder_configures_http_client_and_reqwest_client() {
    let api = McApi::builder()
        .user_agent("mcapi-builder-test/1.0")
        .mirror(Mirror::China)
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    assert_eq!(api.http().user_agent(), "mcapi-builder-test/1.0");
    assert_eq!(api.http().mirror(), &Mirror::China);
    assert!(api.http().resilience().fallback_to_official);
    let _raw: &mcapi::reexports::reqwest::Client = api.http().reqwest_client();
    let _parsed: mcapi::reexports::url::Url =
        mcapi::reexports::url::Url::parse("https://api.modrinth.com").unwrap();
    let _val: mcapi::reexports::serde_json::Value = mcapi::reexports::serde_json::Value::Null;
}

#[test]
fn error_status_code_and_helpers() {
    assert!(std::mem::size_of::<Error>() <= 48);

    let not_found = Error::ApiStatus(Box::new(ApiStatusError::new(
        404,
        "https://api.modrinth.com/v2/project/missing",
        "Not Found",
        "",
    )));
    assert_eq!(not_found.status_code(), Some(404));
    assert!(not_found.is_not_found());
    assert!(!not_found.is_rate_limited());
    assert_eq!(not_found.api_status_error().map(|e| e.status), Some(404));

    let rate = Error::RateLimitExceeded {
        retry_after_secs: Some(30),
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
