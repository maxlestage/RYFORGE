<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
The official buildpack and deployment infrastructure of the Rythme language.</p>

<p align="center">English · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a></p>

---

This repository holds the **presentation website** of RYFORGE, written **in Rust only**
with [Paquets](https://github.com/maxlestage/Paquets):

- the server renders every page (English, French, Spanish) with Paquets;
- the motion (loader, reveals, counters, parallax, sparks, the deploy terminal…) is a
  Rust → WebAssembly bundle hydrating Paquets islands;
- mobile first, no horizontal scroll from 320 px up, `prefers-reduced-motion` respected;
- installable PWA (manifest per language, service worker, icons);
- SEO: canonical URLs, `hreflang`, Open Graph, JSON-LD, sitemap, robots.

| Where | URL |
| --- | --- |
| GitHub Pages | https://maxlestage.github.io/RYFORGE/ |
| Heroku | https://ryforge.herokuapp.com (or the URL shown by the deploy workflow) |

## Everything from a phone

No computer needed: the GitHub app (or github.com in a mobile browser) is enough.

1. **Work on a branch** (anything but `master`). Every push runs **CI** (format, clippy,
   tests, WebAssembly bundle, static export). When it is green, the branch is **merged
   into `master` automatically**, then GitHub Pages and Heroku are deployed.
   Branches named `wip/…` are tested but never merged.
2. **GitHub Pages**, once: *Settings → Pages → Build and deployment → Source:
   GitHub Actions*.
3. **Heroku**, once: *Settings → Secrets and variables → Actions*:
   - secret `HEROKU_API_KEY` (Heroku → Account settings → API Key → Reveal);
   - optional variables `HEROKU_APP_NAME` (default `ryforge`) and `HEROKU_REGION`
     (`us` or `eu`).

   The app is created if needed, on the `heroku-26` stack with the
   [`emk/rust`](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust)
   buildpack. No Heroku CLI: the workflow uses the Platform API.
4. **Redeploy by hand**: *Actions → GitHub Pages* or *Deploy to Heroku → Run workflow*.

## Layout

```
.github/workflows/   ci.yml (tests + auto-merge), pages.yml, heroku.yml
RustConfig           emk/rust settings: installs Rust, then runs heroku-build.sh
heroku-build.sh      builds the server and the WebAssembly bundle
Procfile             web: target/release/ryforge-site
app.json             Heroku app description (stack, buildpack)
site/
  src/i18n.rs        every text, in English, French and Spanish
  src/server/        Paquets app: routes, pages, PWA, static export
  src/islands.rs     interactive islands (deploy terminal, language picker)
  src/client/        WebAssembly: hydration and all the motion
  public/            site.css, logo, Open Graph image, PWA icons
  tests/             pages, languages, PWA, export
```

## On a computer (optional)

```sh
./heroku-build.sh                                  # server + WebAssembly bundle
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # static site
```

Rust 1.95 or newer, with the `wasm32-unknown-unknown` target.

---

© Maxime Nathan Lestage — RYFORGE is part of the
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/) ecosystem.
