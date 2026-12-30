//! Login news ships with the viewer. 起動時に外部サーバーへ接続しない。
mod markdown;
use serde::{Deserialize, Serialize};

/// The panel scrolls, but older news are no longer news.
const MAX_ITEMS: usize = 20;
/// In characters; longer texts are cut with an ellipsis.
const MAX_TITLE: usize = 120;
const MAX_SUMMARY: usize = 600;
/// In bytes; a longer link is dropped.
const MAX_URL: usize = 512;
/// Language of the file shown when the UI language has none.
const FALLBACK: &str = "en";
/// The news files of the repository when this viewer was built.
const BUILTIN: &[(&str, &str)] = &[
    ("en", include_str!("../../../../news/en.md")),
    ("fr", include_str!("../../../../news/fr.md")),
    ("ja", include_str!("../../../../news/ja.md")),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NewsItem {
    #[serde(default)]
    pub date: String,
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub url: String,
}

impl NewsItem {
    /// A heading without a title has nothing to show.
    fn bounded(self) -> Option<Self> {
        let title = clip(&self.title.replace('\n', " "), MAX_TITLE);
        if title.is_empty() {
            return None;
        }
        Some(Self {
            date: if markdown::is_date(&self.date) { self.date } else { String::new() },
            title,
            summary: clip(&self.summary, MAX_SUMMARY),
            url: if is_https(&self.url) { self.url } else { String::new() },
        })
    }
}

/// Printable text of at most `max` characters.
fn clip(text: &str, max: usize) -> String {
    let clean: String = text.chars().filter(|c| !c.is_control() || *c == '\n').collect();
    let clean = clean.trim();
    if clean.chars().count() <= max {
        return clean.to_owned();
    }
    let mut cut: String = clean.chars().take(max.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

/// The only links the login screen opens: plain `https://host/…` addresses.
fn is_https(url: &str) -> bool {
    url.len() <= MAX_URL
        && url.starts_with("https://")
        && !url.contains(|c: char| c.is_whitespace() || c.is_control())
        && reqwest::Url::parse(url).is_ok_and(|url| url.has_host() && url.username().is_empty() && url.password().is_none())
}

fn candidates(language: &str) -> Vec<&str> {
    let mut codes = vec![language];
    for code in [language.split('-').next().unwrap_or(language), FALLBACK] {
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    codes
}

fn builtin(language: &str) -> Vec<NewsItem> {
    candidates(language)
        .into_iter()
        .find_map(|code| {
            let (_, text) = BUILTIN.iter().find(|(builtin, _)| *builtin == code)?;
            Some(markdown::parse(text)).filter(|news| !news.is_empty())
        })
        .unwrap_or_default()
}

#[derive(Debug, Clone, PartialEq)]
pub enum VersionState {
    NotConfigured,
    Checking,
    UpToDate,
    Available { version: String, url: String },
    Failed,
}

pub struct LoginInfo {
    pub news: Vec<NewsItem>,
    pub version: VersionState,
    pub can_check_updates: bool,
    language: &'static str,
}

impl LoginInfo {
    pub fn preview_release(version: &str) -> Self {
        let language = raincheck_i18n::language();
        Self {
            news: builtin(language),
            version: VersionState::Available { version: version.into(), url: String::new() },
            can_check_updates: false,
            language,
        }
    }

    pub fn start(_: &tokio::runtime::Handle) -> Self {
        let language = raincheck_i18n::language();
        Self { news: builtin(language), version: VersionState::NotConfigured, can_check_updates: false, language }
    }

    pub fn poll(&mut self) {
        let language = raincheck_i18n::language();
        if self.language != language {
            self.language = language;
            self.news = builtin(language);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn builtin_news_in_each_language() {
        for (code, text) in BUILTIN {
            let news = markdown::parse(text);
            assert!(!news.is_empty(), "news/{code}.md has no news item");
            assert_eq!(builtin(code), news);
            // A mistake of the editor must not go unnoticed: every heading
            // written after the instructions gives an item, and no text is cut.
            let headings = text
                .rsplit("-->")
                .next()
                .unwrap_or(text)
                .lines()
                .filter(|line| line.starts_with("## "))
                .count();
            assert_eq!(news.len(), headings.min(MAX_ITEMS), "news/{code}.md: a heading has no title");
            for item in &news {
                assert!(
                    item.title.chars().count() < MAX_TITLE,
                    "news/{code}.md: title too long: {}",
                    item.title
                );
                assert!(
                    item.summary.chars().count() < MAX_SUMMARY,
                    "news/{code}.md: text too long: {}",
                    item.title
                );
            }
        }
        assert_ne!(builtin("en"), builtin("fr"));
        // A language without a file shows English.
        assert_eq!(builtin("de"), builtin("en"));
        assert_eq!(builtin("fr-CA"), builtin("fr"));
        assert_eq!(candidates("pt-BR"), ["pt-BR", "pt", "en"]);
        assert_eq!(candidates("en"), ["en"]);
    }

}
