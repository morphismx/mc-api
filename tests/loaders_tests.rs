mod common;

use common::{MockResponse, MockServer};
use mcapi::loaders::models::{
    ForgeArtifactVersion, ForgePromotions, LoaderMainClass, NeoForgeVersion,
    build_maven_artifact_url,
};
use mcapi::loaders::{
    LoadersClient, fabric_server_jar_url, forge_installer_url, forge_installer_url_with_branch,
    neoforge_installer_url,
};
use mcapi::{Error, HttpCore, Mirror, ResiliencePolicy, RewriteRule};
use serde_json::json;

#[test]
fn neoforge_mc_version_matching_handles_1_21_legacy_and_26_1() {
    assert!(NeoForgeVersion::new("21.0.143").matches_mc_version("1.21"));
    assert!(!NeoForgeVersion::new("21.1.72").matches_mc_version("1.21"));
    assert!(NeoForgeVersion::new("21.1.72").matches_mc_version("1.21.1"));
    assert!(NeoForgeVersion::new("20.4.237").matches_mc_version("1.20.4"));
    assert!(!NeoForgeVersion::new("20.4.237").matches_mc_version("1.20.4.99"));
    assert!(NeoForgeVersion::new("47.1.106").matches_mc_version("1.20.1"));
    assert!(NeoForgeVersion::new("1.20.1-47.1.84").matches_mc_version("1.20.1"));
    assert!(NeoForgeVersion::new("26.1.0.5").matches_mc_version("26.1"));
    assert!(NeoForgeVersion::new("26.1.2.1").matches_mc_version("26.1.2"));
    assert!(!NeoForgeVersion::new("26.1.2.1").matches_mc_version("26.1"));
}

#[tokio::test]
async fn loaders_fabric_quilt_forge_neoforge_and_liteloader_endpoints() {
    let mock = MockServer::start().await;

    mock.on_route(
        Some("GET".into()),
        "/v2/versions/loader/1.20.1/0.15.11/profile/json",
        |_| {
            MockResponse::json(
                200,
                &json!({
                    "id": "fabric-loader-0.15.11-1.20.1",
                    "inheritsFrom": "1.20.1",
                    "releaseTime": "2024-04-01T00:00:00Z",
                    "time": "2024-04-01T00:00:00Z",
                    "type": "release",
                    "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
                    "libraries": [{
                        "name": "net.fabricmc:fabric-loader:0.15.11",
                        "url": "https://maven.fabricmc.net/"
                    }]
                }),
            )
        },
    );

    mock.on_get("/v3/versions/loader/1.20.1", |_| {
        MockResponse::json(
            200,
            &json!([{
                "loader": {
                    "separator": "+",
                    "build": 1,
                    "maven": "org.quiltmc:quilt-loader:0.26.0",
                    "version": "0.26.0"
                },
                "hashed": {
                    "maven": "org.quiltmc:hashed:1.20.1",
                    "version": "1.20.1"
                }
            }]),
        )
    });

    mock.on_route(
        Some("GET".into()),
        "/net/minecraftforge/forge/maven-metadata.xml",
        |_| {
            MockResponse::text(
                200,
                r#"<?xml version="1.0" encoding="UTF-8"?>
<metadata>
  <groupId>net.minecraftforge</groupId>
  <artifactId>forge</artifactId>
  <versioning>
    <latest>1.20.4-49.0.50</latest>
    <release>1.20.1-47.3.0</release>
    <versions>
      <version>1.20.1-47.2.0</version>
      <version>1.20.1-47.3.0</version>
      <version>1.20.4-49.0.50</version>
    </versions>
  </versioning>
</metadata>"#,
            )
        },
    );

    mock.on_route(
        Some("GET".into()),
        "/net/minecraftforge/forge/promotions_slim.json",
        |_| {
            MockResponse::json(
                200,
                &json!({
                    "homepage": "https://files.minecraftforge.net/net/minecraftforge/forge/",
                    "promos": {
                        "1.20.1-recommended": "47.3.0",
                        "1.20.1-latest": "47.3.7"
                    }
                }),
            )
        },
    );

    mock.on_route(
        Some("GET".into()),
        "/net/neoforged/neoforge/maven-metadata.xml",
        |_| {
            MockResponse::text(
                200,
                r#"<metadata>
  <groupId>net.neoforged</groupId>
  <artifactId>neoforge</artifactId>
  <versioning>
    <versions>
      <version>21.0.143</version>
      <version>21.1.72</version>
      <version>21.1.77</version>
    </versions>
  </versioning>
</metadata>"#,
            )
        },
    );

    mock.on_route(
        Some("GET".into()),
        "/v2/versions/loader/1.14.2%20Pre-Release%204",
        |_| MockResponse::json(200, &json!([])),
    );

    mock.on_get("/versions/versions.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "meta": { "description": "LiteLoader" },
                "versions": {
                    "1.12.2": {
                        "artefacts": {
                            "com.mumfrey:liteloader": {
                                "latest": {
                                    "file": "liteloader-1.12.2-SNAPSHOT.jar",
                                    "version": "1.12.2",
                                    "md5": "abc",
                                    "timestamp": "1520000000"
                                }
                            }
                        }
                    }
                }
            }),
        )
    });

    let client = LoadersClient::new().unwrap().with_base_url(mock.base_url());

    let fabric_prof = client
        .fabric_client_profile("1.20.1", "0.15.11")
        .await
        .unwrap();
    assert_eq!(
        fabric_prof.main_class,
        Some(LoaderMainClass::Single(
            "net.fabricmc.loader.impl.launch.knot.KnotClient".to_string()
        ))
    );

    let quilt_loaders = client.quilt_loaders_for_mc("1.20.1").await.unwrap();
    assert_eq!(quilt_loaders[0].loader.version, "0.26.0");

    let forge_1_20_1 = client.forge_versions_for_mc("1.20.1").await.unwrap();
    assert_eq!(forge_1_20_1.len(), 2);
    assert_eq!(forge_1_20_1[1].forge_version, "47.3.0");

    let promos = client.forge_promotions().await.unwrap();
    assert_eq!(promos.recommended_for("1.20.1"), Some("47.3.0"));

    let nf_1_21 = client.neoforge_versions_for_mc("1.21").await.unwrap();
    assert_eq!(nf_1_21.len(), 1);
    assert_eq!(nf_1_21[0].raw, "21.0.143");

    let nf_1_21_1 = client.neoforge_versions_for_mc("1.21.1").await.unwrap();
    assert_eq!(nf_1_21_1.len(), 2);

    let pre = client
        .fabric_loaders_for_mc("1.14.2 Pre-Release 4")
        .await
        .unwrap();
    assert!(pre.is_empty());

    let ll = client.liteloader_manifest().await.unwrap();
    assert!(ll.versions.contains_key("1.12.2"));

    // Pure canonical URL builders + explicit Mirror::rewrite_url composition
    let forge_url = forge_installer_url("1.20.1", "47.3.0").unwrap();
    assert_eq!(
        forge_url.as_str(),
        "https://maven.minecraftforge.net/net/minecraftforge/forge/1.20.1-47.3.0/forge-1.20.1-47.3.0-installer.jar"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(forge_url.as_str()),
        "https://bmclapi2.bangbang93.com/maven/net/minecraftforge/forge/1.20.1-47.3.0/forge-1.20.1-47.3.0-installer.jar"
    );

    let legacy_forge = ForgeArtifactVersion::parse("1.7.10-10.13.4.1614-1.7.10").unwrap();
    let legacy_url = legacy_forge.installer_url().unwrap();
    assert_eq!(
        legacy_url.as_str(),
        "https://maven.minecraftforge.net/net/minecraftforge/forge/1.7.10-10.13.4.1614-1.7.10/forge-1.7.10-10.13.4.1614-1.7.10-installer.jar"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(legacy_url.as_str()),
        "https://bmclapi2.bangbang93.com/maven/net/minecraftforge/forge/1.7.10-10.13.4.1614-1.7.10/forge-1.7.10-10.13.4.1614-1.7.10-installer.jar"
    );

    let nf_url = NeoForgeVersion::new("21.1.72").installer_url().unwrap();
    assert_eq!(
        nf_url.as_str(),
        "https://maven.neoforged.net/releases/net/neoforged/neoforge/21.1.72/neoforge-21.1.72-installer.jar"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(nf_url.as_str()),
        "https://bmclapi2.bangbang93.com/maven/net/neoforged/neoforge/21.1.72/neoforge-21.1.72-installer.jar"
    );
    assert_eq!(
        neoforge_installer_url("47.1.106").unwrap().as_str(),
        "https://maven.neoforged.net/releases/net/neoforged/forge/47.1.106/forge-47.1.106-installer.jar"
    );
    assert_eq!(
        neoforge_installer_url("1.20.1-47.1.84").unwrap().as_str(),
        "https://maven.neoforged.net/releases/net/neoforged/forge/1.20.1-47.1.84/forge-1.20.1-47.1.84-installer.jar"
    );

    let fabric_srv = fabric_server_jar_url("1.21.1", "0.16.5", "1.0.1").unwrap();
    assert_eq!(
        fabric_srv.as_str(),
        "https://meta.fabricmc.net/v2/versions/loader/1.21.1/0.16.5/1.0.1/server/jar"
    );
    assert_eq!(
        Mirror::Bmclapi.rewrite_url(fabric_srv.as_str()),
        "https://bmclapi2.bangbang93.com/fabric-meta/v2/versions/loader/1.21.1/0.16.5/1.0.1/server/jar"
    );
}

#[test]
fn forge_promotions_and_neoforge_stability_helpers() {
    let promos: ForgePromotions = serde_json::from_value(json!({
        "promos": {
            "1.20.1-recommended": "47.3.0",
            "1.20.1-latest": "47.3.7",
            "1.21.1-latest": "52.0.10"
        }
    }))
    .unwrap();
    assert_eq!(promos.recommended_or_latest("1.20.1"), Some("47.3.0"));
    assert_eq!(promos.recommended_or_latest("1.21.1"), Some("52.0.10"));
    assert_eq!(promos.recommended_or_latest("1.99.0"), None);

    assert!(NeoForgeVersion::new("21.1.0-beta").is_beta());
    assert!(!NeoForgeVersion::new("21.1.0-beta").is_stable());
    assert!(NeoForgeVersion::new("26.1.0.0-beta.1").is_beta());
    assert!(!NeoForgeVersion::new("26.1.0.0-alpha.1").is_beta());
    assert!(!NeoForgeVersion::new("26.1.0.0-alpha.1").is_stable());
    assert!(NeoForgeVersion::new("21.1.72").is_stable());
    assert!(NeoForgeVersion::new("1.20.1-47.1.84").is_stable());
    assert!(!NeoForgeVersion::new("1.20.1-47.1.84").is_beta());

    let mixed = vec![
        NeoForgeVersion::new("21.1.0-beta"),
        NeoForgeVersion::new("21.1.72"),
        NeoForgeVersion::new("21.1.77-beta"),
    ];
    assert_eq!(
        NeoForgeVersion::latest_stable(&mixed).map(|v| v.raw.as_str()),
        Some("21.1.72")
    );
    assert_eq!(
        NeoForgeVersion::latest_or_prerelease(&mixed).map(|v| v.raw.as_str()),
        Some("21.1.72")
    );

    let only_beta = vec![
        NeoForgeVersion::new("21.5.0-beta"),
        NeoForgeVersion::new("21.5.1-beta"),
    ];
    assert_eq!(NeoForgeVersion::latest_stable(&only_beta), None);
    assert_eq!(
        NeoForgeVersion::latest_or_prerelease(&only_beta).map(|v| v.raw.as_str()),
        Some("21.5.1-beta")
    );
}

#[tokio::test]
async fn loaders_xml_parse_failure_on_mirror_falls_back_to_official() {
    let mirror_srv = MockServer::start().await;
    let official_srv = MockServer::start().await;

    mirror_srv.on_get("/net/minecraftforge/forge/maven-metadata.xml", |_| {
        MockResponse::text(200, "<html>502 mirror proxy page</html>")
    });
    official_srv.on_get("/net/minecraftforge/forge/maven-metadata.xml", |_| {
        MockResponse::text(
            200,
            r#"<metadata><versioning><versions><version>1.20.1-47.3.0</version></versions></versioning></metadata>"#,
        )
    });

    let http = HttpCore::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            official_srv.base_url(),
            mirror_srv.base_url(),
        )]))
        .resilience(ResiliencePolicy::new().fallback_to_official(true))
        .build()
        .unwrap();
    let client = LoadersClient::from_http(http).with_base_url(official_srv.base_url());
    let versions = client.forge_versions_for_mc("1.20.1").await.unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].forge_version, "47.3.0");
}

#[test]
fn forge_and_maven_url_builders_encode_once_and_validate_inputs() {
    let url =
        forge_installer_url_with_branch("1.14.2 Pre-Release 4", "26.0.1", Some("pre+1")).unwrap();
    let raw = url.as_str();
    assert!(raw.contains("1.14.2%20Pre-Release%204-26.0.1-pre%2B1"));
    assert!(!raw.contains("%2520"));
    assert!(!raw.contains("%252B"));

    assert!(matches!(
        forge_installer_url("", "47.3.0"),
        Err(Error::InvalidInput(_))
    ));
    assert!(matches!(
        forge_installer_url("1.20.1", ""),
        Err(Error::InvalidInput(_))
    ));

    for bad_group in [
        "",
        "net..forge",
        ".net.forge",
        "net.forge.",
        "net/forge",
        "net\\forge",
        "..",
    ] {
        assert!(
            matches!(
                build_maven_artifact_url(
                    "https://maven.example.com",
                    bad_group,
                    "mod",
                    "1.0.0",
                    None,
                    "jar"
                ),
                Err(Error::InvalidInput(_))
            ),
            "expected InvalidInput for group_id={bad_group:?}"
        );
    }
}
