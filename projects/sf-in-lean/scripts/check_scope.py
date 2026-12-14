#!/usr/bin/env python3
"""번역 범위가 원문과 맞는지 확인합니다. 모델도 Lean도 부르지 않습니다.

사용법(프로젝트 루트에서): python3 scripts/check_scope.py

원문 서브모듈을 올린 뒤 조용히 어긋날 수 있는 것을 잡습니다.

- 권 루트(`LF.lean`, `HL.lean`, `TS.lean`)가 `{include …}`로 싣는 장과
  `Credits.lean`이 모두 `verso-spans.json`에 있다(새 장이 빠지지 않음).
- manifest의 문서는 모두 실제 파일이고 `#doc`을 가진다.
- `LF/`, `HL/`, `TS/` 바로 아래의 `.lean` 가운데 manifest에 없는 것은
  `yeokja.toml`의 `exclude`에 적혀 있다(파서는 manifest에 없는 파일을 거부함).
- `HL/Slang.lean`은 여전히 `../TS/Slang.lean`을 가리키는 링크다.
- `:::details "…"`의 요약 문구가 모두 `prepare_tree.py`의 표에 있다.
- 책이 참조하는 모듈 파일 이름이 대소문자까지 실제 파일과 같다(CI는 Linux).
- 장 제목 `Module: Subtitle`의 번역이 콜론 앞 모듈 이름을 그대로 둔다(`state/`에서 확인).
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from prepare_tree import DETAILS, SUMMARIES, VOLUMES  # noqa: E402

INCLUDE = re.compile(r"^\{include (?:\d+ )?([A-Za-z0-9_.]+)\}", re.M)
TITLE = re.compile(r'^#doc \(Manual\) "((?:[^"\\]|\\.)*)" =>', re.M)
IMPORT = re.compile(r"^import ((?:LF|HL|TS|SFLMeta|SFLCompat|Credits|Bib)(?:\.[A-Za-z0-9_]+)*)\s*$", re.M)


def exact_case_exists(root: Path, relative: str) -> bool:
    current = root
    for part in Path(relative).parts:
        if part not in os.listdir(current):
            return False
        current = current / part
    return True


def main() -> int:
    root = Path(__file__).resolve().parent.parent
    upstream = root / "upstream"
    manifest = json.loads((root / "verso-spans.json").read_text(encoding="utf-8"))
    documents = {document["path"][len("upstream/"):] for document in manifest["documents"]}
    problems: list[str] = []

    for document in sorted(documents):
        path = upstream / document
        if not path.is_file() or path.is_symlink():
            problems.append(f"manifest names {document}, which is not a regular file upstream")
        elif not re.search(r"^#doc ", path.read_text(encoding="utf-8"), re.M):
            problems.append(f"manifest names {document}, which has no #doc")

    expected = {"Credits.lean"}
    for volume in VOLUMES:
        expected.add(f"{volume}.lean")
        root_text = (upstream / f"{volume}.lean").read_text(encoding="utf-8")
        for module in INCLUDE.findall(root_text):
            expected.add(module.replace(".", "/") + ".lean")
    slang_link = upstream / "HL" / "Slang.lean"
    if not slang_link.is_symlink() or os.readlink(slang_link) != "../TS/Slang.lean":
        problems.append("HL/Slang.lean is no longer a link to ../TS/Slang.lean")
    expected.discard("HL/Slang.lean")
    for missing in sorted(expected - documents):
        problems.append(f"{missing} is part of the book but absent from verso-spans.json")
    for extra in sorted(documents - expected):
        problems.append(f"{extra} is in verso-spans.json but no volume includes it")

    # 표준 라이브러리의 TOML 읽기는 Python 3.11부터라, 필요한 두 키만 직접 읽습니다.
    excluded: dict[str, set[str]] = {}
    config = (root / "yeokja.toml").read_text(encoding="utf-8")
    for block in config.split("[[sources]]")[1:]:
        block = block.split("\n[", 1)[0]
        directory = re.search(r'^path = "([^"]*)"', block, re.M).group(1)
        directory = directory[len("upstream"):].strip("/")
        listed = re.search(r"^exclude = \[([^\]]*)\]", block, re.M)
        names = re.findall(r'"([^"]*)"', listed.group(1)) if listed else []
        excluded.setdefault(directory, set()).update(names)
    for volume in VOLUMES:
        for path in sorted((upstream / volume).glob("*.lean")):
            relative = f"{volume}/{path.name}"
            listed = path.name in excluded.get(volume, set())
            if relative in documents and listed:
                problems.append(f"{relative} is a Verso document but yeokja.toml excludes it")
            if relative not in documents and not listed:
                problems.append(f"{relative} is not in verso-spans.json and yeokja.toml does not exclude it")
        for name in sorted(excluded.get(volume, set())):
            if not (upstream / volume / name).exists():
                problems.append(f"yeokja.toml excludes {volume}/{name}, which no longer exists")

    for document in sorted(documents):
        text = (upstream / document).read_text(encoding="utf-8")
        for match in DETAILS.finditer(text):
            if match.group("summary") not in SUMMARIES:
                problems.append(f'{document}: no Korean summary for :::details "{match.group("summary")}"')
        for module in IMPORT.findall(text) + INCLUDE.findall(text):
            relative = module.replace(".", "/") + ".lean"
            if not exact_case_exists(upstream, relative):
                problems.append(f"{document}: {module} does not name a file with that exact spelling")

    # 장 제목 `Module: Subtitle`의 콜론 앞은 모듈 이름이므로 번역에서도 그대로여야 합니다
    # (yeokja.toml의 prompt_template이 모델에 주는 규칙). 번역된 제목만 봅니다.
    for document in sorted(documents):
        stem = Path(document).stem
        title = TITLE.search((upstream / document).read_text(encoding="utf-8"))
        state_file = root / "state" / "upstream" / f"{document}.yeokja.json"
        if title is None or not title.group(1).startswith(f"{stem}: ") or not state_file.is_file():
            continue
        segments = json.loads(state_file.read_text(encoding="utf-8"))["segments"]
        translations = [s.get("translation") for s in segments if s["source"] == title.group(1)]
        if not translations:
            problems.append(f"{document}: no segment holds the chapter title {title.group(1)!r}")
        for translation in translations:
            if translation is not None and not translation.startswith(f"{stem}: "):
                problems.append(f"{document}: chapter title {translation!r} does not keep the module name {stem!r}")

    for problem in problems:
        print(problem, file=sys.stderr)
    if not problems:
        print(f"scope ok: {len(documents)} Verso documents")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
