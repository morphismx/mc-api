#[test]
fn unified_mcapi_and_feature_modules() {
    let uuid = mcapi::McUuid::offline_player("Steve");
    assert_eq!(uuid.to_undashed().len(), 32);

    #[cfg(feature = "http")]
    {
        let api = mcapi::HttpCore::builder()
            .user_agent("mcapi-facade-test/0.1")
            .mirror(mcapi::Mirror::China)
            .build_api()
            .unwrap();
        assert_eq!(api.http().user_agent(), "mcapi-facade-test/0.1");
        let _from_http = mcapi::McApi::from(mcapi::HttpCore::new().unwrap());

        #[cfg(feature = "mojang")]
        {
            let mojang = api.mojang();
            assert_eq!(mojang.http().mirror(), &mcapi::Mirror::China);
            let authed = mojang.authed("super-secret-token");
            let dbg = format!("{authed:?}");
            assert!(!dbg.contains("super-secret-token"));
            assert!(dbg.contains("[REDACTED]"));
            let _pk_ty: Option<(
                mcapi::mojang::models::PublicKeysResponse,
                mcapi::mojang::models::PublicKeyItem,
            )> = None;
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
            let _idx_ty: Option<mcapi::curseforge::models::FileIndex> = None;
            assert_eq!(
                mcapi::curseforge::murmur2::cf_fingerprint(b""),
                mcapi::curseforge::cf_fingerprint(b"")
            );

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
            assert!(api.yggdrasil("https://example.com/api/yggdrasil").is_ok());
            assert!(api.yggdrasil("example.com/api/yggdrasil").is_err());
            assert!(api.yggdrasil("ftp://example.com/api/yggdrasil").is_err());
        }

        #[cfg(feature = "yggdrasil-authlib")]
        {
            assert_eq!(
                api.authlib_injector().http().mirror(),
                &mcapi::Mirror::China
            );
            assert!(mcapi::yggdrasil::authlib_injector::DEFAULT_BASE_URL.starts_with("https://"));
        }

        #[cfg(feature = "blessing")]
        {
            assert!(api.blessing("https://example.com").is_ok());
            assert!(api.blessing("example.com").is_err());
            assert!(api.blessing("ftp://example.com").is_err());
        }

        #[cfg(feature = "loaders")]
        {
            assert_eq!(api.loaders().http().mirror(), &mcapi::Mirror::China);
        }

        #[cfg(feature = "bmclapi")]
        {
            let _ = api.bmclapi();
        }

        #[cfg(feature = "java")]
        {
            assert_eq!(api.java().http().mirror(), &mcapi::Mirror::China);
        }
    }
}
