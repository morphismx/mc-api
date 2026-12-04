mod common;

use common::{MockResponse, MockServer};
use mc_api::loaders::LoadersClient;
use mc_api::loaders::models::{ForgeArtifactVersion, LoaderMainClass, NeoForgeVersion};
use mc_api::{HttpCore, Mirror};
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
async fn loaders_fabric_quilt_forge_neoforge_and_optifine_endpoints() {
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

    mock.on_get("/optifine/1.20.1", |_| {
        MockResponse::json(
            200,
            &json!([{
                "mcversion": "1.20.1",
                "patch": "I6",
                "type": "HD_U",
                "filename": "OptiFine_1.20.1_HD_U_I6.jar"
            }]),
        )
    });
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
        .fabric_client_profile_json("1.20.1", "0.15.11")
        .await
        .unwrap();
    assert_eq!(
        fabric_prof.main_class,
        Some(LoaderMainClass::Single(
            "net.fabricmc.loader.impl.launch.knot.KnotClient".to_string()
        ))
    );

    let quilt_loaders = client.quilt_loaders_for_game("1.20.1").await.unwrap();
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

    let optifine = client.optifine_versions("1.20.1").await.unwrap();
    assert_eq!(
        optifine[0]
            .bmclapi_download_url("https://bmclapi2.bangbang93.com")
            .unwrap()
            .as_str(),
        "https://bmclapi2.bangbang93.com/optifine/1.20.1/HD_U/I6"
    );

    let pre = client
        .fabric_loaders_for_game("1.14.2 Pre-Release 4")
        .await
        .unwrap();
    assert!(pre.is_empty());

    let ll = client.liteloader_manifest().await.unwrap();
    assert!(ll.versions.contains_key("1.12.2"));

    // Mirror URL rewriting on installer URL builder (including 1.7.10 branch suffix)
    let bmcl_client =
        LoadersClient::from_http(HttpCore::builder().mirror(Mirror::Bmclapi).build().unwrap());
    assert_eq!(
        bmcl_client
            .forge_installer_url("1.20.1", "47.3.0")
            .unwrap()
            .as_str(),
        "https://bmclapi2.bangbang93.com/maven/net/minecraftforge/forge/1.20.1-47.3.0/forge-1.20.1-47.3.0-installer.jar"
    );
    let legacy_forge = ForgeArtifactVersion::parse("1.7.10-10.13.4.1614-1.7.10").unwrap();
    assert_eq!(
        bmcl_client
            .forge_artifact_installer_url(&legacy_forge)
            .unwrap()
            .as_str(),
        "https://bmclapi2.bangbang93.com/maven/net/minecraftforge/forge/1.7.10-10.13.4.1614-1.7.10/forge-1.7.10-10.13.4.1614-1.7.10-installer.jar"
    );
    assert_eq!(
        bmcl_client
            .neoforge_installer_url("21.1.72")
            .unwrap()
            .as_str(),
        "https://bmclapi2.bangbang93.com/maven/net/neoforged/neoforge/21.1.72/neoforge-21.1.72-installer.jar"
    );
}
