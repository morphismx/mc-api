#[test]
fn unified_mc_api_and_feature_modules() {
    let uuid = mc_api::McUuid::offline_player("Steve");
    assert_eq!(uuid.to_undashed().len(), 32);

    #[cfg(feature = "http")]
    {
        let api = mc_api::McApi::builder()
            .user_agent("mc-api-facade-test/0.1")
            .mirror(mc_api::Mirror::China)
            .build()
            .unwrap();
        assert_eq!(api.http().user_agent(), "mc-api-facade-test/0.1");

        #[cfg(feature = "mojang")]
        {
            let mojang = api.mojang();
            assert_eq!(mojang.mirror(), &mc_api::Mirror::China);
            let authed = mojang.authed("super-secret-token");
            let dbg = format!("{authed:?}");
            assert!(!dbg.contains("super-secret-token"));
            assert!(dbg.contains("[REDACTED]"));
        }

        #[cfg(feature = "modrinth")]
        {
            let _ = api.modrinth();
            let _ = mc_api::modrinth::models::ProjectType::Mod.as_str();
        }

        #[cfg(feature = "curseforge")]
        {
            let _ = api.curseforge_keyless();
            assert_eq!(mc_api::curseforge::models::MINECRAFT_GAME_ID, 432);
        }

        #[cfg(feature = "yggdrasil")]
        {
            let _ = api.yggdrasil("https://example.com/api/yggdrasil");
        }

        #[cfg(feature = "blessing")]
        {
            let _ = api.blessing("https://example.com");
        }

        #[cfg(feature = "loaders")]
        {
            assert_eq!(api.loaders().mirror(), &mc_api::Mirror::China);
        }

        #[cfg(feature = "java")]
        {
            assert_eq!(api.java().mirror(), &mc_api::Mirror::China);
        }
    }

    #[cfg(feature = "slp")]
    {
        let _ = mc_api::slp::SlpClient::new();
    }
}
