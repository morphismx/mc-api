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
        let _from_http = mcapi::McApi::from(mcapi::HttpClient::new().unwrap());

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
                mcapi::curseforge::murmur2::fingerprint(b""),
                mcapi::curseforge::fingerprint(b"")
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

#[test]
fn public_types_are_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}

    assert_send_sync::<mcapi::Error>();
    assert_send_sync::<mcapi::McUuid>();

    #[cfg(feature = "http")]
    {
        assert_send_sync::<mcapi::HttpClient>();
        assert_send_sync::<mcapi::HttpClientBuilder>();
        assert_send_sync::<mcapi::McApi>();
        assert_send_sync::<mcapi::McApiBuilder>();
        assert_send_sync::<mcapi::Mirror>();
        assert_send_sync::<mcapi::RewriteRule>();
        assert_send_sync::<mcapi::ResiliencePolicy>();
        assert_send_sync::<mcapi::ApiStatusError>();
    }
    #[cfg(feature = "mojang")]
    {
        assert_send_sync::<mcapi::mojang::MojangClient>();
        assert_send_sync::<mcapi::mojang::Authed<'_>>();
        assert_send_sync::<mcapi::mojang::XstsError>();
        assert_send_sync::<mcapi::mojang::XstsErrorKind>();
    }
    #[cfg(feature = "modrinth")]
    {
        assert_send_sync::<mcapi::modrinth::ModrinthClient>();
        assert_send_sync::<mcapi::modrinth::Authed<'_>>();
    }
    #[cfg(feature = "curseforge")]
    {
        assert_send_sync::<mcapi::curseforge::CurseForgeClient>();
        assert_send_sync::<mcapi::curseforge::murmur2::Murmur2Hasher>();
    }
    #[cfg(feature = "yggdrasil")]
    {
        assert_send_sync::<mcapi::yggdrasil::YggdrasilClient>();
        assert_send_sync::<mcapi::yggdrasil::Authed<'_>>();
        assert_send_sync::<mcapi::YggdrasilError>();
    }
    #[cfg(feature = "yggdrasil-authlib")]
    {
        assert_send_sync::<mcapi::yggdrasil::authlib_injector::AuthlibInjectorClient>();
    }
    #[cfg(feature = "blessing")]
    {
        assert_send_sync::<mcapi::blessing::BlessingClient>();
        assert_send_sync::<mcapi::blessing::Authed<'_>>();
    }
    #[cfg(feature = "loaders")]
    {
        assert_send_sync::<mcapi::loaders::LoadersClient>();
    }
    #[cfg(feature = "bmclapi")]
    {
        assert_send_sync::<mcapi::bmclapi::BmclapiClient>();
    }
    #[cfg(feature = "java")]
    {
        assert_send_sync::<mcapi::java::JavaClient>();
    }
    #[cfg(any(
        feature = "curseforge",
        feature = "modrinth",
        feature = "mojang",
        feature = "java"
    ))]
    {
        assert_send_sync::<mcapi::reexports::jiff::Timestamp>();
    }
}

#[cfg(any(
    feature = "curseforge",
    feature = "modrinth",
    feature = "mojang",
    feature = "java"
))]
#[test]
fn jiff_timestamp_reexport_parses_rfc3339_variants() {
    use mcapi::reexports::jiff::Timestamp;

    let z: Timestamp = serde_json::from_str(r#""2026-01-01T12:00:00Z""#).unwrap();
    let plus_zero: Timestamp = serde_json::from_str(r#""2026-01-01T12:00:00+00:00""#).unwrap();
    let offset: Timestamp = serde_json::from_str(r#""2026-01-01T07:00:00-05:00""#).unwrap();
    let frac: Timestamp = serde_json::from_str(r#""2026-01-01T12:00:00.123456Z""#).unwrap();

    assert_eq!(z, plus_zero);
    assert_eq!(z, offset);
    assert_eq!(frac.subsec_nanosecond(), 123_456_000);
}
