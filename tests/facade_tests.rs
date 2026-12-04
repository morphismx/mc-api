#[test]
fn unified_mcapi_and_feature_modules() {
    let uuid = mcapi::McUuid::offline_player("Steve");
    assert_eq!(uuid.to_undashed().len(), 32);

    #[cfg(feature = "http")]
    {
        let api = mcapi::McApi::builder()
            .user_agent("mcapi-facade-test/0.1")
            .mirror(mcapi::Mirror::China)
            .build()
            .unwrap();
        assert_eq!(api.http().user_agent(), "mcapi-facade-test/0.1");

        #[cfg(feature = "mojang")]
        {
            let mojang = api.mojang();
            assert_eq!(mojang.mirror(), &mcapi::Mirror::China);
            let authed = mojang.authed("super-secret-token");
            let dbg = format!("{authed:?}");
            assert!(!dbg.contains("super-secret-token"));
            assert!(dbg.contains("[REDACTED]"));
        }

        #[cfg(feature = "modrinth")]
        {
            let _ = api.modrinth();
            let _ = mcapi::modrinth::models::ProjectType::Mod.as_str();
        }

        #[cfg(feature = "curseforge")]
        {
            assert!(api.curseforge(None).is_ok());
            assert!(api.curseforge(Some("my-cf-key")).is_ok());
            assert_eq!(mcapi::curseforge::models::MINECRAFT_GAME_ID, 432);

            let official_api = mcapi::McApi::new().unwrap();
            assert!(matches!(
                official_api.curseforge(None),
                Err(mcapi::Error::InvalidInput(_))
            ));
            assert!(matches!(
                official_api.curseforge(Some("  ")),
                Err(mcapi::Error::InvalidInput(_))
            ));
            assert!(official_api.curseforge(Some("my-cf-key")).is_ok());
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
            assert_eq!(api.loaders().mirror(), &mcapi::Mirror::China);
        }

        #[cfg(feature = "java")]
        {
            assert_eq!(api.java().mirror(), &mcapi::Mirror::China);
        }
    }

    #[cfg(feature = "slp")]
    {
        let _ = mcapi::slp::SlpClient::new();
    }
}
