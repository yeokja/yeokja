#!/usr/bin/env bash
# 조립 트리 안에서 학생용(student) HTML 세 권을 빌드해 site/에 모읍니다.
# yeokja.toml의 build 대상들이 부릅니다(YEOKJA_ROOT는 프로젝트 루트).
set -euo pipefail

# 모든 쪽 끝에 찍히는 문구. 지정하지 않으면 빌드가 조립 트리에서 `git`을 부릅니다.
revision="$(git -C "$YEOKJA_ROOT/upstream" rev-parse --short=8 HEAD)"
export SFL_BUILD_STAMP="비공식 한국어 기계 번역 · 원문 plclub/sf-in-lean $revision · yeokja로 번역"

# 실행 파일 셋을 한 번에 빌드한 뒤 차례로 돌립니다. 각 실행 파일은 HTML을 낸 뒤
# 추출한 Lean 프로젝트(_out/<권>/student/lean)도 빌드해 검사합니다.
lake build sfl-lf sfl-hl sfl-ts
for volume in lf hl ts; do
  lake env ".lake/build/bin/sfl-$volume" student
done

rm -rf site
mkdir site
for volume in lf hl ts; do
  mv "_out/$volume/student/html" "site/$volume"
done

# Verso는 <html>에 lang을 쓰지 않습니다. 쪽의 글이 한국어이므로 lang="ko"를 넣습니다.
# 첫 <html> 태그가 예상한 꼴이 아니면 실패합니다(Verso가 바뀐 것).
python3 - site lf hl ts <<'PYTHON'
import sys
from pathlib import Path

site = Path(sys.argv[1])
for volume in sys.argv[2:]:
    for page in sorted((site / volume).rglob("*.html")):
        text = page.read_text(encoding="utf-8")
        head, tag, rest = text.partition("<html>")
        if not tag or head.strip() != "<!DOCTYPE html>":
            raise SystemExit(f"{page}: no bare <html> tag right after the doctype")
        page.write_text(f'{head}<html lang="ko">{rest}', encoding="utf-8")
PYTHON

cp -L index.html LICENSE NOTICE LICENSE-software-foundations site/
