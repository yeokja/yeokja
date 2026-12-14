#!/usr/bin/env python3
"""빌드한 사이트(site/)를 검사합니다.

사용법(조립 트리 안에서): check_site.py <site 디렉터리> [--write-baseline]

실패 조건:

- 권마다 기대한 장 쪽이 없다(원문의 `file :=` 이름 그대로, 대소문자까지).
- 로컬 링크의 대상 파일이 없거나, 대상에 없는 앵커를 가리키는 링크가 원문보다 많다.
- 쪽 목록이나 쪽별 구조 개수가 `scripts/site-baseline.json`과 다르다.
- 장 쪽 산문에 한글이 거의 없다(번역이 빠진 채 영어가 실림).
- 쪽 끝 문구나 Preface의 고지가 없다.
- `<html>`에 `lang="ko"`가 없는 쪽이 있다.
- `Credits`의 사람 이름이 원문 철자 그대로 있지 않다.
- `LICENSE`·`NOTICE`·`LICENSE-software-foundations`가 원문·고정한 문면과 다르다.

`--write-baseline`은 번역을 겹치지 않은 원문 사이트에서 쪽별 구조 개수를 재
`scripts/site-baseline.json`에 씁니다(`yeokja build baseline`이 부름). 이때는 링크와
쪽 목록만 검사합니다.
"""

from __future__ import annotations

import json
import os
import re
import sys
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "scripts" / "site-baseline.json"
VOLUMES = ("lf", "hl", "ts")
STAMP = "비공식 한국어 기계 번역"
NOTICE_LINK = "https://github.com/yeokja/yeokja"
HANGUL = re.compile(r"[가-힣]")
LATIN = re.compile(r"[A-Za-z]")
INCLUDE = re.compile(r"^\{include (?:\d+ )?([A-Za-z0-9_.]+)\}", re.M)
FILE_FIELD = re.compile(r'^file := (?:some )?"([^"]+)"', re.M)
NAME = re.compile(r"[A-ZÀ-Þ][\w'’.\-]*(?: [A-Za-zÀ-ÿ][\w'’.\-]*){0,3}")
# 번역된 산문의 한글 글자 수가 원문 산문의 라틴 글자 수에 견주어 이보다 적으면
# 번역이 빠진 것으로 봅니다. 한국어 번역은 대개 0.4배 안팎입니다.
HANGUL_RATIO = 0.15
COUNTED_TAGS = ("h1", "h2", "h3", "h4", "h5", "h6", "pre", "li", "table", "section")
COUNTED_CLASSES = {"exercise": "exercise", "sf-details": "details", "sf-quiz": "quiz"}
VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr"}


class Page(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.base = ""
        self.lang = ""
        self.ids: set[str] = set()
        self.links: list[str] = []
        self.counts: dict[str, int] = {}
        self.prose: list[str] = []
        self.text: list[str] = []
        self.stamps: list[str] = []
        self._stack: list[tuple[str, bool, bool, bool]] = []
        self._skip = 0
        self._code = 0
        self._stamp = 0

    def _count(self, key: str) -> None:
        self.counts[key] = self.counts.get(key, 0) + 1

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        attributes = {name: value or "" for name, value in attrs}
        if tag == "html":
            self.lang = attributes.get("lang", "")
        if tag == "base":
            self.base = attributes.get("href", "")
        if "id" in attributes:
            self.ids.add(attributes["id"])
        if tag == "a" and attributes.get("name"):
            self.ids.add(attributes["name"])
        if tag == "a" and "href" in attributes:
            self.links.append(attributes["href"])
        if tag in ("img", "script", "link"):
            target = attributes.get("src") or (attributes.get("href") if tag == "link" else "")
            if target:
                self.links.append(target)
        if tag in COUNTED_TAGS:
            self._count(tag)
        classes = attributes.get("class", "").split()
        for name, key in COUNTED_CLASSES.items():
            if name in classes:
                self._count(key)
        if "hl" in classes and "block" in classes:
            self._count("highlighted_block")
        if tag in VOID:
            return
        skip = tag in ("script", "style")
        code = tag in ("pre", "code")
        stamp = "sf-build-stamp" in classes
        self._stack.append((tag, skip, code, stamp))
        self._skip += skip
        self._code += code
        self._stamp += stamp

    def handle_endtag(self, tag: str) -> None:
        while self._stack:
            name, skip, code, stamp = self._stack.pop()
            self._skip -= skip
            self._code -= code
            self._stamp -= stamp
            if name == tag:
                break

    def handle_data(self, data: str) -> None:
        if self._skip:
            return
        self.text.append(data)
        if self._stamp:
            self.stamps.append(data)
        if not self._code:
            self.prose.append(data)


def read_page(path: Path) -> Page:
    page = Page()
    page.feed(path.read_text(encoding="utf-8"))
    return page


def exact_case_exists(root: Path, relative: Path) -> bool:
    current = root
    for part in relative.parts:
        if part not in os.listdir(current):
            return False
        current = current / part
    return True


def expected_pages() -> dict[str, list[str]]:
    """권별로, 원문의 `file :=` 이름에서 얻은 장 쪽 이름."""
    upstream = ROOT / "upstream"
    pages: dict[str, list[str]] = {}
    for volume in VOLUMES:
        root_text = (upstream / f"{volume.upper()}.lean").read_text(encoding="utf-8")
        names = []
        for module in INCLUDE.findall(root_text):
            chapter = (upstream / (module.replace(".", "/") + ".lean")).read_text(encoding="utf-8")
            match = FILE_FIELD.search(chapter)
            if match is None:
                raise SystemExit(f"{module}: no file := metadata to name its page")
            names.append(match.group(1))
        pages[volume] = names
    return pages


def credit_names() -> list[str]:
    text = (ROOT / "upstream" / "Credits.lean").read_text(encoding="utf-8")
    body = text.split("=>", 1)[1]
    names = []
    for line in body.splitlines():
        candidate = line.strip()
        candidate = re.sub(r"^and\s+", "", candidate)
        candidate = re.sub(r",?\s+and$", "", candidate)
        candidate = candidate.rstrip(",.")
        if candidate and candidate != "and" and NAME.fullmatch(candidate):
            names.append(candidate)
    if len(names) < 40:
        raise SystemExit("Credits.lean no longer lists names one per line; revisit credit_names()")
    return sorted(set(names))


def check_links(site: Path, pages: dict[Path, Page], problems: list[str]) -> dict[str, list[str]]:
    """깨진 파일 링크는 `problems`에 넣고, 쪽별로 대상에 없는 앵커를 돌려줍니다.

    Verso는 장 쪽의 맨 위 제목에 id를 두지 않으므로 목차의 `Basics/#Basics` 같은
    링크는 원문에서도 앵커가 없습니다(쪽 맨 위로 감). 그래서 앵커는 원문보다 많이
    깨졌을 때만 문제로 봅니다.
    """
    dangling: dict[str, list[str]] = {}
    for path, page in pages.items():
        base_directory = (path.parent / page.base).resolve() if page.base else path.parent
        for link in page.links:
            parts = urlsplit(link)
            if parts.scheme or parts.netloc or link.startswith("//"):
                continue
            target_path = unquote(parts.path)
            if target_path:
                target = (base_directory / target_path).resolve()
            else:
                target = path
            if target.is_dir():
                target = target / "index.html"
            relative = path.relative_to(site)
            if not target.is_file():
                problems.append(f"{relative}: broken link {link}")
                continue
            if site.resolve() in target.parents and not exact_case_exists(
                site.resolve(), target.relative_to(site.resolve())
            ):
                problems.append(f"{relative}: link {link} differs from the file name in letter case")
            fragment = unquote(parts.fragment)
            if fragment and target.suffix == ".html":
                target_page = pages.get(target) or pages.get(site / target.relative_to(site.resolve()))
                if target_page is None:
                    target_page = read_page(target)
                if fragment not in target_page.ids:
                    dangling.setdefault(str(relative), []).append(link)
    return dangling


def main() -> int:
    arguments = sys.argv[1:]
    write_baseline = "--write-baseline" in arguments
    arguments = [argument for argument in arguments if argument != "--write-baseline"]
    site = Path(arguments[0]).resolve()
    problems: list[str] = []

    pages: dict[Path, Page] = {}
    for volume in VOLUMES:
        for path in sorted((site / volume).rglob("*.html")):
            pages[path] = read_page(path)
    index = site / "index.html"
    if index.is_file():
        pages[index] = read_page(index)
    else:
        problems.append("index.html is missing")

    chapters = expected_pages()
    for volume, names in chapters.items():
        if not (site / volume / "index.html").is_file():
            problems.append(f"{volume}/index.html is missing")
        for name in names:
            if not exact_case_exists(site, Path(volume) / name / "index.html"):
                problems.append(f"{volume}/{name}/index.html is missing")

    dangling = check_links(site, pages, problems)
    for link in dangling.get("index.html", []):
        problems.append(f"index.html: broken anchor {link}")

    measured = {
        str(path.relative_to(site)): {
            **dict(sorted(page.counts.items())),
            "dangling_anchors": len(dangling.get(str(path.relative_to(site)), [])),
            "latin": len(LATIN.findall("".join(page.prose))),
        }
        for path, page in pages.items()
        if path != index
    }

    if index in pages and pages[index].lang != "ko":
        problems.append('index.html: <html> does not carry lang="ko"')

    if write_baseline:
        for problem in problems:
            print(problem, file=sys.stderr)
        if problems:
            return 1
        BASELINE.write_text(json.dumps(measured, indent=1, sort_keys=True) + "\n", encoding="utf-8")
        print(f"wrote {BASELINE} ({len(measured)} pages)")
        return 0

    baseline = json.loads(BASELINE.read_text(encoding="utf-8"))
    for name in sorted(set(baseline) - set(measured)):
        problems.append(f"{name}: page is in the baseline but not in the site")
    for name in sorted(set(measured) - set(baseline)):
        problems.append(f"{name}: page is not in the baseline")
    chapter_pages = {f"{volume}/{name}/index.html" for volume, names in chapters.items() for name in names}
    for name in sorted(set(measured) & set(baseline)):
        for key in sorted(set(measured[name]) | set(baseline[name])):
            if key == "latin":
                continue
            ours, theirs = measured[name].get(key, 0), baseline[name].get(key, 0)
            if key == "dangling_anchors":
                if ours > theirs:
                    links = ", ".join(sorted(set(dangling[name]))[:5])
                    problems.append(f"{name}: {ours} links to missing anchors, the original has {theirs}: {links}")
            elif ours != theirs:
                problems.append(f"{name}: {key} count is {ours}, the original has {theirs}")
        page = pages[site / name]
        if page.lang != "ko":
            problems.append(f'{name}: <html> does not carry lang="ko"')
        if STAMP not in "".join(page.stamps):
            problems.append(f"{name}: the unofficial machine translation line is missing from the page foot")
        if name in chapter_pages:
            hangul = len(HANGUL.findall("".join(page.prose)))
            if hangul < HANGUL_RATIO * baseline[name]["latin"]:
                problems.append(
                    f"{name}: only {hangul} Hangul letters against {baseline[name]['latin']} "
                    "Latin letters of original prose; the translation looks missing"
                )

    names = credit_names()
    for volume in VOLUMES:
        preface = site / volume / "Preface" / "index.html"
        if preface not in pages:
            continue
        page = pages[preface]
        text = " ".join("".join(page.text).split())
        if "비공식 한국어 기계 번역." not in text or not any(link.startswith(NOTICE_LINK) for link in page.links):
            problems.append(f"{volume}/Preface/index.html: the translation notice is missing")
        for name in names:
            if name not in text:
                problems.append(f"{volume}/Preface/index.html: credited name {name!r} is not spelled as in the original")

    for name, original in (
        ("LICENSE", ROOT / "upstream" / "LICENSE"),
        ("NOTICE", ROOT / "upstream" / "NOTICE"),
        ("LICENSE-software-foundations", ROOT / "overlay" / "LICENSE-software-foundations"),
    ):
        copy = site / name
        if not copy.is_file() or copy.read_bytes() != original.read_bytes():
            problems.append(f"{name} is missing or differs from the original")

    for problem in problems:
        print(problem, file=sys.stderr)
    if not problems:
        print(f"site ok: {len(measured)} pages")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
