mod common;

use common::{MockResponse, MockServer};
use mcapi::modrinth::ModrinthClient;
#[cfg(feature = "modrinth-write")]
use mcapi::modrinth::models::{
    AddGalleryImageRequest, CreateProjectRequest, CreateVersionRequest, ModifyGalleryImageRequest,
    UploadFile,
};
use mcapi::modrinth::models::{
    Facet, FacetBuilder, FacetOperator, HashAlgorithm, LatestVersionsRequest, ModeratorMessage,
    Project, ProjectType, SearchIndex, SearchQuery, SideSupport, VersionType, VersionsQuery,
};
use mcapi::{Error, HttpClient, Mirror, ResiliencePolicy, RewriteRule};
use serde_json::json;

fn sample_project_json(id: &str, slug: &str) -> serde_json::Value {
    json!({
        "id": id,
        "slug": slug,
        "project_type": "mod",
        "team": "team0001",
        "title": "Sodium",
        "description": "Fast rendering engine",
        "body": "# Sodium",
        "published": "2020-07-01T00:00:00Z",
        "updated": "2024-01-01T00:00:00Z",
        "status": "approved",
        "license": { "id": "LGPL-3.0-only", "name": "LGPL-3.0" },
        "client_side": "required",
        "server_side": "unsupported",
        "downloads": 50000000,
        "followers": 10000,
        "categories": ["optimization"],
        "additional_categories": [],
        "game_versions": ["1.20.1"],
        "loaders": ["fabric"],
        "versions": ["ver00001"]
    })
}

fn sample_version_json(id: &str, project_id: &str) -> serde_json::Value {
    json!({
        "id": id,
        "project_id": project_id,
        "author_id": "user0001",
        "featured": true,
        "name": "Sodium 0.5.3",
        "version_number": "mc1.20.1-0.5.3",
        "date_published": "2023-09-01T00:00:00Z",
        "downloads": 12345,
        "version_type": "release",
        "status": "listed",
        "files": [{
            "hashes": {
                "sha1": "0123456789abcdef0123456789abcdef01234567",
                "sha512": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
            },
            "url": "https://cdn.modrinth.com/data/AANobbMI/versions/ver00001/sodium.jar",
            "filename": "sodium-fabric-mc1.20.1-0.5.3.jar",
            "primary": true,
            "size": 987654
        }],
        "dependencies": [],
        "game_versions": ["1.20.1"],
        "loaders": ["fabric"]
    })
}

#[test]
fn facet_builder_produces_valid_cnf_json() {
    let facets = FacetBuilder::new()
        .and(Facet::ProjectType(ProjectType::Mod))
        .or_group([
            Facet::Categories("fabric".to_string()),
            Facet::Categories("quilt".to_string()),
        ])
        .and(Facet::Downloads(FacetOperator::GreaterOrEqual, 1000));

    assert_eq!(
        facets.to_json_string(),
        r#"[["project_type:mod"],["categories:fabric","categories:quilt"],["downloads>=1000"]]"#
    );
}

#[tokio::test]
async fn modrinth_search_project_and_hash_update_endpoints() {
    let mock = MockServer::start().await;
    let proj = sample_project_json("AANobbMI", "sodium");
    let ver = sample_version_json("ver00001", "AANobbMI");

    mock.on_get_prefix("/v2/search", |req| {
        assert!(req.path.contains("query=sodium"));
        assert!(req.path.contains("index=downloads"));
        MockResponse::json(
            200,
            &json!({
                "hits": [{
                    "project_id": "AANobbMI",
                    "project_type": "mod",
                    "slug": "sodium",
                    "author": "jellysquid3",
                    "title": "Sodium",
                    "description": "Fast rendering",
                    "categories": ["optimization"],
                    "display_categories": ["optimization"],
                    "versions": ["1.20.1"],
                    "downloads": 50000000,
                    "follows": 10000,
                    "date_created": "2020-07-01T00:00:00Z",
                    "date_modified": "2024-01-01T00:00:00Z",
                    "license": "LGPL-3.0-only",
                    "client_side": "required",
                    "server_side": "unsupported"
                }],
                "offset": 0,
                "limit": 10,
                "total_hits": 1
            }),
        )
    });

    mock.on_get("/v2/project/sodium", move |_| {
        MockResponse::json(200, &proj)
    });

    let sha1 = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    mock.on_get_prefix(format!("/v2/version_file/{sha1}"), {
        let v = ver.clone();
        move |req| {
            assert!(req.path.contains("algorithm=sha1"));
            if req.path.contains("multiple=true") {
                MockResponse::json(200, &json!([v]))
            } else {
                MockResponse::json(200, &v)
            }
        }
    });

    mock.on_post("/v2/version_files/update", {
        let v = ver.clone();
        move |req| {
            let body: serde_json::Value = req.json_body().unwrap();
            assert_eq!(body["algorithm"], "sha1");
            assert_eq!(body["hashes"], json!([sha1]));
            MockResponse::json(200, &json!({ sha1: v }))
        }
    });

    mock.on_get("/v2/tag/loader", |_| {
        MockResponse::json(
            200,
            &json!([{
                "icon": "<svg/>",
                "name": "fabric",
                "supported_project_types": ["mod"]
            }]),
        )
    });

    let client = ModrinthClient::new_with_user_agent("mcapi-test/0.1")
        .unwrap()
        .with_base_url(mock.base_url());

    let search = client
        .search(
            &SearchQuery::new()
                .query("sodium")
                .facets(FacetBuilder::new().and(Facet::ProjectType(ProjectType::Mod)))
                .index(SearchIndex::Downloads)
                .limit(10),
        )
        .await
        .unwrap();
    assert_eq!(search.hits[0].slug, "sodium");

    let project = client.project("sodium").await.unwrap();
    assert_eq!(project.id, "AANobbMI");

    let updates = client
        .latest_versions_from_hashes(&LatestVersionsRequest {
            hashes: vec![sha1.to_string()],
            algorithm: HashAlgorithm::Sha1,
            loaders: vec!["fabric".to_string()],
            game_versions: vec!["1.20.1".to_string()],
        })
        .await
        .unwrap();
    assert_eq!(updates[sha1].id, "ver00001");

    let single = client
        .version_from_hash(sha1, HashAlgorithm::Sha1)
        .await
        .unwrap();
    assert_eq!(single.id, "ver00001");

    let multi = client
        .versions_from_hash(sha1, HashAlgorithm::Sha1)
        .await
        .unwrap();
    assert_eq!(multi.len(), 1);
    assert_eq!(multi[0].id, "ver00001");

    let loaders = client.loaders().await.unwrap();
    assert_eq!(loaders[0].name, "fabric");

    // Client-side validation rejects invalid SHA1 before hitting network
    let bad = client
        .version_from_hash("not-a-sha1", HashAlgorithm::Sha1)
        .await
        .unwrap_err();
    assert!(matches!(bad, Error::InvalidInput(ref msg) if msg.contains("hash")));

    let bad_multi = client
        .versions_from_hash("not-a-sha1", HashAlgorithm::Sha1)
        .await
        .unwrap_err();
    assert!(matches!(bad_multi, Error::InvalidInput(ref msg) if msg.contains("hash")));
}

#[cfg(feature = "modrinth-write")]
#[tokio::test]
async fn modrinth_authed_creator_multipart_and_mime_validation() {
    let mock = MockServer::start().await;
    let proj = sample_project_json("NEWPROJ1", "my-mod");
    let ver = sample_version_json("NEWVER01", "NEWPROJ1");

    mock.on_post("/v2/project", move |req| {
        assert_eq!(req.header("authorization"), Some("mrp_secret_token"));
        let body = req.body_text();
        assert!(body.contains("my-mod"));
        assert!(body.contains("name=\"icon\""));
        MockResponse::json(200, &proj)
    });

    mock.on_post("/v2/version", move |req| {
        assert_eq!(req.header("authorization"), Some("mrp_secret_token"));
        let body = req.body_text();
        assert!(body.contains("file0"));
        MockResponse::json(200, &ver)
    });

    let client =
        ModrinthClient::from_http(HttpClient::new().unwrap()).with_base_url(mock.base_url());
    let authed = client.authed("mrp_secret_token");

    let created = authed
        .create_project(
            &CreateProjectRequest {
                slug: "my-mod".to_string(),
                title: "My Mod".to_string(),
                description: "Desc".to_string(),
                categories: vec!["utility".to_string()],
                client_side: SideSupport::Required,
                server_side: SideSupport::Optional,
                body: "Body".to_string(),
                project_type: ProjectType::Mod,
                license_id: "MIT".to_string(),
                license_url: None,
                issues_url: None,
                source_url: None,
                wiki_url: None,
                discord_url: None,
                is_draft: false,
                initial_versions: None,
            },
            Some(UploadFile::new("icon.png", "image/png", vec![1, 2, 3, 4])),
        )
        .await
        .unwrap();
    assert_eq!(created.id, "NEWPROJ1");

    let created_ver = authed
        .create_version(
            &CreateVersionRequest {
                name: "1.0.0".to_string(),
                version_number: "1.0.0".to_string(),
                changelog: None,
                dependencies: Vec::new(),
                game_versions: vec!["1.20.1".to_string()],
                version_type: VersionType::Release,
                loaders: vec!["fabric".to_string()],
                featured: true,
                status: None,
                requested_status: None,
                project_id: "NEWPROJ1".to_string(),
                file_parts: vec!["file0".to_string()],
                primary_file: Some("file0".to_string()),
            },
            vec![(
                "file0".to_string(),
                UploadFile::new(
                    "mod.jar",
                    "application/java-archive",
                    vec![0x50, 0x4b, 3, 4],
                ),
            )],
        )
        .await
        .unwrap();
    assert_eq!(created_ver.id, "NEWVER01");

    // Invalid mime type must fail explicitly instead of uploading 0 bytes
    let mime_err = authed
        .create_version(
            &CreateVersionRequest {
                name: "1.0.0".to_string(),
                version_number: "1.0.0".to_string(),
                changelog: None,
                dependencies: Vec::new(),
                game_versions: vec!["1.20.1".to_string()],
                version_type: VersionType::Release,
                loaders: vec!["fabric".to_string()],
                featured: true,
                status: None,
                requested_status: None,
                project_id: "NEWPROJ1".to_string(),
                file_parts: vec!["file0".to_string()],
                primary_file: Some("file0".to_string()),
            },
            vec![(
                "file0".to_string(),
                UploadFile::new("mod.jar", "not a valid\nmime", vec![1, 2, 3]),
            )],
        )
        .await
        .unwrap_err();
    assert!(matches!(mime_err, Error::Http(_)));
}

#[tokio::test]
async fn modrinth_authed_bypasses_mirror_rate_limit_and_encodes_version_number() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;
    let ver = sample_version_json("ver00001", "sodium");

    official_srv.on_route(
        Some("GET".into()),
        "/v2/project/sodium/version/1.0.0%2Bfabric",
        move |_| MockResponse::json(200, &ver),
    );
    official_srv.on_get("/v2/user", |req| {
        assert_eq!(req.header("authorization"), Some("mrp_secret"));
        MockResponse::json(
            200,
            &json!({
                "id": "user0001",
                "username": "jellysquid3",
                "created": "2020-07-01T00:00:00Z",
                "role": "developer"
            }),
        )
    });

    let http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .build()
        .unwrap();
    let client = ModrinthClient::from_http(http).with_base_url(official_srv.base_url());

    // Authenticated read bypasses mirror
    let user = client.authed("mrp_secret").current_user().await.unwrap();
    assert_eq!(user.id, "user0001");
    assert!(mirror_srv.recorded_requests().is_empty());
    assert_eq!(official_srv.recorded_requests().len(), 1);

    #[cfg(feature = "modrinth-write")]
    {
        official_srv.on_post("/v2/project/sodium/follow", |req| {
            assert_eq!(req.header("authorization"), Some("mrp_secret"));
            MockResponse::empty(204)
        });
        client
            .authed("mrp_secret")
            .follow_project("sodium")
            .await
            .unwrap();
        assert!(mirror_srv.recorded_requests().is_empty());
    }

    let direct_client = ModrinthClient::from_http(HttpClient::new().unwrap())
        .with_base_url(official_srv.base_url());
    let v = direct_client
        .project_version("sodium", "1.0.0+fabric")
        .await
        .unwrap();
    assert_eq!(v.id, "ver00001");

    // Rate-limit header parsing on authenticated read
    let rate_srv = MockServer::start().await;
    rate_srv.on_get("/v2/user", |req| {
        assert_eq!(req.header("authorization"), Some("mrp_secret_token"));
        MockResponse::text(429, "rate limited").with_header("X-Ratelimit-Reset", "12")
    });
    let rate_client =
        ModrinthClient::from_http(HttpClient::new().unwrap()).with_base_url(rate_srv.base_url());
    let rate_err = rate_client
        .authed("mrp_secret_token")
        .current_user()
        .await
        .unwrap_err();
    assert!(matches!(
        rate_err,
        Error::RateLimitExceeded {
            retry_after_secs: Some(12),
            ..
        }
    ));
}

#[test]
fn forward_compatible_unknown_string_enums_deserialize() {
    let pt: ProjectType = serde_json::from_value(json!("future_kind")).unwrap();
    assert_eq!(pt, ProjectType::Unknown);
    let ss: SideSupport = serde_json::from_value(json!("client_only_new")).unwrap();
    assert_eq!(ss, SideSupport::Unknown);
    let vt: VersionType = serde_json::from_value(json!("nightly")).unwrap();
    assert_eq!(vt, VersionType::Unknown);
}

#[tokio::test]
async fn batch_project_lookup() {
    let mock = MockServer::start().await;
    mock.on_get_prefix("/v2/projects", |_| {
        MockResponse::json(
            200,
            &json!([
                sample_project_json("AANobbMI", "sodium"),
                sample_project_json("P7dR8mSH", "fabric-api")
            ]),
        )
    });
    let client =
        ModrinthClient::from_http(HttpClient::new().unwrap()).with_base_url(mock.base_url());
    let projects = client.projects(&["AANobbMI", "P7dR8mSH"]).await.unwrap();
    assert_eq!(projects.len(), 2);
}

#[tokio::test]
async fn batch_hash_lookup_and_version_primary_file() {
    let mock = MockServer::start().await;
    let h1 = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let h2 = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    mock.on_post("/v2/version_files", |_| {
        MockResponse::json(
            200,
            &json!({
                h1: sample_version_json("ver00001", "AANobbMI"),
                h2: sample_version_json("ver00002", "P7dR8mSH")
            }),
        )
    });

    let client =
        ModrinthClient::from_http(HttpClient::new().unwrap()).with_base_url(mock.base_url());

    // Invalid hash rejected before hitting network
    assert!(matches!(
        client
            .versions_from_hashes(&["not-a-hash"], HashAlgorithm::Sha1)
            .await
            .unwrap_err(),
        Error::InvalidInput(ref msg) if msg.contains("hash")
    ));
    assert!(mock.recorded_requests().is_empty());

    let map = client
        .versions_from_hashes(&[h1, h2], HashAlgorithm::Sha1)
        .await
        .unwrap();
    assert_eq!(mock.recorded_requests().len(), 1);
    assert_eq!(map[h1].id, "ver00001");
    assert_eq!(map[h2].id, "ver00002");

    // Version::primary_file picks primary, falls back to first, or None if empty
    let mut v = map[h1].clone();
    assert_eq!(
        v.primary_file().unwrap().filename,
        "sodium-fabric-mc1.20.1-0.5.3.jar"
    );
    let mut secondary = v.files[0].clone();
    secondary.primary = false;
    secondary.filename = "sources.jar".to_string();
    v.files.insert(0, secondary);
    assert_eq!(
        v.primary_file().unwrap().filename,
        "sodium-fabric-mc1.20.1-0.5.3.jar"
    );
    v.files[1].primary = false;
    assert_eq!(v.primary_file().unwrap().filename, "sources.jar");
    v.files.clear();
    assert!(v.primary_file().is_none());
}

#[tokio::test]
async fn modrinth_typed_moderator_message_payouts_and_non_idempotent_withdraw() {
    let mut proj_json = sample_project_json("MODMSG01", "mod-msg");
    proj_json["moderator_message"] = json!({
        "message": "Approved after review",
        "body": "Everything looks good"
    });
    let proj: Project = serde_json::from_value(proj_json).unwrap();
    assert_eq!(
        proj.moderator_message,
        Some(ModeratorMessage {
            message: "Approved after review".to_string(),
            body: Some("Everything looks good".to_string()),
        })
    );

    let mock = MockServer::start().await;
    mock.on_get("/v2/user/user0001/payouts", |req| {
        assert_eq!(req.header("authorization"), Some("mrp_secret"));
        MockResponse::json(
            200,
            &json!({
                "all_time": "42.50",
                "last_month": "10.00",
                "payouts": [{
                    "created": "2026-01-01T00:00:00Z",
                    "amount": 10.0,
                    "status": "success"
                }]
            }),
        )
    });

    let http = HttpClient::builder()
        .resilience(ResiliencePolicy::new().retry_5xx(true).max_retries(2))
        .build()
        .unwrap();
    let client = ModrinthClient::from_http(http).with_base_url(mock.base_url());
    let authed = client.authed("mrp_secret");

    let history = authed.user_payouts("user0001").await.unwrap();
    assert_eq!(history.all_time, "42.50");
    assert_eq!(history.payouts.len(), 1);
    assert_eq!(history.payouts[0].amount, 10.0);
    assert_eq!(history.payouts[0].status, "success");

    let v_query = VersionsQuery::new()
        .loaders(["fabric"])
        .game_versions(["1.20.1"])
        .featured(true);
    let q_val = serde_json::to_value(&v_query).unwrap();
    assert_eq!(q_val["loaders"], "[\"fabric\"]");
    assert_eq!(q_val["game_versions"], "[\"1.20.1\"]");
    assert_eq!(q_val["featured"], true);

    #[cfg(feature = "modrinth-write")]
    {
        mock.enqueue(MockResponse::text(502, "bad gateway"));
        let err = authed.withdraw_payout("user0001", 10.0).await.unwrap_err();
        assert!(matches!(err, Error::ApiStatus { status: 502, .. }));
        // 1 GET (/payouts) + 1 POST (/payouts) — must NOT replay withdraw_payout on 502
        assert_eq!(mock.recorded_requests().len(), 2);

        let add_req = AddGalleryImageRequest::new("png", true)
            .title("Screenshot")
            .ordering(1);
        let add_val = serde_json::to_value(&add_req).unwrap();
        assert_eq!(add_val["ext"], "png");
        assert_eq!(add_val["featured"], true);
        assert_eq!(add_val["title"], "Screenshot");
        assert_eq!(add_val["ordering"], 1);
        assert!(add_val.get("description").is_none());

        let mod_req = ModifyGalleryImageRequest::new(
            reqwest::Url::parse("https://cdn.modrinth.com/data/AANobbMI/images/1.png").unwrap(),
        )
        .featured(false)
        .description("Updated");
        let mod_val = serde_json::to_value(&mod_req).unwrap();
        assert_eq!(mod_val["featured"], false);
        assert_eq!(mod_val["description"], "Updated");
        assert!(mod_val.get("title").is_none());
    }
}
