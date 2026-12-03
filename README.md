<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
The official buildpack and deployment infrastructure of the Rythme language.</p>

<p align="center">English · <a href="README.fr.md">Français</a> · <a href="README.es.md">Español</a></p>

---

This repository holds **the buildpack** (`bin/`, `lib/`), which builds and deploys Rythme
apps on Heroku, and its **presentation website** (`site/`).

## Deploy a Rythme app on Heroku

```sh
cd my_app                       # a project from `rythme new`, or .ry files
heroku create --buildpack https://github.com/maxlestage/RYFORGE
git push heroku main
```

An existing app: `heroku buildpacks:set https://github.com/maxlestage/RYFORGE`. From a
phone, without the CLI: put the buildpack in the `app.json` of the app, then use a
"Deploy to Heroku" button or the Platform API:

```json
{ "buildpacks": [{ "url": "https://github.com/maxlestage/RYFORGE" }] }
```

### What the app needs

- **A `rythme.toml`** (`rythme new my_app`), whose program is `entry` (`src/main.ry` by
  default), **or `.ry` files at the root**: the program is then `main.ry`, `app.ry`,
  `server.ry`, `web.ry`, or the only `.ry` file.
- **A web app listens on `PORT`, on every address.** `serve(8080 answer)` listens on
  127.0.0.1 only, which Heroku cannot reach. Write
  (see [`examples/hello-web`](examples/hello-web)):

  ```rythme
  port = unwrap_or(env("PORT") "8080")
  serve("0.0.0.0:{port}" answer)
  ```

- **`rythme.lock` committed** when the project has dependencies, so that Heroku installs
  the versions you tested.
- Optional: a **`.rythme-version`** file (`1.2.0`) to pin the version of Rythme.

### What the build does

| Step | What happens |
| --- | --- |
| Detect | `rythme.toml`, `.rythme-version` or `.ry` files at the root; the program; the version of Rythme |
| Install Rythme | the ready-made `rythme` of the version asked for (`latest` by default), from the releases that `install.sh` uses, checked against `SHA256SUMS`, kept in the build cache |
| Resolve | `rythme install`: the packages of `rythme.toml` (git, registry, folders), following `rythme.lock`; kept in the build cache, shipped without their git history |
| Check | `rythme check`: an error stops the build with Rythme's explanation, instead of a crash in the dyno |
| Release | `.profile.d/ryforge.sh` (`PATH`, `RYTHME_HOME`) and the launch command |

The launch command, unless a `Procfile` says otherwise:

| The app | Process |
| --- | --- |
| a project that calls `serve` | `web: rythme run` |
| a `.ry` file that calls `serve` | `web: rythme main.ry` |
| a program without `serve` | `worker: ...` (start it with `heroku ps:scale worker=1`) |

### Settings

| Where | What |
| --- | --- |
| `.rythme-version` | the version of Rythme: `1.2.0`, `v1.2.0` or `latest` |
| config var `RYTHME_VERSION` | the same, and it wins over `.rythme-version` |
| config var `RYTHME_DOWNLOAD_URL` | a mirror of the releases of Rythme (`https://...`) |
| config var `RYTHME_LANG` | the language of Rythme's messages in the build log (`fr`, `es`...) |
| config var `RYFORGE_CHECK` | `0` skips `rythme check` |
| config var `REPOS_TOKEN` | a GitHub token that can read private git dependencies, given to git by a credential helper (never written in a URL or the log) |

The build reads only these config vars: `rythme install` and `rythme check` never see the
other secrets of the app.

**Heroku CI**: `bin/test` runs `rythme test`. **Several buildpacks**: the ones that run
after RYFORGE find `rythme` in their `PATH` (the `export` file).

## The website

Written **in Rust only** with [Paquets](https://github.com/maxlestage/Paquets):

- the server renders every page (English, French, Spanish) with Paquets;
- the motion (loader, reveals, counters, parallax, sparks, the deploy terminal…) is a
  Rust → WebAssembly bundle hydrating Paquets islands;
- mobile first, no horizontal scroll from 320 px up, `prefers-reduced-motion` respected;
- installable PWA (manifest per language, service worker, icons);
- SEO: canonical URLs, `hreflang`, Open Graph, JSON-LD, sitemap, robots.

| Where | URL |
| --- | --- |
| GitHub Pages | https://maxlestage.github.io/RYFORGE/ |
| Heroku | https://ryforge-5beae275f6da.herokuapp.com/ |

## Everything from a phone

No computer needed: the GitHub app (or github.com in a mobile browser) is enough.

1. **Work on a branch** (anything but `master`). Every push runs **CI** (the buildpack:
   shellcheck and its tests; the website: format, clippy, tests, WebAssembly bundle,
   static export). When it is green, the branch is **merged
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
bin/                 the buildpack: detect, compile, release, test-compile, test
lib/                 its modules: detector, compiler (installs Rythme), dependencies,
                     builder (rythme check), runtime, cache, configuration, logging
buildpack.toml       the buildpack for the Heroku Buildpack Registry
test/run.sh          the tests of the buildpack
examples/hello-web/  a Rythme web app, ready for Heroku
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
test/run.sh                                        # the buildpack, with the real releases
RYFORGE_TEST_RYTHME=path/to/rythme test/run.sh     # offline, with a local rythme
cp -r examples/hello-web /tmp/app && bin/compile /tmp/app /tmp/cache   # one build, as on Heroku
./heroku-build.sh                                  # server + WebAssembly bundle
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # static site
```

Rust 1.95 or newer, with the `wasm32-unknown-unknown` target.

---

© Maxime Nathan Lestage — RYFORGE is part of the
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/) ecosystem.
