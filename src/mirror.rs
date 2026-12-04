//! URL prefix rewrite rules and built-in mirror routing presets (BMCLAPI, MCIM, China).

/// A prefix rewrite rule mapping an upstream origin/prefix to a mirror prefix.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteRule {
    /// Upstream URL prefix to match on a segment boundary.
    pub from: String,
    /// Replacement mirror URL prefix.
    pub to: String,
}

impl RewriteRule {
    /// Creates a new URL prefix rewrite rule.
    #[must_use]
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into().trim_end_matches('/').to_string(),
            to: to.into().trim_end_matches('/').to_string(),
        }
    }

    /// Applies this rule if `url` starts with `self.from` on a segment boundary.
    #[must_use]
    pub fn apply(&self, url: &str) -> Option<String> {
        let rest = url.strip_prefix(&self.from)?;
        if rest.is_empty() || rest.starts_with('/') || rest.starts_with('?') {
            Some(format!("{}{}", self.to, rest))
        } else {
            None
        }
    }
}

/// Mirror routing strategy applied to outbound URLs.
///
/// Built-in route tables follow:
/// - BMCLAPI: <https://bmclapidoc.bangbang93.com/>
/// - MCIMirror: <https://docs.mcimirror.top/>
#[non_exhaustive]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Mirror {
    /// Use official upstream endpoints directly.
    #[default]
    Official,
    /// Route Mojang, Piston, Fabric, Quilt, Forge, NeoForge, LiteLoader, and authlib-injector URLs through BMCLAPI.
    Bmclapi,
    /// Route Modrinth and CurseForge API and download CDN URLs through MCIMirror.
    Mcim,
    /// Combines BMCLAPI (Mojang/Loaders/ALI) and MCIM (Modrinth/CurseForge).
    ///
    /// Zero-allocation preset equivalent to `Mirror::Combined(vec![Mirror::Bmclapi, Mirror::Mcim])`.
    China,
    /// Applies multiple mirrors in order (first matching rule wins).
    Combined(Vec<Mirror>),
    /// Applies custom prefix rewrite rules in order.
    Custom(Vec<RewriteRule>),
}

const BMCLAPI_RULES: &[(&str, &str)] = &[
    (
        "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json",
        "https://bmclapi2.bangbang93.com/forge/promos",
    ),
    (
        "https://dl.liteloader.com/versions/versions.json",
        "https://bmclapi2.bangbang93.com/maven/com/mumfrey/liteloader/versions.json",
    ),
    (
        "https://meta.quiltmc.org",
        "https://bmclapi2.bangbang93.com/quilt-meta",
    ),
    (
        "https://maven.quiltmc.org/repository/release",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://piston-meta.mojang.com",
        "https://bmclapi2.bangbang93.com",
    ),
    (
        "https://launchermeta.mojang.com",
        "https://bmclapi2.bangbang93.com",
    ),
    (
        "https://piston-data.mojang.com",
        "https://bmclapi2.bangbang93.com",
    ),
    (
        "https://launcher.mojang.com",
        "https://bmclapi2.bangbang93.com",
    ),
    (
        "https://resources.download.minecraft.net",
        "https://bmclapi2.bangbang93.com/assets",
    ),
    (
        "https://libraries.minecraft.net",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://meta.fabricmc.net",
        "https://bmclapi2.bangbang93.com/fabric-meta",
    ),
    (
        "https://maven.fabricmc.net",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://maven.minecraftforge.net",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://files.minecraftforge.net/maven",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://maven.neoforged.net/releases",
        "https://bmclapi2.bangbang93.com/maven",
    ),
    (
        "https://authlib-injector.yushi.moe",
        "https://bmclapi2.bangbang93.com/mirrors/authlib-injector",
    ),
];

const MCIM_RULES: &[(&str, &str)] = &[
    (
        "https://api.modrinth.com",
        "https://mod.mcimirror.top/modrinth",
    ),
    (
        "https://api.curseforge.com",
        "https://mod.mcimirror.top/curseforge",
    ),
    ("https://cdn.modrinth.com", "https://mod.mcimirror.top"),
    ("https://edge.forgecdn.net", "https://mod.mcimirror.top"),
    (
        "https://mediafilez.forgecdn.net",
        "https://mod.mcimirror.top",
    ),
];

impl Mirror {
    /// Rewrites `url` according to this mirror configuration, returning the original URL
    /// if no rule matches.
    ///
    /// ```
    /// use mcapi::Mirror;
    ///
    /// assert_eq!(
    ///     Mirror::Bmclapi.rewrite_url("https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"),
    ///     "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json"
    /// );
    /// ```
    #[must_use]
    pub fn rewrite_url(&self, url: &str) -> String {
        let mut first = None;
        self.visit_mirror_candidates(url, &mut |rewritten| {
            first = Some(rewritten);
            false
        });
        first.unwrap_or_else(|| url.to_string())
    }

    /// Returns `true` if `self` rewrites `url` to a different target URL.
    #[must_use]
    pub fn is_rewritten(&self, url: &str) -> bool {
        let mut found = false;
        self.visit_mirror_candidates(url, &mut |_| {
            found = true;
            false
        });
        found
    }

    /// Returns all distinct candidate URLs for `official_url` in priority order
    /// (matching mirror URLs first, followed by `official_url` as the final fallback).
    #[must_use]
    pub fn candidate_urls(&self, official_url: &str) -> Vec<String> {
        let mut out = Vec::new();
        self.visit_mirror_candidates(official_url, &mut |rewritten| {
            push_unique(&mut out, rewritten);
            true
        });
        push_unique(&mut out, official_url.to_string());
        out
    }

    fn visit_mirror_candidates(
        &self,
        official_url: &str,
        visit: &mut impl FnMut(String) -> bool,
    ) -> bool {
        match self {
            Mirror::Official => true,
            Mirror::Bmclapi => visit_static_rules(BMCLAPI_RULES, official_url, visit),
            Mirror::Mcim => visit_static_rules(MCIM_RULES, official_url, visit),
            Mirror::China => {
                visit_static_rules(BMCLAPI_RULES, official_url, visit)
                    && visit_static_rules(MCIM_RULES, official_url, visit)
            }
            Mirror::Combined(mirrors) => mirrors
                .iter()
                .all(|m| m.visit_mirror_candidates(official_url, visit)),
            Mirror::Custom(rules) => {
                for rule in rules {
                    if let Some(rewritten) = rule.apply(official_url)
                        && rewritten != official_url
                        && !visit(rewritten)
                    {
                        return false;
                    }
                }
                true
            }
        }
    }
}

fn push_unique(out: &mut Vec<String>, url: String) {
    if !out.contains(&url) {
        out.push(url);
    }
}

fn visit_static_rules(
    rules: &[(&str, &str)],
    official_url: &str,
    visit: &mut impl FnMut(String) -> bool,
) -> bool {
    for (from, to) in rules {
        if let Some(rest) = official_url.strip_prefix(from)
            && (rest.is_empty() || rest.starts_with('/') || rest.starts_with('?'))
        {
            let rewritten = format!("{to}{rest}");
            if rewritten != official_url {
                return visit(rewritten);
            }
            return true;
        }
    }
    true
}
