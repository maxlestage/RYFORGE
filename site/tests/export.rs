//! The static export for GitHub Pages, behind the `/RYFORGE` base path.

use std::path::Path;

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn exports_every_page_behind_the_base_path() {
    let out = std::env::temp_dir().join(format!("ryforge-site-export-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let written = ryforge_site::server::export::export(
        &out,
        "/RYFORGE",
        Some("https://maxlestage.github.io/RYFORGE".into()),
    )
    .await
    .unwrap();
    assert!(written > 10);
    for file in [
        "index.html",
        "404.html",
        "en/index.html",
        "fr/index.html",
        "es/index.html",
        "manifest.webmanifest",
        "fr/manifest.webmanifest",
        "sw.js",
        "sitemap.xml",
        "robots.txt",
        "site.css",
        "assets/logo.svg",
        "assets/og-image.png",
        "icons/icon-192.png",
        "icons/icon-512.png",
        "icons/icon-maskable-512.png",
        "icons/apple-touch-icon.png",
        ".nojekyll",
    ] {
        assert!(out.join(file).is_file(), "{file} is missing");
    }

    let fr = std::fs::read_to_string(out.join("fr/index.html")).unwrap();
    assert!(fr.contains(r#"href="/RYFORGE/en/""#));
    assert!(fr.contains(r#"href="/RYFORGE/fr/#pipeline""#));
    assert!(fr.contains(r#"href="/RYFORGE/site.css?v="#));
    assert!(
        fr.contains(r#"<link rel="canonical" href="https://maxlestage.github.io/RYFORGE/fr/"/>"#)
    );
    assert!(fr.contains(r#""/RYFORGE/fr/manifest.webmanifest""#));
    assert!(fr.contains(r#"data-base="/RYFORGE""#));

    // The root opens the visitor's language in the browser, the 404 offers the three.
    let root = std::fs::read_to_string(out.join("index.html")).unwrap();
    assert!(root.contains(r#"data-island="picker""#));
    assert!(root.contains("en:auto"));
    let missing = std::fs::read_to_string(out.join("404.html")).unwrap();
    for code in ["en", "fr", "es"] {
        assert!(missing.contains(&format!(r#"href="/RYFORGE/{code}/""#)));
    }

    let manifest = std::fs::read_to_string(out.join("es/manifest.webmanifest")).unwrap();
    assert!(manifest.contains("\"/RYFORGE/es/\""), "{manifest}");
    assert!(
        manifest.contains("\"/RYFORGE/icons/icon-192.png\""),
        "{manifest}"
    );

    // No page links to the root of the host: every internal link has the base path.
    let mut all = Vec::new();
    files(&out, &mut all);
    for file in all
        .iter()
        .filter(|f| f.extension().is_some_and(|e| e == "html"))
    {
        let html = std::fs::read_to_string(file).unwrap();
        for attr in ["href=\"/", "src=\"/"] {
            for (at, _) in html.match_indices(attr) {
                let rest = &html[at + attr.len()..];
                assert!(
                    rest.starts_with("RYFORGE"),
                    "{}: {}",
                    file.display(),
                    &rest[..rest.len().min(40)]
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&out);
}
