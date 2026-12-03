//! The whole site through Paquets' in-memory test client: the home page of every
//! language, the redirections, the "not found" page, the PWA, the sitemap and the
//! static files.

use std::sync::Arc;

use paquets::test::TestClient;
use ryforge_site::i18n::{EN, ES, FR, Lang, Texts};
use ryforge_site::server::{ICONS, Site, app};

async fn client() -> TestClient {
    app(Arc::new(Site::load(None))).test().await
}

#[tokio::test]
async fn the_home_page_renders_in_every_language() {
    let client = client().await;
    for lang in Lang::ALL {
        let code = lang.code();
        let path = format!("/{code}/");
        let res = client.get(&path).header("host", "example.com").await;
        assert_eq!(res.status(), 200, "{path}");
        let html = res.text();
        assert!(
            html.starts_with(&format!("<!DOCTYPE html><html lang=\"{code}\">")),
            "{path}"
        );
        assert!(
            html.contains(&format!(
                r#"<link rel="canonical" href="http://example.com{path}"/>"#
            )),
            "{path}"
        );
        for alt in Lang::ALL {
            assert!(
                html.contains(&format!(
                    r#"hreflang="{}" href="http://example.com/{}/""#,
                    alt.code(),
                    alt.code()
                )),
                "{path}: {}",
                alt.code()
            );
        }
        let t = lang.texts();
        assert!(html.contains(&escape(t.meta_title)), "{path}: title");
        assert!(html.contains(&escape(t.hero_lead)), "{path}: hero");
        // Every section of the specification is on the page.
        for id in [
            "overview",
            "pipeline",
            "features",
            "architecture",
            "heroku",
            "security",
            "dx",
            "repository",
            "roadmap",
            "identity",
        ] {
            assert!(html.contains(&format!("id=\"{id}\"")), "{path}: #{id}");
        }
        // The terminal island makes the page load the browser bundle (the motion).
        assert!(
            html.contains(r#"<active-island data-island="terminal""#),
            "{path}"
        );
        assert!(html.contains("/site.css?v="), "{path}");
        assert!(html.contains("class=\"footer\""), "{path}");
        assert!(html.contains("application/ld+json"), "{path}");
        assert!(html.contains("rel=\"manifest\""), "{path}");
        let csp = res
            .header("content-security-policy")
            .unwrap_or_default()
            .to_owned();
        assert!(csp.contains("'sha256-"), "{path}: {csp}");
        assert!(
            csp.contains("https://fonts.googleapis.com"),
            "{path}: {csp}"
        );
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[tokio::test]
async fn the_root_opens_the_language_of_the_browser() {
    let client = client().await;
    for (header, target) in [
        ("fr-FR,fr;q=0.9,en;q=0.8", "/fr/"),
        ("es-ES,es;q=0.9", "/es/"),
        ("de-DE,de;q=0.9", "/en/"),
        ("", "/en/"),
    ] {
        let res = client.get("/").header("accept-language", header).await;
        assert_eq!(res.status(), 302, "{header}");
        assert_eq!(res.header("location"), Some(target), "{header}");
    }
    let res = client.get("/fr").await;
    assert_eq!(res.status(), 301);
    assert_eq!(res.header("location"), Some("/fr/"));
}

#[tokio::test]
async fn unknown_addresses_answer_404_in_their_language() {
    let client = client().await;
    for (path, lang) in [("/es/nada/", "es"), ("/de/", "en"), ("/nope", "en")] {
        let res = client.get(path).await;
        assert_eq!(res.status(), 404, "{path}");
        let html = res.text();
        assert!(
            html.starts_with(&format!("<!DOCTYPE html><html lang=\"{lang}\">")),
            "{path}"
        );
        assert!(html.contains("noindex"), "{path}");
    }
}

#[tokio::test]
async fn the_site_is_an_installable_app() {
    let client = client().await;
    let manifest = client.get("/fr/manifest.webmanifest").await;
    assert_eq!(manifest.status(), 200);
    let json = manifest.text();
    assert!(json.contains("\"start_url\":\"/fr/\""), "{json}");
    for icon in &ICONS[..3] {
        assert!(json.contains(icon), "{icon} missing from the manifest");
    }
    assert_eq!(client.get("/sw.js").await.status(), 200);
    for icon in ICONS {
        let res = client.get(icon).await;
        assert_eq!(res.status(), 200, "{icon}");
        assert!(res.bytes().starts_with(b"\x89PNG"), "{icon}");
    }
    for file in ["/assets/logo.svg", "/assets/og-image.png", "/site.css"] {
        assert_eq!(client.get(file).await.status(), 200, "{file}");
    }
}

#[tokio::test]
async fn search_engines_find_every_language() {
    let client = client().await;
    let sitemap = client
        .get("/sitemap.xml")
        .header("host", "example.com")
        .await
        .text();
    for lang in Lang::ALL {
        assert!(sitemap.contains(&format!("<loc>http://example.com/{}/</loc>", lang.code())));
    }
    let robots = client
        .get("/robots.txt")
        .header("host", "example.com")
        .await
        .text();
    assert!(robots.contains("Sitemap: http://example.com/sitemap.xml"));
}

/// Every text is really translated: the French and Spanish pages do not show English
/// sentences (names such as "RYFORGE" or "Heroku" excepted).
#[test]
fn every_text_is_translated() {
    fn sentences(t: &Texts) -> Vec<&'static str> {
        let mut out = vec![
            t.meta_title,
            t.meta_description,
            t.hero_lead,
            t.hero_sub,
            t.overview_title,
            t.overview_lead,
            t.overview_text,
            t.overview_quote,
            t.pipeline_title,
            t.features_title,
            t.arch_title,
            t.heroku_title,
            t.security_title,
            t.dx_title,
            t.repo_title,
            t.roadmap_title,
            t.roadmap_note,
            t.goal_text,
            t.cta_text,
            t.footer_tagline,
            t.footer_rights,
            t.footer_privacy,
            t.nf_title,
        ];
        out.extend(t.groups.iter().map(|g| g.text));
        out.extend(t.groups.iter().flat_map(|g| g.points));
        out.extend(t.stages.iter().map(|s| s.text));
        out.extend(t.security_points.iter().map(|s| s.text));
        out.extend(t.term_log);
        out.extend(t.repo_desc);
        out
    }
    let en = sentences(&EN);
    for (name, other) in [("fr", sentences(&FR)), ("es", sentences(&ES))] {
        assert_eq!(en.len(), other.len());
        for (a, b) in en.iter().zip(&other) {
            assert!(!b.trim().is_empty(), "{name}: an empty text");
            assert_ne!(a, b, "{name}: not translated: {a}");
        }
    }
}
