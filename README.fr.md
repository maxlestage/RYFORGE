<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
Le buildpack et l'infrastructure de déploiement officiels du langage Rythme.</p>

<p align="center"><a href="README.md">English</a> · Français · <a href="README.es.md">Español</a></p>

---

Ce dépôt contient **le buildpack** (`bin/`, `lib/`), qui construit et déploie les
applications Rythme sur Heroku, et son **site de présentation** (`site/`).

## Déployer une application Rythme sur Heroku

```sh
cd mon_app                      # un projet créé par `rythme new`, ou des fichiers .ry
heroku create --buildpack https://github.com/maxlestage/RYFORGE
git push heroku main
```

Une app existante : `heroku buildpacks:set https://github.com/maxlestage/RYFORGE`.
Depuis un téléphone, sans la CLI : mettez le buildpack dans le `app.json` de
l'application, puis utilisez un bouton « Deploy to Heroku » ou la Platform API :

```json
{ "buildpacks": [{ "url": "https://github.com/maxlestage/RYFORGE" }] }
```

### Ce qu'il faut à l'application

- **Un `rythme.toml`** (`rythme new mon_app`), dont le programme est `entry`
  (`src/main.ry` par défaut), **ou des fichiers `.ry` à la racine** : le programme est
  alors `main.ry`, `app.ry`, `server.ry`, `web.ry`, ou le seul fichier `.ry`.
- **Une application web écoute sur `PORT`, sur toutes les adresses.**
  `serve(8080 repondre)` n'écoute que sur 127.0.0.1, que Heroku ne peut pas joindre.
  Écrivez (voir [`examples/hello-web`](examples/hello-web)) :

  ```rythme
  port = unwrap_or(env("PORT") "8080")
  serve("0.0.0.0:{port}" repondre)
  ```

- **`rythme.lock` commité** quand le projet a des dépendances : Heroku installe alors
  les versions que vous avez testées.
- Facultatif : un fichier **`.rythme-version`** (`1.2.0`) pour fixer la version de
  Rythme.

### Ce que fait le build

| Étape | Ce qui se passe |
| --- | --- |
| Détection | `rythme.toml`, `.rythme-version` ou des fichiers `.ry` à la racine ; le programme ; la version de Rythme |
| Installation de Rythme | le `rythme` prêt à l'emploi de la version demandée (`latest` par défaut), pris dans les releases qu'utilise `install.sh`, vérifié avec `SHA256SUMS`, gardé dans le cache de build |
| Résolution | `rythme install` : les paquets de `rythme.toml` (git, registre, dossiers), selon `rythme.lock` ; gardés dans le cache de build, livrés sans leur historique git |
| Vérification | `rythme check` : une erreur arrête le build avec l'explication de Rythme, au lieu d'un crash dans le dyno |
| Release | `.profile.d/ryforge.sh` (`PATH`, `RYTHME_HOME`) et la commande de lancement |

La commande de lancement, sauf si un `Procfile` en dit une autre :

| L'application | Processus |
| --- | --- |
| un projet qui appelle `serve` | `web: rythme run` |
| un fichier `.ry` qui appelle `serve` | `web: rythme main.ry` |
| un programme sans `serve` | `worker: ...` (à démarrer avec `heroku ps:scale worker=1`) |

### Réglages

| Où | Quoi |
| --- | --- |
| `.rythme-version` | la version de Rythme : `1.2.0`, `v1.2.0` ou `latest` |
| config var `RYTHME_VERSION` | la même chose ; elle l'emporte sur `.rythme-version` |
| config var `RYTHME_DOWNLOAD_URL` | un miroir des releases de Rythme (`https://...`) |
| config var `RYTHME_LANG` | la langue des messages de Rythme dans le log de build (`fr`, `es`...) |
| config var `RYFORGE_CHECK` | `0` saute `rythme check` |
| config var `REPOS_TOKEN` | un jeton GitHub qui peut lire les dépendances git privées, donné à git par un credential helper (jamais écrit dans une URL ni dans le log) |

Le build ne lit que ces config vars : `rythme install` et `rythme check` ne voient
jamais les autres secrets de l'application.

**Heroku CI** : `bin/test` lance `rythme test`. **Plusieurs buildpacks** : ceux qui
passent après RYFORGE trouvent `rythme` dans leur `PATH` (le fichier `export`).

## Le site

Écrit **uniquement en Rust** avec [Paquets](https://github.com/maxlestage/Paquets) :

- le serveur rend chaque page (anglais, français, espagnol) avec Paquets ;
- les animations (chargement, apparitions, compteurs, parallaxe, étincelles, terminal de
  déploiement…) sont un module Rust → WebAssembly qui hydrate des îlots Paquets ;
- mobile first, aucun défilement horizontal dès 320 px, `prefers-reduced-motion` respecté ;
- PWA installable (manifeste par langue, service worker, icônes) ;
- SEO : URL canoniques, `hreflang`, Open Graph, JSON-LD, sitemap, robots.

| Où | URL |
| --- | --- |
| GitHub Pages | https://maxlestage.github.io/RYFORGE/ |
| Heroku | https://ryforge-5beae275f6da.herokuapp.com/ |

## Tout depuis un téléphone

Pas besoin d'ordinateur : l'app GitHub (ou github.com dans le navigateur) suffit.

1. **Travailler sur une branche** (tout sauf `master`). Chaque push lance la **CI**
   (le buildpack : shellcheck et ses tests ; le site : format, clippy, tests, module
   WebAssembly, export statique). Si tout est vert, la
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
bin/                 le buildpack : detect, compile, release, test-compile, test
lib/                 ses modules : detector, compiler (installe Rythme), dependencies,
                     builder (rythme check), runtime, cache, configuration, logging
buildpack.toml       le buildpack pour le Buildpack Registry de Heroku
test/run.sh          les tests du buildpack
examples/hello-web/  une application web Rythme prête pour Heroku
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
test/run.sh                                        # le buildpack, avec les vraies releases
RYFORGE_TEST_RYTHME=chemin/vers/rythme test/run.sh # hors ligne, avec un rythme local
cp -r examples/hello-web /tmp/app && bin/compile /tmp/app /tmp/cache   # un build, comme sur Heroku
./heroku-build.sh                                  # serveur + module WebAssembly
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # site statique
```

Rust 1.95 ou plus récent, avec la cible `wasm32-unknown-unknown`.

---

© Maxime Nathan Lestage — RYFORGE fait partie de l'écosystème
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/).
