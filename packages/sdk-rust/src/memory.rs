// Generated from schema/memory-search-output.schema.json by typify. Do not edit;
// run `POLYDEUKES_REGEN_IR=1 cargo test --test ir_generated` to regenerate.

///What `pdks memory search --json` prints on stdout at exit 0. An empty `results` is a search that found nothing; every failure exits non-zero with nothing on stdout. Objects stay open so a host built against this schema keeps reading a newer command's output.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[non_exhaustive]
pub struct MemorySearchOutput {
    ///The matched sections, in the command's ranking order.
    pub results: ::std::vec::Vec<MemorySearchResult>,
}
impl MemorySearchOutput {
    pub fn builder() -> builder::MemorySearchOutput {
        Default::default()
    }
}
///One section the search matched.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[non_exhaustive]
pub struct MemorySearchResult {
    ///The id of the document the section belongs to.
    #[serde(rename = "conceptId")]
    pub concept_id: ::std::string::String,
    ///The document's title.
    #[serde(rename = "docTitle")]
    pub doc_title: ::std::string::String,
    ///The section id: the document id, `#`, and the heading's slug.
    pub id: ::std::string::String,
    ///How the query matched: every word, some words, or a substring scan.
    #[serde(rename = "matchPath")]
    pub match_path: MemorySearchResultMatchPath,
    ///The section's heading.
    #[serde(rename = "sectionTitle")]
    pub section_title: ::std::string::String,
    ///Whether the document's `stale_after` date has passed.
    pub stale: bool,
    ///The document's status as its front matter states it.
    pub status: ::std::string::String,
    ///The documents that directly replace this section's document, sorted; empty when none.
    #[serde(rename = "supersededBy")]
    pub superseded_by: ::std::vec::Vec<::std::string::String>,
    ///Who verified the document: a human reviewer, a machine, or nobody.
    pub trust: MemorySearchResultTrust,
}
impl MemorySearchResult {
    pub fn builder() -> builder::MemorySearchResult {
        Default::default()
    }
}
///How the query matched: every word, some words, or a substring scan.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[non_exhaustive]
pub enum MemorySearchResultMatchPath {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
    #[serde(rename = "like")]
    Like,
}
impl ::std::fmt::Display for MemorySearchResultMatchPath {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::And => f.write_str("and"),
            Self::Or => f.write_str("or"),
            Self::Like => f.write_str("like"),
        }
    }
}
impl ::std::str::FromStr for MemorySearchResultMatchPath {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "and" => Ok(Self::And),
            "or" => Ok(Self::Or),
            "like" => Ok(Self::Like),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MemorySearchResultMatchPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MemorySearchResultMatchPath {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Who verified the document: a human reviewer, a machine, or nobody.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[non_exhaustive]
pub enum MemorySearchResultTrust {
    #[serde(rename = "human-reviewed")]
    HumanReviewed,
    #[serde(rename = "machine-verified")]
    MachineVerified,
    #[serde(rename = "unverified")]
    Unverified,
}
impl ::std::fmt::Display for MemorySearchResultTrust {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::HumanReviewed => f.write_str("human-reviewed"),
            Self::MachineVerified => f.write_str("machine-verified"),
            Self::Unverified => f.write_str("unverified"),
        }
    }
}
impl ::std::str::FromStr for MemorySearchResultTrust {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "human-reviewed" => Ok(Self::HumanReviewed),
            "machine-verified" => Ok(Self::MachineVerified),
            "unverified" => Ok(Self::Unverified),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MemorySearchResultTrust {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for MemorySearchResultTrust {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/// Types for composing complex structures.
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct MemorySearchOutput {
        results: ::std::result::Result<
            ::std::vec::Vec<super::MemorySearchResult>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for MemorySearchOutput {
        fn default() -> Self {
            Self {
                results: Err("no value supplied for results".to_string()),
            }
        }
    }
    impl MemorySearchOutput {
        pub fn results<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::MemorySearchResult>>,
            T::Error: ::std::fmt::Display,
        {
            self.results = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for results: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<MemorySearchOutput> for super::MemorySearchOutput {
        type Error = super::error::ConversionError;
        fn try_from(
            value: MemorySearchOutput,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { results: value.results? })
        }
    }
    impl ::std::convert::From<super::MemorySearchOutput> for MemorySearchOutput {
        fn from(value: super::MemorySearchOutput) -> Self {
            Self { results: Ok(value.results) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct MemorySearchResult {
        concept_id: ::std::result::Result<::std::string::String, ::std::string::String>,
        doc_title: ::std::result::Result<::std::string::String, ::std::string::String>,
        id: ::std::result::Result<::std::string::String, ::std::string::String>,
        match_path: ::std::result::Result<
            super::MemorySearchResultMatchPath,
            ::std::string::String,
        >,
        section_title: ::std::result::Result<
            ::std::string::String,
            ::std::string::String,
        >,
        stale: ::std::result::Result<bool, ::std::string::String>,
        status: ::std::result::Result<::std::string::String, ::std::string::String>,
        superseded_by: ::std::result::Result<
            ::std::vec::Vec<::std::string::String>,
            ::std::string::String,
        >,
        trust: ::std::result::Result<
            super::MemorySearchResultTrust,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for MemorySearchResult {
        fn default() -> Self {
            Self {
                concept_id: Err("no value supplied for concept_id".to_string()),
                doc_title: Err("no value supplied for doc_title".to_string()),
                id: Err("no value supplied for id".to_string()),
                match_path: Err("no value supplied for match_path".to_string()),
                section_title: Err("no value supplied for section_title".to_string()),
                stale: Err("no value supplied for stale".to_string()),
                status: Err("no value supplied for status".to_string()),
                superseded_by: Err("no value supplied for superseded_by".to_string()),
                trust: Err("no value supplied for trust".to_string()),
            }
        }
    }
    impl MemorySearchResult {
        pub fn concept_id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.concept_id = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for concept_id: {e}")
                });
            self
        }
        pub fn doc_title<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.doc_title = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for doc_title: {e}")
                });
            self
        }
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
        pub fn match_path<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::MemorySearchResultMatchPath>,
            T::Error: ::std::fmt::Display,
        {
            self.match_path = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for match_path: {e}")
                });
            self
        }
        pub fn section_title<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.section_title = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for section_title: {e}")
                });
            self
        }
        pub fn stale<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<bool>,
            T::Error: ::std::fmt::Display,
        {
            self.stale = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for stale: {e}"));
            self
        }
        pub fn status<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.status = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for status: {e}"));
            self
        }
        pub fn superseded_by<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.superseded_by = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for superseded_by: {e}")
                });
            self
        }
        pub fn trust<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::MemorySearchResultTrust>,
            T::Error: ::std::fmt::Display,
        {
            self.trust = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for trust: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<MemorySearchResult> for super::MemorySearchResult {
        type Error = super::error::ConversionError;
        fn try_from(
            value: MemorySearchResult,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                concept_id: value.concept_id?,
                doc_title: value.doc_title?,
                id: value.id?,
                match_path: value.match_path?,
                section_title: value.section_title?,
                stale: value.stale?,
                status: value.status?,
                superseded_by: value.superseded_by?,
                trust: value.trust?,
            })
        }
    }
    impl ::std::convert::From<super::MemorySearchResult> for MemorySearchResult {
        fn from(value: super::MemorySearchResult) -> Self {
            Self {
                concept_id: Ok(value.concept_id),
                doc_title: Ok(value.doc_title),
                id: Ok(value.id),
                match_path: Ok(value.match_path),
                section_title: Ok(value.section_title),
                stale: Ok(value.stale),
                status: Ok(value.status),
                superseded_by: Ok(value.superseded_by),
                trust: Ok(value.trust),
            }
        }
    }
}
/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
