# shellcheck shell=bash
# Builder: Rythme is checked before it runs. `rythme check` finds every error that
# would stop the app (types, names, missing packages...) at build time, with the help
# Rythme gives for each one, instead of a crash in the dyno.
#
#   project   `rythme check` at the root: the program, then every file of src/ and
#             tests/
#   files     `rythme check ENTRY`: the program and the files it uses
#
# RYFORGE_CHECK=0 skips it.

# ryforge_check BUILD_DIR ENTRY
ryforge_check() {
  local build=$1 entry=$2
  if [ "${RYFORGE_CHECK:-1}" = 0 ]; then
    ryforge_info "Skipped (RYFORGE_CHECK=0)"
    return 0
  fi
  local args=()
  if [ "$(ryforge_app_kind "$build")" = files ]; then
    if [ -z "$entry" ]; then
      ryforge_info "No program to check (the Procfile says what runs)"
      return 0
    fi
    args=("$entry")
  fi
  if ! (cd "$build" && rythme check "${args[@]}" 2>&1) | ryforge_indent; then
    ryforge_fail "the Rythme program has errors" \
      "Each one is shown above, with where it is and how to fix it." \
      "Run \`rythme check\` on your computer, fix them, commit, and push again." \
      "(To deploy anyway, which is rarely a good idea: heroku config:set RYFORGE_CHECK=0)"
  fi
}
