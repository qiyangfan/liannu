#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  printf 'Usage: bash java/publish-native-artifacts.sh <native-artifact-root>\n' >&2
  exit 2
fi

native_root=$(cd "$1" && pwd)

for platform in macos-aarch64 macos-x86_64 linux-aarch64 linux-x86_64 windows-x86_64; do
  case "$platform" in
    macos-*) library=libliannu_c.dylib ;;
    linux-*) library=libliannu_c.so ;;
    windows-*) library=liannu_c.dll ;;
  esac
  library_path="$native_root/java-native-$platform/$library"
  if [[ ! -f "$library_path" ]]; then
    printf 'Missing native library: %s\n' "$library_path" >&2
    exit 1
  fi
done

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
mvn -f "$repo_root/java/native/pom.xml" -Prelease deploy \
  -Dnative.library.root="$native_root"
