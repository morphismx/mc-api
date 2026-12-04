use mcapi::java::models::{
    AdoptiumAssetQuery, AdoptiumImageType, AzulPackageQuery, MojangPlatform, MojangRuntimeFile,
};
use mcapi::java::{DEFAULT_MOJANG_ALL_JSON_URL, JavaClient};
use mcapi::{HttpClient, Mirror, RewriteRule};
use serde_json::json;

use crate::common::{MockResponse, MockServer};

#[tokio::test]
async fn mojang_runtimes_manifest_and_mirror_rewrite() {
    let mock = MockServer::start().await;
    let base = mock.base_url();

    mock.on_get(
        "/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json",
        {
            let base = base.clone();
            move |_| {
                MockResponse::json(
                    200,
                    &json!({
                        "windows-x64": {
                            "java-runtime-gamma": [{
                                "availability": { "group": 1, "progress": 100 },
                                "manifest": {
                                    "sha1": "abc123",
                                    "size": 1024,
                                    "url": format!("{base}/v1/packages/gamma-manifest.json")
                                },
                                "version": { "name": "17.0.8", "released": "2023-09-01T00:00:00Z" }
                            }]
                        }
                    }),
                )
            }
        },
    );
    mock.on_get("/v1/packages/gamma-manifest.json", |_| {
        MockResponse::json(
            200,
            &json!({
                "files": {
                    "bin": { "type": "directory" },
                    "bin/java.exe": {
                        "type": "file",
                        "executable": true,
                        "downloads": {
                            "raw": {
                                "sha1": "def456",
                                "size": 50000,
                                "url": "https://piston-data.mojang.com/v1/objects/def456/java.exe"
                            }
                        }
                    },
                    "bin/alias": { "type": "link", "target": "java.exe" }
                }
            }),
        )
    });

    let client = JavaClient::new().unwrap().with_base_url(&base);

    let runtimes = client.mojang_runtimes().await.unwrap();
    let entries = runtimes
        .for_platform_and_component("windows-x64", "java-runtime-gamma")
        .unwrap();
    assert_eq!(entries[0].version.name, "17.0.8");
    assert_eq!(MojangPlatform::WindowsX64.as_str(), "windows-x64");

    let manifest = client.mojang_runtime_manifest(&entries[0]).await.unwrap();
    assert!(matches!(
        manifest.files["bin"],
        MojangRuntimeFile::Directory {}
    ));
    assert!(matches!(
        manifest.files["bin/java.exe"],
        MojangRuntimeFile::File {
            executable: true,
            ..
        }
    ));
    assert!(matches!(
        manifest.files["bin/alias"],
        MojangRuntimeFile::Link { .. }
    ));

    // Mirror rewriting verification for Mojang launchermeta all.json
    let http = HttpClient::builder()
        .mirror(Mirror::Custom(vec![RewriteRule::new(
            DEFAULT_MOJANG_ALL_JSON_URL,
            format!(
                "{base}/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json"
            ),
        )]))
        .build()
        .unwrap();
    let mirrored_client = JavaClient::from_http(http);
    let mirrored_runtimes = mirrored_client.mojang_runtimes().await.unwrap();
    assert!(mirrored_runtimes.platforms.contains_key("windows-x64"));
}

#[tokio::test]
async fn adoptium_releases_latest_assets_and_404_empty() {
    let mock = MockServer::start().await;

    mock.on_get("/v3/info/available_releases", |_| {
        MockResponse::json(
            200,
            &json!({
                "available_lts_releases": [8, 11, 17, 21],
                "available_releases": [8, 11, 17, 21, 22],
                "most_recent_feature_release": 22,
                "most_recent_feature_version": 23,
                "most_recent_lts": 21,
                "tip_version": 24
            }),
        )
    });
    mock.on_get_prefix("/v3/assets/latest/21/hotspot", |req| {
        assert!(req.path.contains("os=windows"));
        assert!(req.path.contains("image_type=jre"));
        MockResponse::json(
            200,
            &json!([{
                "binary": {
                    "architecture": "x64",
                    "os": "windows",
                    "image_type": "jre",
                    "jvm_impl": "hotspot",
                    "package": {
                        "checksum": "deadbeef",
                        "link": "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-21.0.3/OpenJDK21U-jre.zip",
                        "name": "OpenJDK21U-jre_x64_windows_hotspot_21.0.3_9.zip",
                        "size": 45000000
                    }
                },
                "release_name": "jdk-21.0.3+9",
                "version": {
                    "major": 21,
                    "minor": 0,
                    "security": 3,
                    "build": 9,
                    "semver": "21.0.3+9"
                }
            }]),
        )
    });
    mock.on_get_prefix("/v3/assets/latest/99/hotspot", |_| MockResponse::empty(404));

    let client = JavaClient::new().unwrap().with_base_url(mock.base_url());

    let releases = client.adoptium_available_releases().await.unwrap();
    assert_eq!(releases.most_recent_lts, 21);

    let assets = client
        .adoptium_latest_assets(
            21,
            Some(
                &AdoptiumAssetQuery::new()
                    .os("windows")
                    .image_type(AdoptiumImageType::Jre),
            ),
        )
        .await
        .unwrap();
    assert_eq!(assets[0].version.major, 21);

    // Adoptium 404 returns an empty vector instead of failing
    let empty_assets = client.adoptium_latest_assets(99, None).await.unwrap();
    assert!(empty_assets.is_empty());
}

#[tokio::test]
async fn azul_packages_and_detail() {
    let mock = MockServer::start().await;

    mock.on_get_prefix("/zulu/packages/", |req| {
        if req.path == "/zulu/packages/pkg-1" {
            MockResponse::json(
                200,
                &json!({
                    "package_uuid": "pkg-1",
                    "name": "zulu21.34.19-ca-jre21.0.3-win_x64.zip",
                    "java_version": [21, 0, 3],
                    "openjdk_build_number": 9,
                    "download_url": "https://cdn.azul.com/zulu/bin/zulu21.34.19-ca-jre21.0.3-win_x64.zip",
                    "sha256_hash": "cafebabe",
                    "size": 41000000,
                    "hw_bitness": 64
                }),
            )
        } else {
            assert!(req.path.contains("java_version=21"));
            MockResponse::json(
                200,
                &json!([{
                    "package_uuid": "pkg-1",
                    "name": "zulu21.34.19-ca-jre21.0.3-win_x64.zip",
                    "java_version": [21, 0, 3],
                    "download_url": "https://cdn.azul.com/zulu/bin/zulu21.34.19-ca-jre21.0.3-win_x64.zip",
                    "latest": true
                }]),
            )
        }
    });

    let client = JavaClient::new().unwrap().with_base_url(mock.base_url());

    let azul = client
        .azul_packages(
            &AzulPackageQuery::new()
                .java_version("21")
                .os("windows")
                .java_package_type("jre")
                .latest(true),
        )
        .await
        .unwrap();
    assert_eq!(azul[0].package_uuid, "pkg-1");

    let detail = client.azul_package_detail("pkg-1").await.unwrap();
    assert_eq!(detail.sha256_hash.as_deref(), Some("cafebabe"));
    assert_eq!(detail.hw_bitness, Some(64));
}
