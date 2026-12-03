<p align="center"><img src="site/public/assets/logo.svg" width="96" alt="RYFORGE"></p>

<h1 align="center">RYFORGE</h1>
<p align="center"><strong>Build. Package. Deploy.</strong><br>
El buildpack y la infraestructura de despliegue oficiales del lenguaje Rythme.</p>

<p align="center"><a href="README.md">English</a> · <a href="README.fr.md">Français</a> · Español</p>

---

Este repositorio contiene el **sitio de presentación** de RYFORGE, escrito **solo en
Rust** con [Paquets](https://github.com/maxlestage/Paquets):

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
| Heroku | https://ryforge.herokuapp.com (o la URL que muestra el workflow) |

## Todo desde el móvil

No hace falta ordenador: basta con la app de GitHub (o github.com en el navegador).

1. **Trabajar en una rama** (cualquiera salvo `master`). Cada push lanza la **CI**
   (formato, clippy, tests, módulo WebAssembly, exportación estática). Si todo está en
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
./heroku-build.sh                                  # servidor + módulo WebAssembly
SITE_DIR=site PORT=3000 target/release/ryforge-site   # http://localhost:3000
cargo test --workspace
BASE_PATH=/RYFORGE cargo run --release -p ryforge-site -- export dist   # sitio estático
```

Rust 1.95 o más reciente, con el target `wasm32-unknown-unknown`.

---

© Maxime Nathan Lestage — RYFORGE forma parte del ecosistema
[Rythme](https://rythme-6d6a3aaac0c6.herokuapp.com/).
