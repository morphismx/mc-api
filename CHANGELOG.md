# Changelog

## [0.3.1](https://github.com/morphismx/mcapi/compare/v0.3.0...v0.3.1) (2026-12-04)


### Features

* expand murmur2, http, and maven parsing helpers ([145d104](https://github.com/morphismx/mcapi/commit/145d104fb25861948b2bacfd1357332254790115))

## [0.3.0](https://github.com/morphismx/mcapi/compare/v0.2.0...v0.3.0) (2026-12-04)


### ⚠ BREAKING CHANGES

* public model fields and Schedule*Request::new signatures now use jiff::Timestamp instead of chrono::DateTime<Utc>.
* polish public API surface and unify error model
* rename HttpCore to HttpClient and add McApi::builder()
* overhaul HttpCore resilience and authed-send API, add bmclapi/liteloader/content endpoints, drop slp

### Features

* migrate timestamps from chrono to jiff::Timestamp ([baca48a](https://github.com/morphismx/mcapi/commit/baca48a21b47bcdf9020a2c3052b67fcd75f02e6))
* overhaul HttpCore resilience and authed-send API, add bmclapi/liteloader/content endpoints, drop slp ([6f7763a](https://github.com/morphismx/mcapi/commit/6f7763a00625dbd707a587b49030aa172c10192c))
* polish public API surface and unify error model ([c463182](https://github.com/morphismx/mcapi/commit/c46318217a37e0894ee85f926ce91ca1779213ec))
* rename HttpCore to HttpClient and add McApi::builder() ([cc9f70f](https://github.com/morphismx/mcapi/commit/cc9f70febaaff1396fc45298bb8622748ae37d8d))

## [0.2.0](https://github.com/morphismx/mcapi/compare/v0.1.0...v0.2.0) (2026-12-04)


### ⚠ BREAKING CHANGES

* rename crate to mcapi, streamline APIs, add MCIM CDN, parse fallback, streaming Murmur2

### Features

* rename crate to mcapi, streamline APIs, add MCIM CDN, parse fallback, streaming Murmur2 ([d616714](https://github.com/morphismx/mcapi/commit/d616714cd9ab33b7f654377b4cfe36bcd21c4f3f))

## 0.1.0 (2026-12-04)


### Features

* initial unified mc-api crate ([fa3298a](https://github.com/morphismx/mcapi/commit/fa3298a352b9804c1f1d47d0443366f1b6e42e14))
