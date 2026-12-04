mod common;

use std::io::{Cursor, Seek, SeekFrom};

use common::{MockResponse, MockServer};
use mcapi::curseforge::models::{
    File, FileReleaseType, FileStatus, GameVersionStatus, GameVersionTypeStatus, ModLoaderType,
    ModSearchQuery, ModsSearchSortField, SortOrder,
};
use mcapi::curseforge::{
    CurseForgeClient, Murmur2Hasher, cf_fingerprint, cf_fingerprint_file, cf_fingerprint_read_seek,
    cf_fingerprint_reader, cf_fingerprint_with_len,
};
use mcapi::{HttpCore, Mirror, ResiliencePolicy, RewriteRule};
use serde_json::json;

fn sample_file_json(id: u32, with_url: bool) -> serde_json::Value {
    json!({
        "id": id,
        "gameId": 432,
        "modId": 238222,
        "isAvailable": true,
        "displayName": "jei-1.20.1-forge-15.2.0.27.jar",
        "fileName": "jei-1.20.1-forge-15.2.0.27.jar",
        "releaseType": 1,
        "fileStatus": 4,
        "hashes": [{ "value": "abcdef", "algo": 1 }],
        "fileDate": "2023-08-01T12:00:00Z",
        "fileLength": 123456,
        "downloadCount": 999999,
        "downloadUrl": if with_url { Some("https://edge.forgecdn.net/files/4690/208/jei.jar") } else { None::<&str> },
        "gameVersions": ["1.20.1", "Forge"],
        "sortableGameVersions": [],
        "dependencies": [{ "modId": 100, "relationType": 3 }],
        "fileFingerprint": 3307152525_u64,
        "modules": []
    })
}

fn sample_mod_json(id: u32) -> serde_json::Value {
    json!({
        "id": id,
        "gameId": 432,
        "name": "Just Enough Items (JEI)",
        "slug": "jei",
        "links": {
            "websiteUrl": "https://www.curseforge.com/minecraft/mc-mods/jei",
            "wikiUrl": "",
            "sourceUrl": "https://github.com/mezz/JustEnoughItems"
        },
        "summary": "View Items and Recipes",
        "status": 4,
        "downloadCount": 250000000,
        "isFeatured": true,
        "primaryCategoryId": 421,
        "categories": [],
        "authors": [{
            "id": 1,
            "name": "mezz",
            "url": "https://www.curseforge.com/members/mezz"
        }],
        "screenshots": [],
        "mainFileId": 4690208,
        "latestFiles": [sample_file_json(4690208, true)],
        "latestFilesIndexes": [],
        "dateCreated": "2015-11-26T00:00:00Z",
        "dateModified": "2024-01-01T00:00:00Z",
        "dateReleased": "2023-08-01T12:00:00Z"
    })
}

#[test]
fn cf_fingerprint_strips_whitespace_and_streams_identically() {
    // Empty input with seed=1 -> MurmurHash2("", 0, 1)
    assert_eq!(cf_fingerprint(b""), 0x5bd1_5e36);
    assert_eq!(cf_fingerprint(b" \t\r\n "), 0x5bd1_5e36);

    let clean = cf_fingerprint(b"hello_world");
    let padded_bytes = b"h e\tl\nl\ro_world ";
    let padded = cf_fingerprint(padded_bytes);
    assert_eq!(clean, padded);
    assert_ne!(clean, 0);
    assert_eq!(cf_fingerprint_reader(&padded_bytes[..]).unwrap(), clean);

    // Tail lengths 1, 2, 3, 4 and >64 KiB streaming consistency
    for sample in [
        &b"a"[..],
        &b"ab"[..],
        &b"abc"[..],
        &b"abcd"[..],
        &b"abcde"[..],
        &b"a b\tc\nd\re f g"[..],
    ] {
        let expected = cf_fingerprint(sample);
        let filtered_len = sample
            .iter()
            .filter(|&&b| !matches!(b, 9 | 10 | 13 | 32))
            .count() as u32;
        assert_eq!(
            cf_fingerprint_with_len(sample, filtered_len).unwrap(),
            expected
        );
        assert_eq!(
            cf_fingerprint_read_seek(Cursor::new(sample)).unwrap(),
            expected
        );
        // Feed 1 byte at a time into Murmur2Hasher
        let mut hasher = Murmur2Hasher::new(filtered_len);
        for chunk in sample.chunks(1) {
            hasher.update(chunk);
        }
        assert_eq!(hasher.finish(), expected);
    }

    // Large payload (> 128 KiB, crossing multiple 64 KiB streaming buffers) + file on disk
    let large: Vec<u8> = (0..150_000_usize)
        .map(|i| match i % 11 {
            0 => b' ',
            3 => b'\n',
            7 => b'\t',
            _ => (i % 251) as u8,
        })
        .collect();
    let expected_large = cf_fingerprint(&large);
    assert_eq!(cf_fingerprint_reader(&large[..]).unwrap(), expected_large);

    // Seekable cursor starting at a non-zero offset hashes only the remainder
    let mut prefixed = b"IGNORED_PREFIX".to_vec();
    prefixed.extend_from_slice(&large);
    let mut cursor = Cursor::new(prefixed);
    cursor.seek(SeekFrom::Start(14)).unwrap();
    assert_eq!(cf_fingerprint_read_seek(cursor).unwrap(), expected_large);

    let tmp_path = std::env::temp_dir().join(format!(
        "mcapi_cf_fp_test_{}_{}.bin",
        std::process::id(),
        expected_large
    ));
    std::fs::write(&tmp_path, &large).unwrap();
    let file_fp = cf_fingerprint_file(&tmp_path).unwrap();
    let _ = std::fs::remove_file(&tmp_path);
    assert_eq!(file_fp, expected_large);
}

#[test]
fn file_edge_download_url_fallback_formats_major_minor_and_spaces() {
    let mut raw = sample_file_json(4690208, false);
    raw["fileName"] = json!("My Mod Pack 1.0.zip");
    let file: File = serde_json::from_value(raw).unwrap();
    assert_eq!(file.file_fingerprint, 3307152525_u32);
    assert_eq!(file.release_type, FileReleaseType::Release);
    assert_eq!(file.file_status, FileStatus::Approved);
    let url = file.edge_download_url().unwrap();
    assert_eq!(
        url.as_str(),
        "https://edge.forgecdn.net/files/4690/208/My%20Mod%20Pack%201.0.zip"
    );
}

#[tokio::test]
async fn curseforge_client_endpoints_and_api_key_header() {
    let mock = MockServer::start().await;
    let mod_json = sample_mod_json(238222);
    let file_json = sample_file_json(4690208, true);

    mock.on_get_prefix("/v1/mods/search", move |req| {
        assert_eq!(req.header("x-api-key"), Some("secret-cf-key"));
        assert!(req.path.contains("gameId=432"));
        assert!(req.path.contains("searchFilter=jei"));
        assert!(req.path.contains("modLoaderType=1"));
        MockResponse::json(
            200,
            &json!({
                "data": [mod_json.clone()],
                "pagination": { "index": 0, "pageSize": 20, "resultCount": 1, "totalCount": 1 }
            }),
        )
    });

    mock.on_get("/v1/mods/238222", {
        let m = sample_mod_json(238222);
        move |_| MockResponse::json(200, &json!({ "data": m }))
    });

    mock.on_post("/v1/mods", {
        let m = sample_mod_json(238222);
        move |req| {
            let body: serde_json::Value = req.json_body().unwrap();
            assert_eq!(body["modIds"], json!([238222]));
            MockResponse::json(200, &json!({ "data": [m] }))
        }
    });

    mock.on_post("/v1/fingerprints", move |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["fingerprints"], json!([123456]));
        MockResponse::json(
            200,
            &json!({
                "data": {
                    "isCacheBuilt": true,
                    "exactMatches": [{
                        "id": 238222,
                        "file": file_json.clone(),
                        "latestFiles": []
                    }],
                    "exactFingerprints": [123456],
                    "partialMatches": [],
                    "partialMatchFingerprints": {},
                    "installedFingerprints": [123456],
                    "unmatchedFingerprints": []
                }
            }),
        )
    });

    mock.on_get("/v1/categories?gameId=432", |_| {
        MockResponse::json(
            200,
            &json!({
                "data": [{
                    "id": 6,
                    "gameId": 432,
                    "name": "Mods",
                    "slug": "mc-mods",
                    "url": "https://www.curseforge.com/minecraft/mc-mods",
                    "iconUrl": "https://media.forgecdn.net/avatars/0/0/icon.png",
                    "dateModified": "2024-01-01T00:00:00Z"
                }]
            }),
        )
    });

    mock.on_get("/v1/minecraft/version", |_| {
        MockResponse::json(
            200,
            &json!({
                "data": [{
                    "id": 999,
                    "gameVersionId": 1000,
                    "versionString": "1.20.1",
                    "jarDownloadUrl": "https://piston-data.mojang.com/client.jar",
                    "jsonDownloadUrl": "https://piston-meta.mojang.com/v1/packages/1.20.1.json",
                    "approved": true,
                    "dateModified": "2023-06-12T00:00:00Z",
                    "gameVersionTypeId": 75125,
                    "gameVersionStatus": 1,
                    "gameVersionTypeStatus": 1
                }]
            }),
        )
    });

    let cf = CurseForgeClient::new("secret-cf-key")
        .unwrap()
        .with_base_url(mock.base_url());

    let results = cf
        .search_mods(
            &ModSearchQuery::minecraft()
                .search_filter("jei")
                .mod_loader_type(ModLoaderType::Forge)
                .sort_field(ModsSearchSortField::TotalDownloads)
                .sort_order(SortOrder::Descending),
        )
        .await
        .unwrap();
    assert_eq!(results.pagination.total_count, 1);
    assert_eq!(results.data[0].slug, "jei");

    let single = cf.get_mod(238222).await.unwrap();
    assert_eq!(single.id, 238222);

    let batch = cf.get_mods(&[238222], Some(true)).await.unwrap();
    assert_eq!(batch.len(), 1);

    let fp = cf.match_fingerprints(&[123456]).await.unwrap();
    assert_eq!(fp.exact_matches.len(), 1);

    let cats = cf.get_categories(432, None, None).await.unwrap();
    assert_eq!(cats[0].slug, "mc-mods");

    let versions = cf.get_minecraft_versions(None).await.unwrap();
    assert_eq!(versions[0].version_string, "1.20.1");
    assert_eq!(versions[0].game_version_status, GameVersionStatus::Approved);
    assert_eq!(
        versions[0].game_version_type_status,
        GameVersionTypeStatus::Normal
    );
    assert!(versions[0].approved);
    assert!(versions[0].json_download_url.is_some());
}

#[tokio::test]
async fn curseforge_mirror_withholds_api_key_and_attaches_on_official_fallback() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;
    let m = sample_mod_json(238222);

    mirror_srv.on_get("/curseforge/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::empty(502)
    });
    official_srv.on_get("/v1/mods/238222", move |req| {
        assert_eq!(req.header("x-api-key"), Some("secret-cf-key"));
        MockResponse::json(200, &json!({ "data": m }))
    });

    let http = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            format!("{}/curseforge", mirror_srv.base_url()),
        )]))
        .resilience(ResiliencePolicy {
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();
    let cf = CurseForgeClient::from_http(http, Some("secret-cf-key"))
        .unwrap()
        .with_base_url(official_srv.base_url());

    let dbg = format!("{cf:?}");
    assert!(!dbg.contains("secret-cf-key"));
    assert!(dbg.contains("[REDACTED]"));

    let fetched = cf.get_mod(238222).await.unwrap();
    assert_eq!(fetched.name, "Just Enough Items (JEI)");

    // Keyless mirror client works without an API key
    mirror_srv.on_get("/curseforge/v1/mods/999", |_| {
        MockResponse::json(200, &json!({ "data": sample_mod_json(999) }))
    });
    let keyless = CurseForgeClient::with_mirror(Mirror::Custom(vec![RewriteRule::new(
        "https://api.curseforge.com",
        format!("{}/curseforge", mirror_srv.base_url()),
    )]))
    .unwrap();
    let m999 = keyless.get_mod(999).await.unwrap();
    assert_eq!(m999.id, 999);
}

#[test]
fn forward_compatible_unknown_numeric_enums_roundtrip() {
    let loader: ModLoaderType = serde_json::from_value(json!(99)).unwrap();
    assert_eq!(loader, ModLoaderType::Unknown(99));
    assert_eq!(serde_json::to_value(loader).unwrap(), json!(99));

    let status: FileStatus = serde_json::from_value(json!(42)).unwrap();
    assert_eq!(status, FileStatus::Unknown(42));
}

#[tokio::test]
async fn chunked_files_lookup() {
    let mock = MockServer::start().await;
    mock.enqueue(MockResponse::json(
        200,
        &json!({ "data": [sample_file_json(101, true)] }),
    ));
    mock.enqueue(MockResponse::json(
        200,
        &json!({ "data": [sample_file_json(102, true)] }),
    ));
    let client = CurseForgeClient::new("secret-cf-key")
        .unwrap()
        .with_base_url(mock.base_url());
    let files = client.get_files_chunked(&[101, 102], 1).await.unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(mock.recorded_requests().len(), 2);
}

#[tokio::test]
async fn chunked_fingerprints_lookup_and_mirror_parse_fallback() {
    let mock = MockServer::start().await;
    mock.enqueue(MockResponse::json(
        200,
        &json!({
            "data": {
                "isCacheBuilt": true,
                "exactMatches": [{
                    "id": 100,
                    "file": sample_file_json(1001, true),
                    "latestFiles": []
                }],
                "exactFingerprints": [111],
                "partialMatches": [],
                "partialMatchFingerprints": { "100": [111] },
                "installedFingerprints": [111],
                "unmatchedFingerprints": [999]
            }
        }),
    ));
    mock.enqueue(MockResponse::json(
        200,
        &json!({
            "data": {
                "isCacheBuilt": true,
                "exactMatches": [{
                    "id": 200,
                    "file": sample_file_json(1002, true),
                    "latestFiles": []
                }],
                "exactFingerprints": [222],
                "partialMatches": [],
                "partialMatchFingerprints": { "200": [222] },
                "installedFingerprints": [222],
                "unmatchedFingerprints": [888]
            }
        }),
    ));

    let client = CurseForgeClient::new("secret-cf-key")
        .unwrap()
        .with_base_url(mock.base_url());

    // Empty input does not hit network
    let empty = client.match_fingerprints_chunked(&[], 100).await.unwrap();
    assert!(empty.exact_matches.is_empty());
    assert!(mock.recorded_requests().is_empty());

    let merged = client
        .match_fingerprints_for_game_chunked(432, &[111, 222, 999, 888], 2)
        .await
        .unwrap();
    assert_eq!(mock.recorded_requests().len(), 2);
    assert_eq!(merged.exact_matches.len(), 2);
    assert_eq!(merged.exact_fingerprints, vec![111, 222]);
    assert_eq!(merged.unmatched_fingerprints, Some(vec![999, 888]));
    assert_eq!(merged.partial_match_fingerprints["100"], json!([111]));
    assert_eq!(merged.partial_match_fingerprints["200"], json!([222]));

    // Mirror returning 200 HTML falls back to official with x-api-key attached
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;
    mirror_srv.on_get("/curseforge/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::text(200, "<html>mirror error page</html>")
    });
    official_srv.on_get("/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), Some("secret-cf-key"));
        MockResponse::json(200, &json!({ "data": sample_mod_json(238222) }))
    });
    let http = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            format!("{}/curseforge", mirror_srv.base_url()),
        )]))
        .resilience(ResiliencePolicy {
            fallback_to_official: true,
            ..Default::default()
        })
        .build()
        .unwrap();
    let cf = CurseForgeClient::from_http(http, Some("secret-cf-key"))
        .unwrap()
        .with_base_url(official_srv.base_url());
    let fetched = cf.get_mod(238222).await.unwrap();
    assert_eq!(fetched.id, 238222);
}
