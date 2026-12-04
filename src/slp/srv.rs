#[cfg(feature = "slp-srv")]
use std::net::IpAddr;

/// Resolved host and TCP port used for a Minecraft Java Edition connection.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTarget {
    pub host: String,
    pub port: u16,
    pub via_srv: bool,
}

#[cfg(feature = "slp-srv")]
#[derive(Clone, Debug, Default)]
pub(crate) struct SrvResolverCache(
    std::sync::Arc<std::sync::OnceLock<Option<hickory_resolver::TokioResolver>>>,
);

#[cfg(feature = "slp-srv")]
impl SrvResolverCache {
    fn get(&self) -> Option<&hickory_resolver::TokioResolver> {
        self.0
            .get_or_init(|| {
                hickory_resolver::Resolver::builder_tokio()
                    .ok()
                    .and_then(|b| b.build().ok())
            })
            .as_ref()
    }
}

/// Resolves a Minecraft Java target host/port, querying `_minecraft._tcp.<host>`
/// (RFC 2782, <https://datatracker.ietf.org/doc/html/rfc2782>) when `port` is `None`
/// and `enable_srv` is `true` (with `srv` feature enabled).
pub async fn resolve_java_target(
    host: &str,
    port: Option<u16>,
    enable_srv: bool,
) -> ResolvedTarget {
    #[cfg(feature = "slp-srv")]
    {
        resolve_java_target_with_cache(host, port, enable_srv, None).await
    }
    #[cfg(not(feature = "slp-srv"))]
    {
        resolve_java_target_inner(host, port, enable_srv)
    }
}

#[cfg(feature = "slp-srv")]
pub(crate) async fn resolve_java_target_with_cache(
    host: &str,
    port: Option<u16>,
    enable_srv: bool,
    cache: Option<&SrvResolverCache>,
) -> ResolvedTarget {
    let fallback = resolve_java_target_inner(host, port, enable_srv);
    let clean_host = normalize_host_literal(host);
    if port.is_some()
        || !enable_srv
        || clean_host.eq_ignore_ascii_case("localhost")
        || clean_host.parse::<IpAddr>().is_ok()
    {
        return fallback;
    }

    if let Some(srv) = lookup_minecraft_srv(clean_host, cache).await {
        return srv;
    }
    fallback
}

fn resolve_java_target_inner(host: &str, port: Option<u16>, _enable_srv: bool) -> ResolvedTarget {
    ResolvedTarget {
        host: normalize_host_literal(host).to_string(),
        port: port.unwrap_or(25565),
        via_srv: false,
    }
}

pub(crate) fn normalize_host_literal(host: &str) -> &str {
    host.trim().trim_start_matches('[').trim_end_matches(']')
}

#[cfg(feature = "slp-srv")]
async fn lookup_minecraft_srv(
    host: &str,
    cache: Option<&SrvResolverCache>,
) -> Option<ResolvedTarget> {
    use hickory_resolver::proto::rr::RData;

    let owned;
    let resolver = match cache {
        Some(c) => c.get()?,
        None => {
            owned = hickory_resolver::Resolver::builder_tokio()
                .ok()?
                .build()
                .ok()?;
            &owned
        }
    };
    let query = format!("_minecraft._tcp.{}.", host.trim_end_matches('.'));
    let lookup = resolver.srv_lookup(query).await.ok()?;
    let best = lookup
        .answers()
        .iter()
        .filter_map(|rec| match &rec.data {
            RData::SRV(srv) if srv.port != 0 => {
                let target = srv.target.to_utf8().trim_end_matches('.').to_string();
                if target.is_empty() {
                    None
                } else {
                    Some((
                        srv.priority,
                        std::cmp::Reverse(srv.weight),
                        target,
                        srv.port,
                    ))
                }
            }
            _ => None,
        })
        .min_by_key(|(prio, rev_weight, _, _)| (*prio, *rev_weight))?;
    Some(ResolvedTarget {
        host: best.2,
        port: best.3,
        via_srv: true,
    })
}
