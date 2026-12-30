#!/usr/bin/env bash

set -euo pipefail

# 사용법: stage-pages.sh <artifacts-dir> <site-dir> <landing-dir> [<fingerprints-dir>]
#
# <artifacts-dir>에 내려받은 dist-* 산출물을 마지막으로 배포된 <site-dir>
# 트리 위에 덮어씁니다. 산출물이 없는 프로젝트는 이전 배포분을 그대로
# 보존합니다 — 빌드가 실패했거나, 지문이 같아 plan 잡이 빌드를 건너뛴 경우
# 둘 다 여기에 해당합니다.
#
# <fingerprints-dir>가 주어지면(plan-rebuilds.sh가 적어 둔 <artifact> 파일들),
# 실제로 덮어쓴 산출물의 지문만 <site-dir>/build-fingerprints/<artifact>에
# 기록합니다. 다음 실행의 plan 잡은 이 기록과 현재 지문을 비교해 빌드를
# 건너뛸지 정하므로, 지문은 반드시 그 산출물이 트리에 들어간 뒤에만 기록해야
# 합니다. 기록이 트리와 함께 캐시·배포되므로 둘이 어긋날 일이 없습니다.
#
# 각 overlay_* 호출은 자신이 쓰는 최상위 디렉터리 이름을 known_dirs에
# 등록합니다(산출물이 없어 이전 배포분을 보존만 하는 경우도 등록합니다 —
# 여전히 유효한 프로젝트이기 때문입니다). 모든 overlay_* 호출이 끝나면
# known_dirs와 고정 항목(index.html 등)에 없는 최상위 디렉터리를 지웁니다.
# 그래서 프로젝트를 저장소에서 뺄 때 이 파일의 overlay_* 호출 한 줄만
# 지우면(어차피 해야 하는 일입니다) 지난 배포분도 다음 실행에서 자동으로
# 지워집니다 — 별도의 삭제 단계를 덧붙일 필요가 없습니다.

if [ "$#" -lt 3 ] || [ "$#" -gt 4 ]; then
  echo "usage: $0 <artifacts-dir> <site-dir> <landing-dir> [<fingerprints-dir>]" >&2
  exit 2
fi

artifacts_dir=$1
site_dir=$2
landing_dir=$3
fingerprints_dir=${4:-}
known_dirs=()

fail() {
  echo "error: $1" >&2
  exit 1
}

warn_preserved() {
  echo "warning: preserving published $1; $2 is unavailable" >&2
}

record_fingerprint() {
  artifact_name=$1
  if [ -z "$fingerprints_dir" ]; then
    return
  fi
  if [ ! -f "$fingerprints_dir/$artifact_name" ]; then
    echo "warning: no fingerprint for $artifact_name; it will be rebuilt next run" >&2
    return
  fi
  mkdir -p "$site_dir/build-fingerprints"
  cp "$fingerprints_dir/$artifact_name" "$site_dir/build-fingerprints/$artifact_name"
}

overlay_site() {
  artifact_name=$1
  source_name=$2
  destination_name=$3
  source_path="$artifacts_dir/$artifact_name/$source_name"
  known_dirs+=("$destination_name")

  if [ ! -d "$source_path" ]; then
    warn_preserved "$destination_name" "$artifact_name"
    return
  fi

  rm -rf "${site_dir:?}/${destination_name:?}"
  cp -R "$source_path" "$site_dir/$destination_name"
  record_fingerprint "$artifact_name"
}

overlay_pypy() {
  artifact_path="$artifacts_dir/dist-pypy"
  known_dirs+=("pypy" "rpython")
  if [ ! -d "$artifact_path/site" ] || [ ! -d "$artifact_path/rpython-site" ]; then
    warn_preserved "pypy and rpython" "dist-pypy"
    return
  fi

  rm -rf "$site_dir/pypy" "$site_dir/rpython"
  cp -R "$artifact_path/site" "$site_dir/pypy"
  cp -R "$artifact_path/rpython-site" "$site_dir/rpython"
  record_fingerprint "dist-pypy"
}

overlay_download() {
  artifact_name=$1
  file_name=$2
  destination_name=${3:-napkin}
  source_path="$artifacts_dir/$artifact_name/$file_name"
  known_dirs+=("$destination_name")

  if [ ! -f "$source_path" ]; then
    warn_preserved "$destination_name/$file_name" "$artifact_name"
    return
  fi

  mkdir -p "$site_dir/$destination_name"
  cp "$source_path" "$site_dir/$destination_name/$file_name"
  record_fingerprint "$artifact_name"
}

# known_dirs에 등록되지 않은 최상위 디렉터리를 지웁니다 — 어떤 overlay_*
# 호출도 더 이상 가리키지 않는, 제거된 프로젝트의 지난 배포분입니다.
# index.html/favicon.svg/build-fingerprints는 이 함수들이 아니라 스크립트
# 자신이 직접 관리하는 고정 항목이라 known_dirs가 아닌 별도의 허용 목록으로
# 지킵니다. 숨김 파일(dotfiles)은 건드리지 않습니다.
prune_orphaned_site_entries() {
  fixed_entries=(index.html favicon.svg build-fingerprints)
  for entry_path in "$site_dir"/*; do
    [ -e "$entry_path" ] || continue
    entry_name=$(basename "$entry_path")
    for keep in "${known_dirs[@]}" "${fixed_entries[@]}"; do
      if [ "$entry_name" = "$keep" ]; then
        continue 2
      fi
    done
    echo "notice: removing orphaned site entry $entry_name; no overlay_* call produces it anymore" >&2
    rm -rf "$entry_path"
  done
}

test -s "$site_dir/index.html" || \
  fail "published Pages baseline is missing index.html"
test -s "$landing_dir/index.html" || fail "landing page is missing index.html"
test -s "$landing_dir/favicon.svg" || fail "landing page is missing favicon.svg"

overlay_site "dist-putting-the-you-in-cpu" "site" "putting-the-you-in-cpu"

overlay_site "dist-thebeambook" "site" "theBeamBook"
overlay_pypy
overlay_site "dist-fp-lean" "site" "fp-lean"
overlay_site "dist-tpil" "site" "tpil"
overlay_site "dist-mil" "site" "mil"
overlay_site "dist-peps" "site" "peps"
overlay_site "dist-napkin-html" "site" "napkin"
overlay_download "dist-napkin-pdf" "Napkin-ko.pdf"
overlay_download "dist-napkin-epub" "Napkin-ko.epub"
overlay_download "dist-chisel-book-pdf" "Digital-Design-with-Chisel-ko.pdf" "chisel-book"
overlay_download "dist-hott-pdf" "HoTT-ko.pdf" "hott"
overlay_download "dist-jeffe-algorithms-pdf" "Algorithms-ko.pdf" "jeffe-algorithms"
overlay_site "dist-cpython-devguide" "site" "cpython-devguide"
overlay_site "dist-rust-forge" "site" "rust-forge"
overlay_site "dist-webassembly-component-docs" "site" "webassembly-component-docs"
overlay_site "dist-rustc-dev-guide" "site" "rustc-dev-guide"
overlay_site "dist-furiosa-opt" "site" "furiosa-opt"
overlay_site "dist-learn-fpga" "site" "learn-fpga"
overlay_site "dist-zero-to-nix" "site" "zero-to-nix"
overlay_site "dist-sf-in-lean" "site" "sf-in-lean"
overlay_site "dist-nix-dev" "site" "nix-dev"
overlay_site "dist-nix-pills" "site" "nix-pills"
overlay_site "dist-raytracing" "site" "raytracing"
overlay_site "dist-cp-algorithms" "site" "cp-algorithms"
overlay_site "dist-rust-api-guidelines" "site" "rust-api-guidelines"
overlay_site "dist-write-you-a-haskell" "site" "write-you-a-haskell"
overlay_site "dist-stephendiehl" "site" "stephendiehl"
overlay_site "dist-technicalpm" "site" "technicalpm"
overlay_site "dist-chip8-book" "site" "chip8-book"
overlay_site "dist-perf-ninja" "site" "perf-ninja"
overlay_site "dist-ila" "site" "ila"
overlay_site "dist-principles-finance" "site" "principles-finance"
overlay_site "dist-loss-data-analytics" "site" "loss-data-analytics"
overlay_site "dist-algorithmica" "site" "algorithmica"
overlay_site "dist-aqueous" "site" "aqueous"
overlay_site "dist-learninpublic" "site" "learninpublic"
overlay_site "dist-linux-kernel-internals" "site" "linux-kernel-internals"
overlay_site "dist-forge-lab" "site" "forge-lab"
overlay_site "dist-computer-networks" "site" "computer-networks"

prune_orphaned_site_entries

cp "$landing_dir/index.html" "$site_dir/index.html"
cp "$landing_dir/favicon.svg" "$site_dir/favicon.svg"

# 필수 프로젝트는 산출물이 아니라 최종 트리를 기준으로 확인합니다 — plan 잡이
# 빌드를 건너뛴 경우 산출물은 없지만 보존된 트리에 이미 들어 있습니다.
test -s "$site_dir/cpython-devguide/index.html" || \
  fail "required cpython-devguide site is missing from the staged tree"
test -s "$site_dir/chisel-book/Digital-Design-with-Chisel-ko.pdf" || \
  fail "required chisel-book PDF is missing from the staged tree"
test -s "$site_dir/hott/HoTT-ko.pdf" || \
  fail "required HoTT PDF is missing from the staged tree"
test -s "$site_dir/jeffe-algorithms/Algorithms-ko.pdf" || \
  fail "required Algorithms PDF is missing from the staged tree"
