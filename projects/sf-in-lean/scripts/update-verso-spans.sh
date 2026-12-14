#!/usr/bin/env bash
set -euo pipefail

project_root="$(cd "$(dirname "$0")/.." && pwd)"
upstream_root="$project_root/upstream"
# The book's Lake package is the upstream root itself.
book_root="$upstream_root"
# The extractor is shared with the other Verso book projects. It depends only
# on Verso.Doc.Concrete and accepts the source root and file list as arguments.
extractor="$project_root/../fp-lean/tools/VersoSpans.lean"
output="$project_root/verso-spans.json"
temporary="$project_root/.verso-spans.json.tmp"

verso_revision="$(python3 -c '
import json, sys
with open(sys.argv[1], encoding="utf-8") as handle:
    manifest = json.load(handle)
packages = manifest.get("packages", manifest) if isinstance(manifest, dict) else manifest
for package in packages:
    if package.get("name") == "verso":
        print(package["rev"])
        break
else:
    raise SystemExit("verso is absent from lake-manifest.json")
' "$book_root/lake-manifest.json")"

# Volume roots, the shared credits section, and every chapter. Only regular
# files that hold a `#doc` are Verso documents: `-type f` drops the
# `HL/Slang.lean` symlink (the same file as `TS/Slang.lean`), and the `#doc`
# test drops the plain Lean modules (`LF/Scratch.lean`, `TS/StlcCommon.lean`, …).
sources=()
while IFS= read -r source; do
  if grep -q '^#doc ' "$source"; then
    sources+=("${source#"$upstream_root/"}")
  fi
done < <(
  {
    for root in Credits LF HL TS; do
      printf '%s\n' "$upstream_root/$root.lean"
    done
    find "$upstream_root/LF" "$upstream_root/HL" "$upstream_root/TS" \
      -maxdepth 1 -type f -name '*.lean'
  } | LC_ALL=C sort
)

cleanup() {
  rm -f "$temporary"
}
trap cleanup EXIT

(
  cd "$book_root"
  lake build Verso
  lake env lean --run "$extractor" \
    "$temporary" \
    "$verso_revision" \
    upstream/lake-manifest.json \
    "$upstream_root" \
    upstream \
    "${sources[@]}"
)

mv "$temporary" "$output"
trap - EXIT
echo "Wrote $output (${#sources[@]} Lean source files, Verso $verso_revision)"
