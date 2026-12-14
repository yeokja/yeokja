#!/usr/bin/env python3
"""조립된 트리를 한국어판으로 빌드할 수 있게 다듬습니다(derive generate 단계).

사용법(조립 트리 안에서): prepare_tree.py <프로젝트 루트> [--original]

1. `HL/Slang.lean`을 번역된 `TS/Slang.lean`으로 잇습니다. 원문에서 이 파일은
   `../TS/Slang.lean`을 가리키는 링크인데, 조립 트리의 base 링크는 원문 서브모듈
   안의 영어 파일로 풀립니다.
2. `{deftech}`·`{tech}`에 원문의 참조 키를 붙입니다. Verso는 표시 문구를 기본
   키로 쓰므로 표시 문구를 옮기면 정의와 참조가 끊깁니다. 키는 `state/`의
   세그먼트에서 원문과 번역의 역할을 순서대로 짝지어 얻습니다.
3. `:::details "…"`의 요약 문구(지시문 인자라 번역 세그먼트가 아님)를 표에 따라
   옮깁니다. 표에 없는 문구가 나오면 실패합니다.
4. 각 권 Preface의 맨 앞에 비공식 기계 번역 고지를 넣습니다.

`--original`은 번역을 걷어 내고 원문에 3과 4만 다시 적용합니다. 번역과 견줄
기준 사이트(`build.baseline`)를 만들 때 씁니다.

고친 파일은 링크를 끊고 실파일로 씁니다. 원문 서브모듈과 `ko/`는 건드리지
않습니다.
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

VOLUMES = ("LF", "HL", "TS")

# 키가 없는 역할과 그 뒤의 표시 문구: [..], *..*, _.._
TERM_ROLE = re.compile(r"\{(tech|deftech)\}(\[[^\]\n]*\]|\*[^*\n]*\*|_[^_\n]*_)")

HANGUL = re.compile(r"[가-힣]")

DETAILS = re.compile(r'^(?P<head>\s*:{3,}details[ \t]+)"(?P<summary>(?:[^"\\\n]|\\.)*)"[ \t]*$', re.M)

# `:::details`의 요약 문구. 콜론 뒤의 대상 이름까지 한 항목으로 둡니다.
SUMMARIES = {
    "Notation": "표기법",
    "Notation encoding": "표기법 인코딩",
    "Notation encoding: commands": "표기법 인코딩: 명령",
    "Notation encoding: commands, macro rules": "표기법 인코딩: 명령, 매크로 규칙",
    "Notation encoding: typing relation": "표기법 인코딩: 타입 부여 관계",
    "Notation encoding: decorated commands": "표기법 인코딩: 장식된 명령",
    "Notation encoding: arithmetic expressions": "표기법 인코딩: 산술 표현식",
    "Notation encoding: boolean expressions": "표기법 인코딩: 불리언 표현식",
    "Notation encoding: boolean expressions, macro rules": "표기법 인코딩: 불리언 표현식, 매크로 규칙",
    "Notation encoding: `MyGetElem` brackets": "표기법 인코딩: `MyGetElem` 대괄호",
    "Notation encoding: printing triples back": "표기법 인코딩: 삼중쌍을 다시 출력하기",
    "Notation encoding: printing implications back": "표기법 인코딩: 함의를 다시 출력하기",
    "Notation encoding: printing expressions back": "표기법 인코딩: 표현식을 다시 출력하기",
    "Notation encoding: printing commands back": "표기법 인코딩: 명령을 다시 출력하기",
    "Notation encoding: printing assertions back": "표기법 인코딩: 단언을 다시 출력하기",
    "Notation: Hoare triples": "표기법: 호어 삼중쌍",
    "Notation: Assertions": "표기법: 단언",
    "Notation: Assertion substitution": "표기법: 단언 치환",
    "Tactic: show_proof": "택틱: show_proof",
    "`#reduce` vs. `#eval` -- same but different": "`#reduce`와 `#eval` -- 같지만 다릅니다",
    "List syntax": "리스트 문법",
    "Library Nat to SFL Nat coercion": "라이브러리 Nat에서 SFL Nat으로의 강제 변환",
    "Attributes": "속성",
}

NOTICE = """\
*비공식 한국어 기계 번역.*
이 문서는 [Software Foundations in Lean](https://github.com/plclub/sf-in-lean)을 [yeokja](https://github.com/yeokja/yeokja)로 기계 번역한 비공식 한국어판입니다.
원저자와 SF-in-Lean 프로젝트가 만들거나 검토하거나 승인한 번역이 아니며, 사람이 전체를 감수하지 않았으므로 오역이 있을 수 있습니다.
정확한 내용은 원문을 따르십시오.
번역 오류는 원문 저장소가 아니라 [yeokja 저장소](https://github.com/yeokja/yeokja/issues)에 알려 주십시오.

원문은 Mike Hicks, Benjamin C. Pierce와 SF-in-Lean 기여자들의 저작물로 [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)에 따라 배포되며, 이 한국어판은 산문을 한국어로 옮기고 화면 문구를 바꾸는 변경을 가해 같은 라이선스로 배포합니다.
Lean 코드와 그 주석, 코드 블록 안의 글은 원문 그대로입니다.
"""

METADATA_BLOCK = re.compile(r"^#doc .*=>\n%%%\n.*?\n%%%\n", re.M | re.S)


def write_real(path: Path, text: str) -> None:
    """링크를 끊고 실파일로 씁니다."""
    if path.is_symlink() or path.exists():
        path.unlink()
    path.write_text(text, encoding="utf-8")


def relink_slang(tree: Path) -> None:
    link = tree / "HL" / "Slang.lean"
    target = tree / "TS" / "Slang.lean"
    if not target.exists():
        raise SystemExit("TS/Slang.lean is missing from the assembled tree")
    if not link.is_symlink():
        raise SystemExit("HL/Slang.lean is no longer a link; revisit prepare_tree.py and yeokja.toml")
    link.unlink()
    link.symlink_to(os.path.join("..", "TS", "Slang.lean"))


def term_keys(root: Path) -> dict[str, dict[str, str]]:
    """원문 경로(트리 기준)별로, 번역된 표시 문구 → 원문 키."""
    keys: dict[str, dict[str, str]] = {}
    state_root = root / "state" / "upstream"
    for state_file in sorted(state_root.rglob("*.yeokja.json")):
        relative = str(state_file.relative_to(state_root))[: -len(".yeokja.json")]
        segments = json.loads(state_file.read_text(encoding="utf-8"))["segments"]
        for segment in segments:
            source_roles = TERM_ROLE.findall(segment["source"])
            if not source_roles:
                continue
            translated_roles = TERM_ROLE.findall(segment.get("translation") or "")
            table = keys.setdefault(relative, {})
            # 역할 종류별로 나온 순서대로 짝짓습니다. 한 세그먼트에 같은 종류의
            # 역할이 둘 이상이면(TS/Stlc의 두 곳) 번역이 그 순서를 지켜야 합니다.
            for role in ("deftech", "tech"):
                source_displays = [display for kind, display in source_roles if kind == role]
                translated_displays = [display for kind, display in translated_roles if kind == role]
                if len(source_displays) != len(translated_displays):
                    raise SystemExit(
                        f"{relative}: {segment['id']}: the source has {len(source_displays)} "
                        f"{{{role}}} role(s), the translation {len(translated_displays)}"
                    )
                for source_display, translated_display in zip(source_displays, translated_displays):
                    key = source_display[1:-1]
                    known = table.setdefault(translated_display[1:-1], key)
                    if known != key:
                        raise SystemExit(
                            f"{relative}: {translated_display[1:-1]!r} translates both "
                            f"{known!r} and {key!r}; give them distinct translations"
                        )
    return keys


def add_term_keys(text: str, table: dict[str, str], where: str) -> str:
    def replace(match: re.Match[str]) -> str:
        role, display = match.groups()
        key = table.get(display[1:-1])
        if key is None:
            # 옮겨지지 않은 표시 문구는 그 자체가 원문의 키입니다.
            if HANGUL.search(display):
                raise SystemExit(f"{where}: no source key for {{{role}}}{display}")
            return match.group(0)
        return f'{{{role} (key := "{key}")}}{display}'

    return TERM_ROLE.sub(replace, text)


def translate_summaries(text: str, where: str) -> str:
    def replace(match: re.Match[str]) -> str:
        summary = match.group("summary")
        if summary not in SUMMARIES:
            raise SystemExit(f'{where}: no Korean summary for :::details "{summary}"')
        return f'{match.group("head")}"{SUMMARIES[summary]}"'

    return DETAILS.sub(replace, text)


def add_notice(text: str, where: str) -> str:
    match = METADATA_BLOCK.search(text)
    if match is None:
        raise SystemExit(f"{where}: no #doc metadata block to put the translation notice after")
    return text[: match.end()] + "\n" + NOTICE + text[match.end() :]


def main() -> int:
    root = Path(sys.argv[1]).resolve()
    original = sys.argv[2:] == ["--original"]
    tree = Path.cwd()
    relink_slang(tree)
    keys = {} if original else term_keys(root)
    sources = [tree / "Credits.lean"]
    for volume in VOLUMES:
        sources.append(tree / f"{volume}.lean")
        sources.extend(sorted((tree / volume).glob("*.lean")))
    for path in sources:
        relative = str(path.relative_to(tree))
        if relative == "HL/Slang.lean":
            continue
        if original:
            # 번역을 걷어 내고 원문에서 다시 시작합니다.
            path.unlink()
            path.symlink_to(root / "upstream" / relative)
        text = path.read_text(encoding="utf-8")
        changed = add_term_keys(text, keys.get(relative, {}), relative)
        changed = translate_summaries(changed, relative)
        if path.name == "Preface.lean":
            changed = add_notice(changed, relative)
        if changed != text:
            write_real(path, changed)
    return 0


if __name__ == "__main__":
    sys.exit(main())
