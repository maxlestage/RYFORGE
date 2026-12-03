#!/usr/bin/env bash
# Builds the website: the server (native) and the browser bundle (WebAssembly, the
# motion of the pages). Run on Heroku by RustConfig once the emk/rust buildpack has
# installed Rust, and by hand from the repository: ./heroku-build.sh
# The Procfile starts target/release/ryforge-site.
set -euo pipefail

# Paquets and its packages are fetched from GitHub by Cargo. If one of them is ever
# private, a REPOS_TOKEN config var (a GitHub token that can read them) is handed to
# git by a credential helper; the token stays out of every URL.
if [ -z "${REPOS_TOKEN:-}" ] && [ -n "${ENV_DIR:-}" ] && [ -f "$ENV_DIR/REPOS_TOKEN" ]; then
  REPOS_TOKEN=$(<"$ENV_DIR/REPOS_TOKEN")
fi
if [ -n "${REPOS_TOKEN:-}" ]; then
  export REPOS_TOKEN CARGO_NET_GIT_FETCH_WITH_CLI=true GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0=credential.https://github.com.helper \
    GIT_CONFIG_VALUE_0='!f() { test "$1" = get && echo username=x-access-token && echo "password=$REPOS_TOKEN"; }; f'
fi

cd "$(dirname "$0")"
# On Heroku, Cargo builds into the buildpack's cache (CARGO_TARGET_DIR).
target="${CARGO_TARGET_DIR:-target}"

echo "-----> Building the server"
cargo build --release -p ryforge-site --bin ryforge-site
mkdir -p target/release
if [ "$target" != target ]; then
  cp "$target/release/ryforge-site" target/release/
fi
echo "       target/release/ryforge-site ready"

echo "-----> Building the browser bundle (WebAssembly)"
rustup target add wasm32-unknown-unknown
cargo build -p ryforge-site --lib --target wasm32-unknown-unknown --profile wasm-release

# wasm-bindgen must be the version of Cargo.lock: a prebuilt binary, or compiled if it
# cannot be downloaded.
version=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
bin="$target/wasm-bindgen-$version"
if [ ! -x "$bin/wasm-bindgen" ]; then
  mkdir -p "$bin"
  curl -sSfL "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/${version}/wasm-bindgen-${version}-x86_64-unknown-linux-musl.tar.gz" \
    | tar -xz --strip-components=1 -C "$bin" \
    || cargo install wasm-bindgen-cli --version "$version" --locked --root "$bin" --bin wasm-bindgen
  [ -x "$bin/wasm-bindgen" ] || mv "$bin/bin/wasm-bindgen" "$bin/"
fi
rm -rf site/pkg
"$bin/wasm-bindgen" --target web --no-typescript --remove-name-section --remove-producers-section \
  --out-dir site/pkg \
  "$target/wasm32-unknown-unknown/wasm-release/ryforge_site.wasm"
echo "       browser bundle ready in site/pkg"
