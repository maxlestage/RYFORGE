<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
Le buildpack et l'infrastructure de déploiement officiels du langage Rythme.</p>

<p align="center"><a href="README.md">English</a> · Français · <a href="README.es.md">Español</a></p>

---

Ce dépôt contient le **site de présentation** de RYFORGE, écrit **uniquement en Rust**
avec [Paquets](https://github.com/maxlestage/Paquets) :

- le serveur rend chaque page (anglais, français, espagnol) avec Paquets ;
- les animations (chargement, apparitions, compteurs, parallaxe, étincelles, terminal de
  déploiement…) sont un module Rust → WebAssembly qui hydrate des îlots Paquets ;
- mobile first, aucun défilement horizontal dès 320 px, `prefers-reduced-motion` respecté ;
- PWA installable (manifeste par langue, service worker, icônes) ;
- SEO : URL canoniques, `hreflang`, Open Graph, JSON-LD, sitemap, robots.

| Où | URL |
| --- | --- |
| GitHub Pages | https://maxlestage.github.io/RYFORGE/ |
| Heroku | https://ryforge.herokuapp.com (ou l'URL affichée par le workflow) |

## Tout depuis un téléphone

Pas besoin d'ordinateur : l'app GitHub (ou github.com dans le navigateur) suffit.

1. **Travailler sur une branche** (tout sauf `master`). Chaque push lance la **CI**
   (format, clippy, tests, module WebAssembly, export statique). Si tout est vert, la
   branche est **fusionnée automatiquement dans `master`**, puis GitHub Pages et Heroku
   sont déployés. Les branches `wip/…` sont testées mais jamais fusionnées.
2. **GitHub Pages**, une seule fois : *Settings → Pages → Build and deployment →
   Source : GitHub Actions*.
3. **Heroku**, une seule fois : *Settings → Secrets and variables → Actions* :
   - secret `HEROKU_API_KEY` (Heroku → Account settings → API Key → Reveal) ;
   - variables facultatives `HEROKU_APP_NAME` (par défaut `ryforge`) et
     `HEROKU_REGION` (`us` ou `eu`).

   L'app est créée si besoin, sur la stack `heroku-26` avec le buildpack
   [`emk/rust`](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust).
   Pas de CLI Heroku : le workflow passe par la Platform API.
4. **Redéployer à la main** : *Actions → GitHub Pages* ou *Deploy to Heroku → Run
   workflow*.

## Organisation

```
.github/workflows/   ci.yml (tests + fusion auto), pages.yml, heroku.yml
RustConfig           réglages emk/rust : installe Rust puis lance heroku-build.sh
heroku-build.sh      compile le serveur et le module WebAssembly
Procfile             web: target/release/ryforge-site
app.json             description de l'app Heroku (stack, buildpack)
site/
  src/i18n.rs        tous les textes, en anglais, français et espagnol
  src/server/        app Paquets : routes, pages, PWA, export statique
  src/islands.rs     îlots interactifs (terminal de déploiement, choix de langue)
  src/client/        WebAssembly : hydratation et toutes les animations
  public/            site.css, logo, image Open Graph, icônes PWA
  tests/             pages, langues, PWA, export
```

## Sur un ordinateur (facultatif)

```sh
./heroku-build.sh                                  # serveur + module WebAssembly
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # site statique
```

Rust 1.95 ou plus récent, avec la cible `wasm32-unknown-unknown`.

---

© Maxime Nathan Lestage — RYFORGE fait partie de l'écosystème
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/).
