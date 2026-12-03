<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
El buildpack y la infraestructura de despliegue oficiales del lenguaje Rythme.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.fr.md">Français</a> · Español</p>

---

Este repositorio contiene **el buildpack** (`bin/`, `lib/`), que construye y despliega
aplicaciones Rythme en Heroku, y su **sitio de presentación** (`site/`).

## Desplegar una aplicación Rythme en Heroku

```sh
cd mi_app                       # un proyecto creado con `rythme new`, o archivos .ry
heroku create --buildpack https://github.com/maxlestage/RYFORGE
git push heroku main
```

Una app existente: `heroku buildpacks:set https://github.com/maxlestage/RYFORGE`. Desde
el móvil, sin la CLI: pon el buildpack en el `app.json` de la aplicación y usa un botón
"Deploy to Heroku" o la Platform API:

```json
{ "buildpacks": [{ "url": "https://github.com/maxlestage/RYFORGE" }] }
```

### Lo que necesita la aplicación

- **Un `rythme.toml`** (`rythme new mi_app`), cuyo programa es `entry` (`src/main.ry`
  por defecto), **o archivos `.ry` en la raíz**: el programa es entonces `main.ry`,
  `app.ry`, `server.ry`, `web.ry`, o el único archivo `.ry`.
- **Una aplicación web escucha en `PORT`, en todas las direcciones.**
  `serve(8080 responder)` solo escucha en 127.0.0.1, que Heroku no puede alcanzar.
  Escribe (ver [`examples/hello-web`](examples/hello-web)):

  ```rythme
  port = unwrap_or(env("PORT") "8080")
  serve("0.0.0.0:{port}" responder)
  ```

- **`rythme.lock` en el repositorio** cuando el proyecto tiene dependencias: Heroku
  instala así las versiones que probaste.
- Opcional: un archivo **`.rythme-version`** (`1.2.0`) para fijar la versión de Rythme.

### Lo que hace el build

| Paso | Qué pasa |
| --- | --- |
| Detección | `rythme.toml`, `.rythme-version` o archivos `.ry` en la raíz; el programa; la versión de Rythme |
| Instalación de Rythme | el `rythme` listo para usar de la versión pedida (`latest` por defecto), de las releases que usa `install.sh`, verificado con `SHA256SUMS`, guardado en la caché de build |
| Resolución | `rythme install`: los paquetes de `rythme.toml` (git, registro, carpetas), según `rythme.lock`; guardados en la caché de build, entregados sin su historial git |
| Verificación | `rythme check`: un error detiene el build con la explicación de Rythme, en lugar de un fallo en el dyno |
| Release | `.profile.d/ryforge.sh` (`PATH`, `RYTHME_HOME`) y el comando de arranque |

El comando de arranque, salvo que un `Procfile` diga otro:

| La aplicación | Proceso |
| --- | --- |
| un proyecto que llama a `serve` | `web: rythme run` |
| un archivo `.ry` que llama a `serve` | `web: rythme main.ry` |
| un programa sin `serve` | `worker: ...` (arráncalo con `heroku ps:scale worker=1`) |

### Ajustes

| Dónde | Qué |
| --- | --- |
| `.rythme-version` | la versión de Rythme: `1.2.0`, `v1.2.0` o `latest` |
| config var `RYTHME_VERSION` | lo mismo, y gana sobre `.rythme-version` |
| config var `RYTHME_DOWNLOAD_URL` | un espejo de las releases de Rythme (`https://...`) |
| config var `RYTHME_LANG` | el idioma de los mensajes de Rythme en el log de build (`fr`, `es`...) |
| config var `RYFORGE_CHECK` | `0` omite `rythme check` |
| config var `REPOS_TOKEN` | un token de GitHub que puede leer dependencias git privadas, dado a git por un credential helper (nunca escrito en una URL ni en el log) |

El build solo lee estas config vars: `rythme install` y `rythme check` nunca ven los
demás secretos de la aplicación.

**Heroku CI**: `bin/test` ejecuta `rythme test`. **Varios buildpacks**: los que se
ejecutan después de RYFORGE encuentran `rythme` en su `PATH` (el archivo `export`).

## El sitio

Escrito **solo en Rust** con [Paquets](https://github.com/maxlestage/Paquets):

- el servidor genera cada página (inglés, francés, español) con Paquets;
- las animaciones (carga, apariciones, contadores, paralaje, chispas, terminal de
  despliegue…) son un módulo Rust → WebAssembly que hidrata islas de Paquets;
- mobile first, sin desplazamiento horizontal desde 320 px, respeta
  `prefers-reduced-motion`;
- PWA instalable (manifiesto por idioma, service worker, iconos);
- SEO: URL canónicas, `hreflang`, Open Graph, JSON-LD, sitemap, robots.

| Dónde | URL |
| --- | --- |
| GitHub Pages | https://maxlestage.github.io/RYFORGE/ |
| Heroku | https://ryforge-5beae275f6da.herokuapp.com/ |

## Todo desde el móvil

No hace falta ordenador: basta con la app de GitHub (o github.com en el navegador).

1. **Trabajar en una rama** (cualquiera salvo `master`). Cada push lanza la **CI**
   (el buildpack: shellcheck y sus tests; el sitio: formato, clippy, tests, módulo
   WebAssembly, exportación estática). Si todo está en
   verde, la rama se **fusiona automáticamente en `master`** y se despliegan GitHub
   Pages y Heroku. Las ramas `wip/…` se prueban pero nunca se fusionan.
2. **GitHub Pages**, una sola vez: *Settings → Pages → Build and deployment →
   Source: GitHub Actions*.
3. **Heroku**, una sola vez: *Settings → Secrets and variables → Actions*:
   - secreto `HEROKU_API_KEY` (Heroku → Account settings → API Key → Reveal);
   - variables opcionales `HEROKU_APP_NAME` (por defecto `ryforge`) y
     `HEROKU_REGION` (`us` o `eu`).

   La app se crea si hace falta, en la stack `heroku-26` con el buildpack
   [`emk/rust`](https://elements.heroku.com/buildpacks/emk/heroku-buildpack-rust).
   Sin CLI de Heroku: el workflow usa la Platform API.
4. **Volver a desplegar a mano**: *Actions → GitHub Pages* o *Deploy to Heroku → Run
   workflow*.

## Estructura

```
bin/                 el buildpack: detect, compile, release, test-compile, test
lib/                 sus módulos: detector, compiler (instala Rythme), dependencies,
                     builder (rythme check), runtime, cache, configuration, logging
buildpack.toml       el buildpack para el Buildpack Registry de Heroku
test/run.sh          los tests del buildpack
examples/hello-web/  una aplicación web Rythme lista para Heroku
.github/workflows/   ci.yml (tests + fusión automática), pages.yml, heroku.yml
RustConfig           ajustes de emk/rust: instala Rust y lanza heroku-build.sh
heroku-build.sh      compila el servidor y el módulo WebAssembly
Procfile             web: target/release/ryforge-site
app.json             descripción de la app de Heroku (stack, buildpack)
site/
  src/i18n.rs        todos los textos, en inglés, francés y español
  src/server/        app de Paquets: rutas, páginas, PWA, exportación estática
  src/islands.rs     islas interactivas (terminal de despliegue, selector de idioma)
  src/client/        WebAssembly: hidratación y todas las animaciones
  public/            site.css, logo, imagen Open Graph, iconos PWA
  tests/             páginas, idiomas, PWA, exportación
```

## En un ordenador (opcional)

```sh
test/run.sh                                        # el buildpack, con las releases reales
RYFORGE_TEST_RYTHME=ruta/a/rythme test/run.sh      # sin red, con un rythme local
cp -r examples/hello-web /tmp/app && bin/compile /tmp/app /tmp/cache   # un build, como en Heroku
./heroku-build.sh                                  # servidor + módulo WebAssembly
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # sitio estático
```

Rust 1.95 o más reciente, con el target `wasm32-unknown-unknown`.

---

© Maxime Nathan Lestage — RYFORGE forma parte del ecosistema
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/).
