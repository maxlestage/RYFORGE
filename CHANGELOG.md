# Changelog

Every change of RYFORGE worth knowing, newest first. Versions follow
[semantic versioning](https://semver.org); the buildpack can be pinned to one with
`https://github.com/maxlestage/RYFORGE#vX.Y.Z` once it is tagged.

## [Unreleased]

### Added

- **The Heroku buildpack of Rythme** (the classic buildpack API): `bin/detect`,
  `bin/compile`, `bin/release`, and `bin/test-compile` and `bin/test` for Heroku CI.
  - Detects a project (`rythme.toml`), a `.rythme-version` file or `.ry` files at the
    root, the program (`entry`, or `main.ry`, `app.ry`, `server.ry`, `web.ry`, or the
    only `.ry` file) and the version of Rythme.
  - Installs the ready-made `rythme` of that version (`latest` by default), checked
    against the `SHA256SUMS` of the release, refused when it is not the version asked
    for, and cached under its checksum: the next build downloads only `SHA256SUMS`,
    and falls back on the cached interpreter when the releases cannot be reached.
  - Installs the packages of `rythme.toml` with `rythme install` (following
    `rythme.lock`), caches them with their git history and ships them without it;
    private GitHub dependencies with the `REPOS_TOKEN` config var.
  - Runs `rythme check`: an error stops the build with Rythme's own explanation.
  - Writes `.profile.d/ryforge.sh` (`PATH`, `RYTHME_HOME`) and the launch command:
    `web` for a program that calls `serve`, `worker` otherwise; a `Procfile` wins.
  - Warns when a web app never reads `PORT`, with the two lines to write.
  - Reads only its own config vars (`RYTHME_VERSION`, `RYTHME_DOWNLOAD_URL`,
    `RYTHME_LANG`, `RYFORGE_CHECK`, `REPOS_TOKEN`); clears its cache when the stack
    changes; gives later buildpacks `rythme` through `export`.
- `buildpack.toml`, for the Heroku Buildpack Registry.
- `examples/hello-web`, a Rythme web app ready for Heroku, with its tests.
- `test/run.sh`, the tests of the buildpack (offline with `RYFORGE_TEST_RYTHME`), run
  by CI with shellcheck.
- The presentation website (`site/`), in English, French and Spanish.
