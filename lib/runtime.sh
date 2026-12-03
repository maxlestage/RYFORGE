# shellcheck shell=bash
# Runtime: what the dyno needs to start the app the way Heroku expects.
#
#   BUILD_DIR/.ryforge/bin/rythme     the interpreter (lib/compiler.sh)
#   BUILD_DIR/.rythme/                RYTHME_HOME: the packages (lib/dependencies.sh)
#   BUILD_DIR/.profile.d/ryforge.sh   sourced by the dyno before every process: PATH
#                                     and RYTHME_HOME
#   BUILD_DIR/.ryforge/process        the launch command found, read by bin/release
#   BP_DIR/export                     the same environment, for the buildpacks that
#                                     run after this one
#
# Heroku gives a web process its port in PORT and sends SIGTERM before stopping it.
# Rythme's `serve` listens on 127.0.0.1 when given a bare number: on Heroku, the app
# must listen on "0.0.0.0:{PORT}", which the build log says when it does not.

# ryforge_write_runtime BUILD_DIR BP_DIR
ryforge_write_runtime() {
  local build=$1 bp=$2
  mkdir -p "$build/.profile.d"
  cat > "$build/.profile.d/ryforge.sh" <<'EOF'
# Written by RYFORGE, the buildpack of Rythme: the interpreter and the packages of the app.
export PATH="$HOME/.ryforge/bin:$PATH"
export RYTHME_HOME="$HOME/.rythme"
EOF
  cat > "$bp/export" <<EOF
export PATH="$build/.ryforge/bin:\$PATH"
export RYTHME_HOME="$build/.rythme"
EOF
}

# ryforge_process BUILD_DIR ENTRY: finds the launch command and writes it for
# bin/release. A Procfile, when there is one, wins over it.
ryforge_process() {
  local build=$1 entry=$2 type command
  mkdir -p "$build/.ryforge"
  rm -f "$build/.ryforge/process"

  if [ -z "$entry" ]; then
    if [ -f "$build/Procfile" ]; then
      ryforge_info "Procfile found: it says how the app starts"
      return 0
    fi
    ryforge_fail "RYFORGE cannot tell which .ry file is the program" \
      "Name it main.ry, or add a Procfile that says how to start the app, like:" \
      "  web: rythme server.ry"
  fi
  if [ ! -f "$build/$entry" ]; then
    ryforge_fail "the program $entry is not in the app" \
      "rythme.toml names it in \`entry\` (src/main.ry when it does not): add the file, or fix \`entry\`."
  fi

  command=$(ryforge_command "$build" "$entry")
  if ryforge_is_web "$build"; then
    type=web
  else
    type=worker
  fi
  echo "$type: $command" > "$build/.ryforge/process"

  if [ -f "$build/Procfile" ]; then
    ryforge_info "Procfile found: it says how the app starts (RYFORGE would have used \`$type: $command\`)"
    return 0
  fi
  ryforge_info "Launch command detected: $type: $command"
  if [ "$type" = worker ]; then
    ryforge_info "The program does not call \`serve\`: it runs as a worker, without a web address." \
      "Start it with: heroku ps:scale worker=1"
  fi
}

# ryforge_check_port BUILD_DIR: a web app that never reads PORT cannot be reached.
ryforge_check_port() {
  local build=$1
  if ryforge_is_web "$build" && ! ryforge_reads_port "$build"; then
    ryforge_warn "the app calls \`serve\` but never reads the PORT variable" \
      "Heroku says on which port to listen in PORT, and only reaches an app that listens" \
      "on every address (0.0.0.0), not only on 127.0.0.1. Start the server like this:" \
      "" \
      "    port = unwrap_or(env(\"PORT\") \"8080\")" \
      "    serve(\"0.0.0.0:{port}\" answer)" \
      "" \
      "Otherwise Heroku stops the app after 60 seconds (error R10, boot timeout)."
  fi
}
