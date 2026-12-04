use mcapi::bmclapi::BmclapiClient;
use serde_json::json;

use crate::common::{MockResponse, MockServer};

#[tokio::test]
async fn loader_version_endpoints() {
    let mock = MockServer::start().await;
    mock.on_get("/forge/minecraft/1.20.1", |_| {
        MockResponse::json(
            200,
            &json!([{
                "_id": "f1",
                "build": 250,
                "mcversion": "1.20.1",
                "version": "47.3.0",
                "files": [{ "format": "jar", "category": "installer", "hash": "abc" }]
            }]),
        )
    });
    mock.on_get("/forge/minecraft", |_| {
        MockResponse::json(200, &json!(["1.20.1", "1.21.1"]))
    });
    mock.on_get("/neoforge/list/1.21.1", |_| {
        MockResponse::json(
            200,
            &json!([{
                "rawVersion": "21.1.72",
                "version": "21.1.72",
                "mcversion": "1.21.1"
            }]),
        )
    });
    mock.on_get("/liteloader/list?mcversion=1.12.2", |_| {
        MockResponse::json(
            200,
            &json!([{
                "version": "1.12.2-SNAPSHOT",
                "mcversion": "1.12.2"
            }]),
        )
    });

    let client = BmclapiClient::new().unwrap().with_base_url(mock.base_url());

    let forge = client.forge_versions("1.20.1").await.unwrap();
    assert_eq!(forge.len(), 1);
    assert_eq!(forge[0].mc_version, "1.20.1");
    assert_eq!(forge[0].version, "47.3.0");

    let supported = client.forge_supported_mc_versions().await.unwrap();
    assert_eq!(supported, vec!["1.20.1", "1.21.1"]);

    let neoforge = client.neoforge_versions("1.21.1").await.unwrap();
    assert_eq!(neoforge[0].raw_version, "21.1.72");
    assert_eq!(neoforge[0].mc_version, "1.21.1");

    let liteloader = client.liteloader_versions("1.12.2").await.unwrap();
    assert_eq!(liteloader[0].version, "1.12.2-SNAPSHOT");
    assert_eq!(liteloader[0].mc_version, "1.12.2");
}

#[tokio::test]
async fn optifine_versions_and_download_urls() {
    let mock = MockServer::start().await;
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
    mock.on_get("/optifine/versionlist", |_| {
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

    let client = BmclapiClient::new().unwrap().with_base_url(mock.base_url());

    let optifine = client.optifine_versions("1.20.1").await.unwrap();
    assert_eq!(optifine[0].mc_version, "1.20.1");
    assert_eq!(
        client.optifine_download_url(&optifine[0]).unwrap().as_str(),
        format!("{}/optifine/1.20.1/HD_U/I6", mock.base_url())
    );
    assert_eq!(
        optifine[0]
            .download_url("https://bmclapi2.bangbang93.com")
            .unwrap()
            .as_str(),
        "https://bmclapi2.bangbang93.com/optifine/1.20.1/HD_U/I6"
    );

    let all_optifine = client.optifine_all_versions().await.unwrap();
    assert_eq!(all_optifine.len(), 1);
}
