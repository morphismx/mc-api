use mcapi::{HttpClient, McApi, Mirror, ResiliencePolicy, RewriteRule};

use crate::common::{MockResponse, MockServer};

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

#[test]
fn http_client_candidate_urls_respects_fallback_to_official() {
    let official = "https://cdn.modrinth.com/data/AANobbMI/versions/1/sodium.jar";
    let mcim = "https://mod.mcimirror.top/data/AANobbMI/versions/1/sodium.jar";

    let official_client = HttpClient::new().unwrap();
    assert_eq!(official_client.candidate_urls(official), vec![official]);

    // Single mirror without official fallback omits official URL
    let single_no_fb = HttpClient::builder()
        .mirror(Mirror::Mcim)
        .resilience(ResiliencePolicy::new().fallback_to_official(false))
        .build()
        .unwrap();
    assert_eq!(single_no_fb.candidate_urls(official), vec![mcim]);

    // Single mirror with official fallback appends official URL
    let single_with_fb = HttpClient::builder()
        .mirror(Mirror::Mcim)
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    assert_eq!(
        single_with_fb.candidate_urls(official),
        vec![mcim.to_string(), official.to_string()]
    );

    // Multi-mirror keeps all mirror candidates when stripping official URL
    let combined = Mirror::Combined(vec![
        Mirror::Custom(vec![RewriteRule::new(
            "https://cdn.modrinth.com",
            "https://mirror-a.example",
        )]),
        Mirror::Mcim,
    ]);
    let multi_no_fb = HttpClient::builder()
        .mirror(combined.clone())
        .resilience(ResiliencePolicy::new().fallback_to_official(false))
        .build()
        .unwrap();
    assert_eq!(
        multi_no_fb.candidate_urls(official),
        vec![
            "https://mirror-a.example/data/AANobbMI/versions/1/sodium.jar".to_string(),
            mcim.to_string(),
        ]
    );

    let multi_with_fb = HttpClient::builder()
        .mirror(combined)
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    assert_eq!(
        multi_with_fb.candidate_urls(official),
        vec![
            "https://mirror-a.example/data/AANobbMI/versions/1/sodium.jar".to_string(),
            mcim.to_string(),
            official.to_string(),
        ]
    );

    // Unmatched URL always keeps the original URL even with fallback_to_official(false)
    let unmatched = "https://example.com/custom.jar";
    assert_eq!(single_no_fb.candidate_urls(unmatched), vec![unmatched]);
}

#[tokio::test]
async fn stream_routes_through_mirror_and_falls_back_to_official() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;
    let payload = b"minecraft-library-jar-bytes".repeat(16);

    mirror_srv.enqueue(MockResponse::empty(503));
    let payload_clone = payload.clone();
    official_srv.on_get("/libs/example.jar", move |_| {
        MockResponse::bytes(200, "application/octet-stream", payload_clone.clone())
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
