use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use url::Url;

use super::project::{ProjectType, SideSupport};

/// Comparison operator used inside Modrinth search facets.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FacetOperator {
    #[default]
    Equals,
    NotEquals,
    GreaterOrEqual,
    Greater,
    LessOrEqual,
    Less,
}

impl FacetOperator {
    /// Returns the Modrinth facet operator syntax (`":"`, `"!="`, `">="`, `">"`, `"<="`, `"<"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            FacetOperator::Equals => ":",
            FacetOperator::NotEquals => "!=",
            FacetOperator::GreaterOrEqual => ">=",
            FacetOperator::Greater => ">",
            FacetOperator::LessOrEqual => "<=",
            FacetOperator::Less => "<",
        }
    }
}

/// Strongly typed search facet condition for Modrinth `/v2/search`.
#[non_exhaustive]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Facet {
    ProjectType(ProjectType),
    Categories(String),
    Versions(String),
    ClientSide(SideSupport),
    ServerSide(SideSupport),
    OpenSource(bool),
    Title(String),
    Author(String),
    Follows(FacetOperator, u64),
    ProjectId(String),
    License(String),
    Downloads(FacetOperator, u64),
    Custom {
        key: String,
        op: FacetOperator,
        value: String,
    },
}

impl Facet {
    /// Formats this facet into Modrinth's `"key:value"` or `"key>=value"` string.
    #[must_use]
    pub fn to_facet_string(&self) -> String {
        match self {
            Facet::ProjectType(t) => format!("project_type:{}", t.as_str()),
            Facet::Categories(c) => format!("categories:{c}"),
            Facet::Versions(v) => format!("versions:{v}"),
            Facet::ClientSide(s) => format!("client_side:{}", s.as_str()),
            Facet::ServerSide(s) => format!("server_side:{}", s.as_str()),
            Facet::OpenSource(b) => format!("open_source:{b}"),
            Facet::Title(t) => format!("title:{t}"),
            Facet::Author(a) => format!("author:{a}"),
            Facet::Follows(op, n) => format!("follows{}{}", op.as_str(), n),
            Facet::ProjectId(id) => format!("project_id:{id}"),
            Facet::License(l) => format!("license:{l}"),
            Facet::Downloads(op, n) => format!("downloads{}{}", op.as_str(), n),
            Facet::Custom { key, op, value } => format!("{key}{}{value}", op.as_str()),
        }
    }
}

/// Conjunctive Normal Form (AND of OR groups) builder for Modrinth `facets` query parameter.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FacetBuilder {
    groups: Vec<Vec<String>>,
}

impl FacetBuilder {
    /// Creates an empty [`FacetBuilder`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a single required facet (`AND` group of size 1).
    #[must_use]
    #[allow(clippy::needless_pass_by_value)]
    pub fn and(mut self, facet: Facet) -> Self {
        self.groups.push(vec![facet.to_facet_string()]);
        self
    }

    /// Appends an `OR` group of facets (`AND`ed with existing groups).
    #[must_use]
    pub fn or_group(mut self, facets: impl IntoIterator<Item = Facet>) -> Self {
        let items: Vec<String> = facets.into_iter().map(|f| f.to_facet_string()).collect();
        if !items.is_empty() {
            self.groups.push(items);
        }
        self
    }

    /// Returns `true` if no facet groups have been added.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// Serializes the CNF facet matrix as the JSON string expected by `/v2/search`.
    #[must_use]
    pub fn to_json_string(&self) -> String {
        serde_json::to_string(&self.groups).unwrap_or_else(|_| "[]".to_string())
    }
}

/// Sort index options for Modrinth `/v2/search`.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SearchIndex {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

fn serialize_facets<S: serde::Serializer>(
    facets: &Option<FacetBuilder>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match facets {
        Some(f) if !f.is_empty() => serializer.serialize_str(&f.to_json_string()),
        _ => serializer.serialize_none(),
    }
}

/// Fluent query builder for `GET /v2/search`.
#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
pub struct SearchQuery {
    pub query: Option<String>,
    #[serde(serialize_with = "serialize_facets")]
    pub facets: Option<FacetBuilder>,
    pub index: Option<SearchIndex>,
    pub offset: Option<u32>,
    pub limit: Option<u32>,
}

impl SearchQuery {
    /// Creates an empty [`SearchQuery`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the full-text search query string.
    #[must_use]
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// Sets the CNF facet filter matrix.
    #[must_use]
    pub fn facets(mut self, facets: FacetBuilder) -> Self {
        self.facets = Some(facets);
        self
    }

    /// Sets the result sort order (`relevance`, `downloads`, `follows`, `newest`, `updated`).
    #[must_use]
    pub fn index(mut self, index: SearchIndex) -> Self {
        self.index = Some(index);
        self
    }

    /// Sets the zero-based pagination offset.
    #[must_use]
    pub fn offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    /// Sets maximum returned hits (`1..=100`).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Response returned by `GET /v2/search`.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SearchResults {
    pub hits: Vec<SearchHit>,
    pub offset: u32,
    pub limit: u32,
    pub total_hits: u64,
}

/// Single project hit inside [`SearchResults`].
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct SearchHit {
    pub project_id: String,
    pub project_type: ProjectType,
    pub slug: String,
    pub author: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub display_categories: Vec<String>,
    #[serde(default)]
    pub versions: Vec<String>,
    pub downloads: u64,
    pub follows: u64,
    #[serde(default)]
    pub icon_url: Option<Url>,
    pub date_created: DateTime<Utc>,
    pub date_modified: DateTime<Utc>,
    #[serde(default)]
    pub latest_version: Option<String>,
    pub license: String,
    pub client_side: SideSupport,
    pub server_side: SideSupport,
    #[serde(default)]
    pub gallery: Vec<Url>,
    #[serde(default)]
    pub featured_gallery: Option<Url>,
    #[serde(default)]
    pub color: Option<u32>,
}
