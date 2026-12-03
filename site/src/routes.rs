//! The URLs of the site: `/{lang}/`, behind an optional base path (`/RYFORGE` when the
//! site is published on GitHub Pages).

use std::sync::OnceLock;

pub use crate::i18n::Lang;

/// The GitHub repository of the project.
pub const REPO: &str = "https://github.com/maxlestage/RYFORGE";
/// The copy of the site published by GitHub Pages.
pub const PAGES_URL: &str = "https://maxlestage.github.io/RYFORGE/";
/// The Rythme language.
pub const RYTHME: &str = "https://rythme-6d6a3aaac0c6.herokuapp.com/";
/// The registry of Rythme packages.
pub const RYTHME_PACKAGES: &str = "https://rythme-paquets-8920fc92f8df.herokuapp.com/";
/// Paquets, the framework of this website.
pub const PAQUETS: &str = "https://paquets-90dfc06b6fea.herokuapp.com/";
/// The author.
pub const AUTHOR: &str = "Maxime Nathan Lestage";

static BASE: OnceLock<String> = OnceLock::new();

/// Sets the base path once, before anything is rendered: `""` (the default) or
/// `/RYFORGE`. The server takes it from `BASE_PATH`, the browser from `data-base`.
pub fn set_base(base: &str) {
    let _ = BASE.set(normalize_base(base));
}

/// `""`, or `/something` without a trailing slash.
pub fn normalize_base(base: &str) -> String {
    let base = base.trim().trim_end_matches('/');
    match base {
        "" => String::new(),
        b if b.starts_with('/') => b.to_owned(),
        b => format!("/{b}"),
    }
}

/// The base path, without trailing slash (empty by default).
pub fn base() -> &'static str {
    BASE.get().map_or("", String::as_str)
}

/// A link to `path` (which starts with `/`), behind the base path.
pub fn link(path: &str) -> String {
    format!("{}{path}", base())
}

/// The home page of a language: `/en/`, `/fr/`, `/es/`.
pub fn home_path(lang: Lang) -> String {
    format!("/{}/", lang.code())
}

/// A link to the home page of `lang`, with an optional section.
pub fn home_href(lang: Lang, anchor: &str) -> String {
    let path = link(&home_path(lang));
    if anchor.is_empty() {
        path
    } else {
        format!("{path}#{anchor}")
    }
}

/// The language of a home page path (`/fr` or `/fr/`); `None` for anything else.
pub fn parse_home(path: &str) -> Option<Lang> {
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    match parts[..] {
        [code] => Lang::parse(code),
        _ => None,
    }
}

/// The language of any path that starts with one.
pub fn lang_of(path: &str) -> Option<Lang> {
    path.split('/')
        .find(|p| !p.is_empty())
        .and_then(Lang::parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_builds_urls() {
        assert_eq!(parse_home("/fr/"), Some(Lang::Fr));
        assert_eq!(parse_home("/es"), Some(Lang::Es));
        assert_eq!(parse_home("/en/x/"), None);
        assert_eq!(parse_home("/de/"), None);
        assert_eq!(parse_home("/"), None);
        assert_eq!(lang_of("/es/nope/"), Some(Lang::Es));
        assert_eq!(home_path(Lang::Fr), "/fr/");
        // The base is not set in unit tests.
        assert_eq!(home_href(Lang::En, "pipeline"), "/en/#pipeline");
    }

    #[test]
    fn normalizes_the_base_path() {
        assert_eq!(normalize_base(""), "");
        assert_eq!(normalize_base("/"), "");
        assert_eq!(normalize_base("RYFORGE/"), "/RYFORGE");
        assert_eq!(normalize_base(" /RYFORGE "), "/RYFORGE");
    }
}
