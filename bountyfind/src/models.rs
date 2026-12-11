#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    GitHubBounty,
    HackerNews,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct BountyItem {
    pub source: SourceKind,
    pub repo_or_origin: String,
    pub title: String,
    pub url: String,
    pub reward_usd: Option<u32>,
    pub comments: u32,
    pub labels: Vec<String>,
    pub updated_at: String,
}
