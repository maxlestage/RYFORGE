# shellcheck shell=bash
# Dependencies: the packages of a project (rythme.toml), installed by Rythme itself.
#
# `rythme install` downloads each dependency (git, the registry, a folder) and those it
# uses, and follows rythme.lock when it is there: the same commits and versions as on
# the developer's computer. The packages go to BUILD_DIR/.rythme (RYTHME_HOME), which
# becomes /app/.rythme in the dyno; .profile.d/ryforge.sh points RYTHME_HOME there.

# ryforge_install_dependencies BUILD_DIR CACHE_DIR
ryforge_install_dependencies() {
  local build=$1 cache=$2 home=$1/.rythme
  export RYTHME_HOME=$home

  if [ "$(ryforge_app_kind "$build")" != project ]; then
    ryforge_info "No rythme.toml: no packages to install"
    return 0
  fi
  if ! ryforge_has_dependencies "$build"; then
    ryforge_info "rythme.toml lists no dependencies"
    return 0
  fi
  if [ ! -f "$build/rythme.lock" ]; then
    ryforge_warn "rythme.lock is not in the app" \
      "The newest versions allowed by rythme.toml are installed, which may not be the ones you tested." \
      "Run \`rythme install\` on your computer and commit rythme.lock."
  fi
  command -v git > /dev/null || ryforge_info "git is not installed: only packages from the registry or a folder can be installed"

  ryforge_git_credentials
  ryforge_cache_restore_home "$cache" "$home"

  # bin/compile sets pipefail: the pipe fails when `rythme install` does.
  if ! (cd "$build" && rythme install 2>&1) | ryforge_indent; then
    if [ -n "${REPOS_TOKEN:-}" ]; then
      ryforge_fail "the dependencies could not be installed" \
        "Rythme says why above. Fix rythme.toml (or rythme.lock), commit, and push again."
    else
      ryforge_fail "the dependencies could not be installed" \
        "Rythme says why above. Fix rythme.toml (or rythme.lock), commit, and push again." \
        "For a private GitHub repository, set a token that can read it:" \
        "  heroku config:set REPOS_TOKEN=..."
    fi
  fi

  ryforge_cache_save_home "$cache" "$home"
  # The dyno runs the packages, it does not update them: their git history stays in
  # the cache only.
  find "$home" -name .git -prune -exec rm -rf {} +
  rm -f "$home/credentials.toml"
}
