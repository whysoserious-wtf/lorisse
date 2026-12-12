#!/bin/sh
# plugin/server/lorisse: starts the program built for this machine, beside this file.
# Written there by the build's commit job; edit this copy, never the one in plugin/.
here=$(dirname "$0")
case "$(uname -s) $(uname -m)" in
  Darwin*) program=lorisse-mac ;;
  "Linux x86_64" | "Linux amd64") program=lorisse-linux-x86_64 ;;
  "Linux aarch64" | "Linux arm64") program=lorisse-linux-arm64 ;;
  MINGW* | MSYS* | CYGWIN*) program=lorisse.exe ;;
  *) program= ;;
esac
if test -n "$program" && test -f "$here/$program"; then
  exec "$here/$program" "$@"
fi
echo "lorisse: no program here for the system $(uname -s) on the processor $(uname -m)" >&2
exit 1
