#!/usr/bin/env bash
# The tests look for texts like $HOME and $PATH as they are written, unexpanded:
# shellcheck disable=SC2016
# The tests of the buildpack: bin/detect, bin/compile, bin/release and bin/test run on
# small apps, as Heroku runs them (BUILD_DIR, CACHE_DIR, ENV_DIR).
#
#   test/run.sh                                 Rythme from its real releases (network)
#   RYFORGE_TEST_RYTHME=path/to/rythme test/run.sh
#                                               a local interpreter, served as a fake
#                                               release through file:// (offline)
#
# Needs bash, git, curl, tar and sha256sum, like the buildpack itself.
set -uo pipefail
shopt -s nullglob

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
# The tests must not depend on the computer they run on.
unset RYTHME_VERSION RYTHME_DOWNLOAD_URL RYTHME_LANG RYFORGE_CHECK REPOS_TOKEN RYTHME_HOME
export STACK=heroku-24 HOME=$WORK/home
mkdir -p "$HOME"

passed=0
failed=0
ok() {
  passed=$((passed + 1))
  echo "  ✓ $1"
}
ko() {
  failed=$((failed + 1))
  echo "  ✗ $1"
  # shellcheck disable=SC2001
  [ -n "${2:-}" ] && sed 's/^/      | /' <<< "$2"
}
# expect NAME OUTPUT COMMAND...: the test passes when the command succeeds; the output
# is shown when it fails.
expect() {
  local name=$1 out=$2
  shift 2
  if "$@"; then ok "$name"; else ko "$name" "$out"; fi
}
contains() { [[ $1 == *"$2"* ]]; }

# ----- Rythme: the real releases, or a fake one made from a local interpreter --------
ASSET="rythme-linux-$(case "$(uname -m)" in aarch64 | arm64) echo arm64 ;; *) echo x86_64 ;; esac).tar.gz"
if [ -n "${RYFORGE_TEST_RYTHME:-}" ]; then
  RELEASES=$WORK/releases
  REPORTED=$("$RYFORGE_TEST_RYTHME" --version)
  LOCAL_VERSION=${REPORTED##* }
  for v in latest "v$LOCAL_VERSION" v9.9.9; do
    mkdir -p "$RELEASES/$v"
    tar -czf "$RELEASES/$v/$ASSET" -C "$(dirname "$RYFORGE_TEST_RYTHME")" "$(basename "$RYFORGE_TEST_RYTHME")"
    (cd "$RELEASES/$v" && sha256sum "$ASSET" > SHA256SUMS)
  done
  export RYTHME_DOWNLOAD_URL="file://$RELEASES"
  echo "Rythme: $REPORTED (local, served from $RELEASES)"
else
  LOCAL_VERSION=""
  echo "Rythme: the real releases (network)"
fi

# new_app NAME: a new empty folder for an app.
new_app() {
  local dir=$WORK/apps/$1-$RANDOM
  mkdir -p "$dir"
  echo "$dir"
}
compile() { "$ROOT/bin/compile" "$@" 2>&1; }

# ----- bin/detect ---------------------------------------------------------------------
echo "bin/detect"
app=$(new_app hello)
cp -a "$ROOT/examples/hello-web/." "$app/"
out=$("$ROOT/bin/detect" "$app" 2>&1)
expect "a project (rythme.toml) is a Rythme app" "$out" test "$out" = Rythme
loose=$(new_app loose)
echo 'print("hi")' > "$loose/script.ry"
out=$("$ROOT/bin/detect" "$loose" 2>&1)
expect ".ry files at the root are a Rythme app" "$out" test "$out" = Rythme
empty=$(new_app empty)
echo '{}' > "$empty/package.json"
out=$("$ROOT/bin/detect" "$empty" 2>&1)
status=$?
expect "another app is not" "$out" test "$status" -eq 1

# ----- bin/compile: the example web app -------------------------------------------------
echo "bin/compile (examples/hello-web)"
cache=$WORK/cache-hello
env_dir=$(new_app env)
if [ -n "$LOCAL_VERSION" ]; then echo "$LOCAL_VERSION" > "$app/.rythme-version"; fi
out=$(compile "$app" "$cache" "$env_dir")
status=$?
expect "the build succeeds" "$out" test "$status" -eq 0
expect "the log says what was found" "$out" contains "$out" "Project: hello_web 0.1.0"
expect "the interpreter is checked" "$out" contains "$out" "Checksum verified (SHA-256)"
expect "the interpreter is in the slug" "$out" test -x "$app/.ryforge/bin/rythme"
expect "the program is checked" "$out" contains "$out" "src/main.ry: no problems found"
expect "the launch command is web: rythme run" "$(cat "$app/.ryforge/process" 2> /dev/null)" \
  test "$(cat "$app/.ryforge/process" 2> /dev/null)" = "web: rythme run"
expect "no warning about PORT" "$out" bash -c '! grep -q PORT <<< "$1"' _ "$out"
profile=$(cat "$app/.profile.d/ryforge.sh" 2> /dev/null)
expect ".profile.d puts rythme in PATH" "$profile" contains "$profile" 'PATH="$HOME/.ryforge/bin:$PATH"'
expect ".profile.d sets RYTHME_HOME" "$profile" contains "$profile" 'RYTHME_HOME="$HOME/.rythme"'
release=$("$ROOT/bin/release" "$app")
expect "bin/release gives the default process" "$release" \
  test "$release" = $'---\ndefault_process_types:\n  web: rythme run'
out=$(compile "$app" "$cache" "$env_dir")
expect "the next build uses the cached interpreter" "$out" contains "$out" "Using the cached $ASSET"

# The slug moves to /app on Heroku: it must run from another folder, with only what
# .profile.d gives.
moved=$WORK/moved-app
cp -a "$app" "$moved"
out=$(cd "$moved" && env -i HOME="$moved" PATH=/usr/bin:/bin bash -c 'source .profile.d/ryforge.sh && rythme check' 2>&1)
expect "the slug runs from another folder" "$out" contains "$out" "no problems found"

# The web app answers on PORT, on every address.
port=$((20000 + RANDOM % 20000))
(cd "$moved" && env -i HOME="$moved" PATH=/usr/bin:/bin PORT=$port bash -c 'source .profile.d/ryforge.sh && exec timeout 10 rythme run' > /dev/null 2>&1 &)
page=""
for _ in $(seq 1 50); do
  page=$(curl -fsS "http://127.0.0.1:$port/hello?name=Heroku" 2> /dev/null) && break
  sleep 0.2
done
expect "the app answers on PORT" "$page" test "$page" = "Hello, Heroku!"

# ----- bin/test (Heroku CI) -------------------------------------------------------------
echo "bin/test"
out=$("$ROOT/bin/test" "$app" "$env_dir" 2>&1)
status=$?
expect "the tests of the app pass" "$out" test "$status" -eq 0
expect "the tests are run" "$out" contains "$out" "3 passed, 0 failed"

# ----- the interpreter: versions, checksums, cache --------------------------------------
echo "the interpreter"
bad=$(new_app version)
cp -a "$ROOT/examples/hello-web/." "$bad/"
echo "1.two" > "$bad/.rythme-version"
out=$(compile "$bad" "$WORK/cache-version" "$env_dir")
status=$?
expect "a version that is not one stops the build" "$out" test "$status" -ne 0
expect "and says why" "$out" contains "$out" "is not a version of Rythme"
echo "latest" > "$bad/.rythme-version"
echo "v$LOCAL_VERSION" > "$env_dir/RYTHME_VERSION"
[ -n "$LOCAL_VERSION" ] || echo "latest" > "$env_dir/RYTHME_VERSION"
out=$(compile "$bad" "$WORK/cache-version" "$env_dir")
expect "the RYTHME_VERSION config var wins over .rythme-version" "$out" contains "$out" "(the RYTHME_VERSION config var)"
rm "$env_dir/RYTHME_VERSION"

if [ -n "${RYFORGE_TEST_RYTHME:-}" ]; then
  wrong=$(new_app wrong)
  cp -a "$ROOT/examples/hello-web/." "$wrong/"
  echo "9.9.9" > "$wrong/.rythme-version"
  out=$(compile "$wrong" "$WORK/cache-wrong" "$env_dir")
  status=$?
  expect "a release that is not the version asked for is refused" "$out" test "$status" -ne 0
  expect "and says so" "$out" contains "$out" "Rythme v9.9.9 was asked for"

  # A damaged download: the checksum does not match.
  tampered=$WORK/tampered
  cp -a "$RELEASES" "$tampered"
  printf 'garbage' >> "$tampered/latest/$ASSET"
  damaged=$(new_app damaged)
  cp -a "$ROOT/examples/hello-web/." "$damaged/"
  rm -f "$damaged/.rythme-version"
  out=$(RYTHME_DOWNLOAD_URL="file://$tampered" compile "$damaged" "$WORK/cache-damaged" "$env_dir")
  status=$?
  expect "a damaged download stops the build" "$out" test "$status" -ne 0
  expect "and says the checksum is wrong" "$out" contains "$out" "SHA-256 checksum of $ASSET is wrong"
  expect "and installs nothing" "$out" test ! -e "$damaged/.ryforge/bin/rythme"

  # The releases cannot be reached: the cached interpreter is used.
  out=$(RYTHME_DOWNLOAD_URL="file://$WORK/nowhere" compile "$app" "$cache" "$env_dir")
  status=$?
  expect "without the releases, the cached interpreter is used" "$out" test "$status" -eq 0
  expect "with a warning" "$out" contains "$out" "kept by the last build is used instead"
fi

# ----- programs: files without rythme.toml, errors, workers, Procfile --------------------
echo "programs"
worker=$(new_app worker)
printf 'fn twice(x) = x * 2\nprint(twice(21))\n' > "$worker/main.ry"
out=$(compile "$worker" "$WORK/cache-worker" "$env_dir")
status=$?
expect "a main.ry without rythme.toml builds" "$out" test "$status" -eq 0
expect "a program without serve is a worker" "$(cat "$worker/.ryforge/process" 2> /dev/null)" \
  test "$(cat "$worker/.ryforge/process" 2> /dev/null)" = "worker: rythme main.ry"
expect "and the log says how to start it" "$out" contains "$out" "heroku ps:scale worker=1"

broken=$(new_app broken)
printf 'x = 1 +\nprint(x)\n' > "$broken/main.ry"
out=$(compile "$broken" "$WORK/cache-broken" "$env_dir")
status=$?
expect "a program with errors stops the build" "$out" test "$status" -ne 0
expect "with the error of Rythme" "$out" contains "$out" "error[E"
expect "and what to do" "$out" contains "$out" "the Rythme program has errors"
echo 0 > "$env_dir/RYFORGE_CHECK"
out=$(compile "$broken" "$WORK/cache-broken" "$env_dir")
status=$?
expect "RYFORGE_CHECK=0 skips the check" "$out" test "$status" -eq 0
rm "$env_dir/RYFORGE_CHECK"

local_only=$(new_app localhost)
printf 'fn answer(request) = "hi"\nprint(serve(8080 answer))\n' > "$local_only/server.ry"
out=$(compile "$local_only" "$WORK/cache-localhost" "$env_dir")
expect "serve without PORT gets a warning" "$out" contains "$out" "never reads the PORT variable"
expect "a program with serve is web" "$(cat "$local_only/.ryforge/process" 2> /dev/null)" \
  test "$(cat "$local_only/.ryforge/process" 2> /dev/null)" = "web: rythme server.ry"

several=$(new_app several)
printf 'print(1)\n' > "$several/one.ry"
printf 'print(2)\n' > "$several/two.ry"
out=$(compile "$several" "$WORK/cache-several" "$env_dir")
status=$?
expect "several .ry files without a main one stop the build" "$out" test "$status" -ne 0
expect "and say how to choose" "$out" contains "$out" "Name it main.ry, or add a Procfile"
printf 'web: rythme one.ry\n' > "$several/Procfile"
out=$(compile "$several" "$WORK/cache-several" "$env_dir")
status=$?
expect "with a Procfile, they build" "$out" test "$status" -eq 0
release=$("$ROOT/bin/release" "$several")
expect "and bin/release adds no process" "$release" test "$release" = "---"

# ----- dependencies ----------------------------------------------------------------------
echo "dependencies"
lib=$WORK/mathlib
mkdir -p "$lib/src"
printf 'name = "mathlib"\nversion = "1.0.0"\n' > "$lib/rythme.toml"
printf 'fn square(x) = x * x\n' > "$lib/src/numbers.ry"
(cd "$lib" && git init -q && git add -A && git -c user.email=t@t -c user.name=t commit -qm v1 && git tag v1.0.0)
dep=$(new_app dep)
mkdir -p "$dep/src"
printf 'name = "uses_mathlib"\nversion = "0.1.0"\n\n[dependencies]\nmathlib = { git = "%s", tag = "v1.0.0" }\n' "$lib" > "$dep/rythme.toml"
printf 'use mathlib/numbers\nprint(numbers.square(7))\n' > "$dep/src/main.ry"
out=$(compile "$dep" "$WORK/cache-dep" "$env_dir")
status=$?
expect "a git dependency is installed" "$out" test "$status" -eq 0
expect "with a warning when rythme.lock is missing" "$out" contains "$out" "rythme.lock is not in the app"
expect "the package is in the slug" "$out" test -n "$(find "$dep/.rythme/packages" -name numbers.ry 2> /dev/null)"
expect "without its git history" "$out" test -z "$(find "$dep/.rythme" -name .git 2> /dev/null)"
expect "which stays in the cache" "$out" test -n "$(find "$WORK/cache-dep/ryforge/home" -name .git 2> /dev/null)"
out=$(compile "$dep" "$WORK/cache-dep" "$env_dir")
expect "the next build takes it from the cache" "$out" contains "$out" "already there"
moved=$WORK/moved-dep
cp -a "$dep" "$moved"
out=$(cd "$moved" && env -i HOME="$moved" PATH=/usr/bin:/bin bash -c 'source .profile.d/ryforge.sh && rythme run' 2>&1)
expect "the slug runs with its packages from another folder" "$out" test "$out" = 49

missing=$(new_app missing)
printf 'name = "missing"\nversion = "0.1.0"\n\n[dependencies]\nnope = { git = "%s/nowhere", tag = "v1.0.0" }\n' "$WORK" > "$missing/rythme.toml"
mkdir -p "$missing/src"
printf 'print(1)\n' > "$missing/src/main.ry"
out=$(compile "$missing" "$WORK/cache-missing" "$env_dir")
status=$?
expect "a dependency that cannot be found stops the build" "$out" test "$status" -ne 0
expect "and says what to do" "$out" contains "$out" "the dependencies could not be installed"

# ----- config vars: only the ones RYFORGE reads ------------------------------------------
echo "config vars"
echo "s3cr3t" > "$env_dir/DATABASE_URL"
echo 1 > "$env_dir/RYFORGE_CHECK"
out=$(bash -c 'source "$1/lib/logging.sh" && source "$1/lib/configuration.sh" && ryforge_read_env "$2" &&
  echo "db=${DATABASE_URL:-unset} check=${RYFORGE_CHECK:-unset}"' _ "$ROOT" "$env_dir")
expect "only the config vars RYFORGE needs are read" "$out" test "$out" = "db=unset check=1"
rm "$env_dir/RYFORGE_CHECK"
rm "$env_dir/DATABASE_URL"

rm -f "$ROOT/export"
echo
echo "$passed passed, $failed failed"
[ "$failed" -eq 0 ]
