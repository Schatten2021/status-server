use utilities::filter::{AttributeIdMatcher, SingleFilter};

fn default_path() -> Box<str> { Box::from("/api/") }

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
/// Configuration for the Api component
pub struct Config {
    /// The path at which the API lives.
    #[serde(default="default_path")]
    pub path: Box<str>,
    /// filters to apply.
    ///
    /// See [`ApiFilter`]
    #[serde(default)]
    #[serde(alias="filters")]
    pub filter: ApiFilter,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            path: default_path(),
            filter: ApiFilter::default(),
        }
    }
}
/// Filters to apply for the api.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ApiFilter {
    /// Filters applied to which attributes will be returned.
    #[serde(default)]
    #[serde(alias="attribute-filter",
        alias="filter_attribute", alias="filter_attributes", alias="filter-attribute", alias="filter-attributes",
        alias="attribute", alias="attributes")]
    pub attributes: SingleFilter<AttributeIdMatcher>,

    /// Filters applied to which elements will be returned.
    #[serde(default)]
    #[serde(alias="element-filter",
        alias="filter_element", alias="filter_elements", alias="filter-element", alias="filter-elements",
        alias="element", alias="elements")]
    pub elements: SingleFilter<Box<str>>,
}
impl ApiFilter {
    /// denies everything. Useful for users, where allowing things is additive and the user should
    /// be to disallow everything.
    pub const DENY_ALL: Self = Self {
        elements: SingleFilter::DENY_ALL,
        attributes: SingleFilter::DENY_ALL,
    };
    /// Function equivalent to [`Self::DENY_ALL`] (mainly for #[serde(default="")\])
    #[must_use]
    pub const fn deny_all() -> Self {
        Self::DENY_ALL
    }
}