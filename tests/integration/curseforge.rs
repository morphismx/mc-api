use std::io::{Cursor, Seek, SeekFrom};

use mcapi::curseforge::models::{
    CategoriesQuery, FileStatus, GameVersionStatus, GameVersionTypeStatus, GamesQuery,
    ModDescriptionQuery, ModFilesQuery, ModLoaderType, ModLoadersQuery, ModSearchQuery,
    ModsSearchSortField, SortOrder,
};
use mcapi::curseforge::{
    CurseForgeClient, fingerprint, fingerprint_file, fingerprint_reader,
    fingerprint_reader_with_len,
};
use mcapi::{Error, HttpClient, Mirror, ResiliencePolicy, RewriteRule};
use serde_json::json;

use crate::common::{MockResponse, MockServer, TempFile};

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
fn fingerprint_strips_whitespace_and_streams_identically() {
    // Empty input with seed=1 -> MurmurHash2("", 0, 1)
    assert_eq!(fingerprint(b""), 0x5bd1_5e36);
    assert_eq!(fingerprint(b" \t\r\n "), 0x5bd1_5e36);

    let clean = fingerprint(b"hello_world");
    let padded_bytes = b"h e\tl\nl\ro_world ";
    let padded = fingerprint(padded_bytes);
    assert_eq!(clean, padded);
    assert_ne!(clean, 0);

    // Tail lengths 1, 2, 3, 4 and >64 KiB streaming consistency
    for sample in [
        &b"a"[..],
        &b"ab"[..],
        &b"abc"[..],
        &b"abcd"[..],
        &b"abcde"[..],
        &b"a b\tc\nd\re f g"[..],
    ] {
        let expected = fingerprint(sample);
        assert_eq!(fingerprint_reader(Cursor::new(sample)).unwrap(), expected);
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
    let expected_large = fingerprint(&large);

    // Seekable cursor starting at a non-zero offset hashes only the remainder
    let mut prefixed = b"IGNORED_PREFIX".to_vec();
    prefixed.extend_from_slice(&large);
    let mut cursor = Cursor::new(prefixed);
    cursor.seek(SeekFrom::Start(14)).unwrap();
    assert_eq!(fingerprint_reader(cursor).unwrap(), expected_large);

    let tmp = TempFile::new("mcapi_cf_fp_test", &large);
    assert_eq!(fingerprint_file(tmp.path()).unwrap(), expected_large);

    let missing_path = std::env::temp_dir().join("mcapi_definitely_missing_cf_file_12345.jar");
    assert!(matches!(fingerprint_file(&missing_path), Err(Error::Io(_))));
}

#[test]
fn murmur2_streaming_hasher_write_and_non_seek_reader() {
    use std::io::Read;

    use mcapi::curseforge::murmur2::{Murmur2Hasher, filtered_len, filtered_len_reader};

    struct NonSeekReader<R>(R);

    impl<R: Read> Read for NonSeekReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            self.0.read(buf)
        }
    }

    assert_eq!(filtered_len(b""), 0);
    assert_eq!(filtered_len(b" \t\r\n "), 0);
    assert_eq!(filtered_len(b"a b\tc\nd\re"), 5);

    assert_eq!(filtered_len_reader(NonSeekReader(&b""[..])).unwrap(), 0);
    assert_eq!(
        filtered_len_reader(NonSeekReader(&b" \t\r\n "[..])).unwrap(),
        0
    );
    assert_eq!(
        filtered_len_reader(NonSeekReader(&b"a b\tc\nd\re"[..])).unwrap(),
        5
    );

    let large: Vec<u8> = (0..150_000_usize)
        .map(|i| match i % 11 {
            0 => b' ',
            3 => b'\n',
            7 => b'\t',
            _ => (i % 251) as u8,
        })
        .collect();
    let expected = fingerprint(&large);
    let expected_len = filtered_len(&large);
    let reader_len = filtered_len_reader(NonSeekReader(large.as_slice())).unwrap();
    assert_eq!(reader_len as usize, expected_len);

    // Single-pass Read-only hashing matches two-pass/in-memory fingerprint
    assert_eq!(
        fingerprint_reader_with_len(NonSeekReader(large.as_slice()), reader_len).unwrap(),
        expected
    );

    // Murmur2Hasher via chunked update()
    let mut chunk_hasher = Murmur2Hasher::new(reader_len);
    for chunk in large.chunks(777) {
        chunk_hasher.update(chunk);
    }
    assert_eq!(chunk_hasher.finish().unwrap(), expected);

    // Murmur2Hasher via std::io::Write + std::io::copy
    let mut write_hasher = Murmur2Hasher::new(reader_len);
    std::io::copy(&mut NonSeekReader(large.as_slice()), &mut write_hasher).unwrap();
    assert_eq!(write_hasher.finish().unwrap(), expected);

    // Length mismatch (too short and too long) rejected with InvalidInput
    let mut short_hasher = Murmur2Hasher::new(5);
    short_hasher.update(b"abc");
    assert!(matches!(short_hasher.finish(), Err(Error::InvalidInput(_))));

    let mut long_hasher = Murmur2Hasher::new(2);
    long_hasher.update(b"abc");
    assert!(matches!(long_hasher.finish(), Err(Error::InvalidInput(_))));

    assert!(matches!(
        fingerprint_reader_with_len(NonSeekReader(&b"abc"[..]), 5),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        fingerprint_reader_with_len(NonSeekReader(&b"abc"[..]), 2),
        Err(Error::InvalidInput(_))
    ));
}

#[cfg(feature = "curseforge-cdn-fallback")]
#[test]
fn file_edge_download_url_fallback_formats_major_minor_and_spaces() {
    use mcapi::curseforge::models::{File, FileReleaseType};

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

#[test]
fn forward_compatible_unknown_numeric_enums_roundtrip() {
    let loader: ModLoaderType = serde_json::from_value(json!(99)).unwrap();
    assert_eq!(loader, ModLoaderType::Unknown(99));
    assert_eq!(serde_json::to_value(loader).unwrap(), json!(99));

    let status: FileStatus = serde_json::from_value(json!(42)).unwrap();
    assert_eq!(status, FileStatus::Unknown(42));
}

#[test]
fn query_builders_cover_all_fields() {
    let search_query = ModSearchQuery::minecraft()
        .category_ids([6, 17])
        .game_versions(["1.20.1", "1.21"])
        .mod_loader_types([ModLoaderType::Forge, ModLoaderType::NeoForge])
        .game_version_type_id(1)
        .author_id(42)
        .primary_author_id(99);
    let serialized = serde_json::to_value(&search_query).unwrap();
    assert_eq!(serialized["gameId"], 432);
    assert_eq!(serialized["categoryIds"], "[6,17]");
    assert_eq!(serialized["gameVersions"], "[\"1.20.1\",\"1.21\"]");
    assert_eq!(serialized["modLoaderTypes"], "[1,6]");
    assert_eq!(serialized["gameVersionTypeId"], 1);
    assert_eq!(serialized["authorId"], 42);
    assert_eq!(serialized["primaryAuthorId"], 99);

    let files_query = ModFilesQuery::new()
        .game_version("1.20.1")
        .mod_loader_type(ModLoaderType::Fabric)
        .game_version_type_id(7)
        .index(0)
        .page_size(20);
    let files_val = serde_json::to_value(&files_query).unwrap();
    assert_eq!(files_val["gameVersion"], "1.20.1");
    assert_eq!(files_val["modLoaderType"], 4);
    assert_eq!(files_val["gameVersionTypeId"], 7);
    assert_eq!(files_val["index"], 0);
    assert_eq!(files_val["pageSize"], 20);
}

#[tokio::test]
async fn mods_search_lookup_and_categories_endpoints() {
    let mock = MockServer::start().await;
    let mod_json = sample_mod_json(238222);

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
    mock.on_get_prefix("/v1/mods/238222/description", |req| {
        assert!(req.path.contains("raw=true"));
        MockResponse::json(200, &json!({ "data": "<p>JEI</p>" }))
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

    let single = cf.mod_info(238222).await.unwrap();
    assert_eq!(single.id, 238222);

    let batch = cf.mods(&[238222], Some(true)).await.unwrap();
    assert_eq!(batch.len(), 1);

    let desc = cf
        .mod_description(238222, &ModDescriptionQuery::new().raw(true))
        .await
        .unwrap();
    assert_eq!(desc, "<p>JEI</p>");

    let cats = cf.categories(&CategoriesQuery::minecraft()).await.unwrap();
    assert_eq!(cats[0].slug, "mc-mods");
}

#[tokio::test]
async fn games_minecraft_versions_and_modloaders_endpoints() {
    let mock = MockServer::start().await;

    mock.on_get_prefix("/v1/games", |req| {
        assert!(req.path.contains("pageSize=10"));
        MockResponse::json(
            200,
            &json!({
                "data": [],
                "pagination": { "index": 0, "pageSize": 10, "resultCount": 0, "totalCount": 0 }
            }),
        )
    });
    mock.on_get_prefix("/v1/minecraft/modloader", |req| {
        assert!(req.path.contains("includeAll=true"));
        MockResponse::json(200, &json!({ "data": [] }))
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

    let games = cf.games(&GamesQuery::new().page_size(10)).await.unwrap();
    assert!(games.data.is_empty());

    let loaders = cf
        .minecraft_modloaders(&ModLoadersQuery::new().include_all(true))
        .await
        .unwrap();
    assert!(loaders.is_empty());

    let versions = cf.minecraft_versions(None).await.unwrap();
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
async fn batch_files_and_fingerprints_endpoints() {
    let mock = MockServer::start().await;
    let file_json = sample_file_json(4690208, true);

    mock.on_post("/v1/mods/files", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["fileIds"], json!([101, 102]));
        MockResponse::json(
            200,
            &json!({ "data": [sample_file_json(101, true), sample_file_json(102, true)] }),
        )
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
    mock.on_post("/v1/fingerprints/432", |req| {
        let body: serde_json::Value = req.json_body().unwrap();
        assert_eq!(body["fingerprints"], json!([111, 999]));
        MockResponse::json(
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
        )
    });

    let client = CurseForgeClient::new("secret-cf-key")
        .unwrap()
        .with_base_url(mock.base_url());

    let files = client.files(&[101, 102]).await.unwrap();
    assert_eq!(files.len(), 2);

    let fp = client.match_fingerprints(&[123456]).await.unwrap();
    assert_eq!(fp.exact_matches.len(), 1);

    let matched = client
        .match_fingerprints_for_game(432, &[111, 999])
        .await
        .unwrap();
    assert_eq!(matched.exact_matches.len(), 1);
    assert_eq!(matched.exact_fingerprints, vec![111]);
    assert_eq!(matched.unmatched_fingerprints, Some(vec![999]));
}

#[tokio::test]
async fn mirror_withholds_api_key_and_falls_back_to_official() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;

    mirror_srv.on_get("/curseforge/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::empty(502)
    });
    official_srv.on_get("/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), Some("secret-cf-key"));
        MockResponse::json(200, &json!({ "data": sample_mod_json(238222) }))
    });

    let http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            format!("{}/curseforge", mirror_srv.base_url()),
        )]))
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    let cf = CurseForgeClient::from_http(http, Some("secret-cf-key"))
        .unwrap()
        .with_base_url(official_srv.base_url());

    let dbg = format!("{cf:?}");
    assert!(!dbg.contains("secret-cf-key"));
    assert!(dbg.contains("[REDACTED]"));

    let fetched = cf.mod_info(238222).await.unwrap();
    assert_eq!(fetched.name, "Just Enough Items (JEI)");

    // Mirror returning 200 HTML also falls back to official with x-api-key attached
    mirror_srv.on_get("/curseforge/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::text(200, "<html>mirror error page</html>")
    });
    let fetched_html_fallback = cf.mod_info(238222).await.unwrap();
    assert_eq!(fetched_html_fallback.id, 238222);

    // Keyless mirror client works without an API key
    mirror_srv.on_get("/curseforge/v1/mods/999", |_| {
        MockResponse::json(200, &json!({ "data": sample_mod_json(999) }))
    });
    let keyless = CurseForgeClient::keyless(Mirror::Custom(vec![RewriteRule::new(
        "https://api.curseforge.com",
        format!("{}/curseforge", mirror_srv.base_url()),
    )]))
    .unwrap();
    let m999 = keyless.mod_info(999).await.unwrap();
    assert_eq!(m999.id, 999);

    // Keyless mirror client with fallback_to_official(true) must NOT fall back to official api.curseforge.com
    let keyless_srv = MockServer::start().await;
    keyless_srv.on_get("/curseforge/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::empty(502)
    });
    let keyless_http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            "https://api.curseforge.com",
            format!("{}/curseforge", keyless_srv.base_url()),
        )]))
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    let keyless_fb = CurseForgeClient::from_http(keyless_http, None).unwrap();
    let err = keyless_fb.mod_info(238222).await.unwrap_err();
    assert!(matches!(
        err,
        Error::ApiStatus(ref e) if e.status == 502 && e.url.starts_with(&keyless_srv.base_url())
    ));
    assert_eq!(keyless_srv.recorded_requests().len(), 1);
}

#[tokio::test]
async fn withholds_api_key_on_prefix_colliding_mirror_and_handles_optional_urls() {
    let mock = MockServer::start().await;
    let official_base = format!("{}/cf", mock.base_url());
    let evil_mirror_base = format!("{}/cf-evil", mock.base_url());

    mock.on_get("/cf-evil/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), None);
        MockResponse::empty(502)
    });
    mock.on_get("/cf/v1/mods/238222", |req| {
        assert_eq!(req.header("x-api-key"), Some("secret-cf-key"));
        let mut mod_json = sample_mod_json(238222);
        mod_json["links"] = json!({
            "websiteUrl": "",
            "wikiUrl": "   ",
            "issuesUrl": null,
            "sourceUrl": "https://github.com/mezz/JustEnoughItems"
        });
        mod_json["authors"] = json!([{
            "id": 1,
            "name": "mezz",
            "url": "",
            "avatarUrl": null
        }]);
        let mut file_json = sample_file_json(4690208, false);
        file_json["downloadUrl"] = json!("   ");
        mod_json["latestFiles"] = json!([file_json]);
        MockResponse::json(200, &json!({ "data": mod_json }))
    });

    let http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            &official_base,
            &evil_mirror_base,
        )]))
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    let cf = CurseForgeClient::from_http(http, Some("secret-cf-key"))
        .unwrap()
        .with_base_url(&official_base);

    let fetched = cf.mod_info(238222).await.unwrap();
    assert!(fetched.links.website_url.is_none());
    assert!(fetched.links.wiki_url.is_none());
    assert!(fetched.links.issues_url.is_none());
    assert_eq!(
        fetched.links.source_url.as_ref().map(|u| u.as_str()),
        Some("https://github.com/mezz/JustEnoughItems")
    );
    assert!(fetched.authors[0].url.is_none());
    assert!(fetched.authors[0].avatar_url.is_none());
    assert!(fetched.latest_files[0].download_url.is_none());

    let mut bad_links = sample_mod_json(238222);
    bad_links["links"]["websiteUrl"] = json!("not a valid url");
    assert!(serde_json::from_value::<mcapi::curseforge::models::Mod>(bad_links).is_err());
}
