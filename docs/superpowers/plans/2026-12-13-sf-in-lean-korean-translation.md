# Software Foundations in Lean 한국어 번역 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Software Foundations in Lean(`plclub/sf-in-lean`) 세 권(LF, HL, TS)의 산문을 영어 → 한국어로 번역하고, 원문과 같은 Verso/Lean 빌드로 만든 학생용 HTML을 Pages 배포 배선까지 갖춘다.

**Architecture:** `upstream`을 조립 트리의 바탕으로 두고 `ko/` 번역 미러와 `overlay/`(목차 쪽, 원작 MIT 고지)를 겹친다. 조립 단계가 Lake 작업 디렉터리를 트리 밖으로 잇고, `patches/korean-ui.patch`로 화면 문구와 권 이름을 옮기고, `scripts/prepare_tree.py`로 `HL/Slang.lean` 링크·`{deftech}`/`{tech}` 키·`details` 요약·고지를 처리한다. `build.html`이 `sfl-lf`·`sfl-hl`·`sfl-ts`의 `student` 변형을 빌드하고 `scripts/check_site.py`가 원문 기준(`scripts/site-baseline.json`)과 비교한다.

**Tech Stack:** yeokja CLI(`verso` 파서, `claude_code` provider, `claude-opus-5-5`), Lean v4.34.0 + Verso `8ac48dde`(elan/Lake), Python 3 표준 라이브러리, Nix devShell, GitHub Actions Pages.

**Spec:** `docs/superpowers/specs/2026-12-13-sf-in-lean-korean-translation-design.md`

## Global Constraints

- 원문은 `upstream` 서브모듈(`712dd01e`)이며 수정하지 않는다. 빌드가 서브모듈 안에 쓰지 않는다.
- `verso-spans.json`은 공식 Verso 파서가 낸 것만 쓴다. 손으로 고치거나 span을 덜어 내지 않는다.
- 번역과 관련된 것은 무엇도 원문 저장소로 보내지 않는다. 산출물의 모든 쪽에 비공식 기계 번역임이 드러난다.
- 원문의 `LICENSE`·`NOTICE`와 원작 Software Foundations의 MIT 고지를 산출물에 그대로 싣는다.
- 번역문은 `state/`에서만 고친다. `ko/`, `build/`, `dist/`는 커밋하지 않는다.
- README 출처 표기는 AGENTS.md 규칙을 따르고, 모델명은 `state/`에 기록된 번역을 기준으로 확인한다.
- 커밋 메시지: `[sf-in-lean] <type>: <한국어 요약>`.

---

### Task 1: 공식 span manifest

**Files:** Create `nix/projects/sf-in-lean.nix`, `projects/sf-in-lean/scripts/update-verso-spans.sh`, `projects/sf-in-lean/verso-spans.json`

- [x] devShell: `nix develop path:../../nix#sf-in-lean -c lake --version`이 Lean v4.34.0의 Lake로 돈다.
- [x] `nix develop path:../../nix#sf-in-lean -c ./scripts/update-verso-spans.sh` → 문서 31개, Verso `8ac48ddeafdfb6ec7ee3a16c3fcf8c545f6f7c22`. 공유 추출기를 고치지 않는다.
- [x] manifest: span 5,566개(문단 4,347, 목록 항목 757, 제목 461, 인용 1).

### Task 2: 프로젝트 골격

**Files:** Create `projects/sf-in-lean/{yeokja.toml,glossary.toml,.gitignore}`, `projects/sf-in-lean/scripts/check_scope.py`

- [x] `yeokja status upstream` → 31개 파일, 8,153 세그먼트.
- [x] `yeokja coverage upstream`의 건너뛴 긴 구간이 코드 블록과 import 머리뿐이다.
- [x] `python3 scripts/check_scope.py` → `scope ok: 31 Verso documents`.

### Task 3: 조립과 빌드

**Files:** Create `projects/sf-in-lean/patches/korean-ui.patch`, `projects/sf-in-lean/scripts/{prepare_tree.py,build_site.sh,check_site.py,site-baseline.json}`, `projects/sf-in-lean/overlay/{index.html,LICENSE-software-foundations}`

- [x] `yeokja assemble`: `.lake` → `build/lake`, `HL/Slang.lean` → `../TS/Slang.lean`, 패치 적용, Preface 고지, `details` 요약.
- [x] 번역을 겹치지 않은 원문으로 `yeokja build html`이 세 권과 추출한 프로젝트 셋을 빌드한다. 빌드 뒤 `upstream` 서브모듈이 clean이다.
- [x] `yeokja build baseline`으로 `scripts/site-baseline.json`(37쪽)을 만든다. 두 번 만들어 결과가 같다.
- [x] 원문 사이트에 `check_site.py`를 돌리면 실패가 "장 쪽 28개의 번역이 빠짐"뿐이다.
- [x] 모델 없이 모든 세그먼트 앞에 한글 표지를 붙이는 가짜 provider로 만든 scratch 사본(8,153 세그먼트)에서 Lean 빌드 전체와 추출한 프로젝트 셋이 통과하고, `check_site.py`의 실패가 한글 비율뿐이다(제목의 `file :=` 삽입, `{deftech}`/`{tech}` 키, `HL/Slang.lean` 번역본 연결, 한글이 섞인 Lean 원고, 저장기, 쪽별 구조 개수와 링크).
- [x] scratch 사본에서 `rebuild-translations.sh`의 분기(`check_scope.py` → `status --check upstream` → `translate upstream`)가 provider 없이 통과하고 `ko/`를 state에서 재구성한다.

### Task 4: 시험 번역

- [x] `claude` CLI에 로그인되어 있는지 확인한다(`claude auth status`의 `loggedIn`). provider는 로그인한 CLI를 부른다.
- [x] `Credits.lean`, `HL/Preface.lean`, `LF/UsingLean.lean`을 번역해 재구성 diff, 재시도 수, 문체(합쇼체), 빈 `[]` 역할, 백틱 안 바이트, `{ref "Tag"}[글자]`의 키, `Credits`의 사람 이름(라틴 문자 그대로)을 확인한다.
- [x] 번역이 매우 느리면 `claude -p` 한 번의 벽시계 시간과 `duration_api_ms`를 견줘 호스트 부하인지 본다.

### Task 5: 전체 번역과 용어 기준

- [x] `yeokja translate upstream`.
- [x] `yeokja evaluate --mechanical-only upstream`이 0건이 될 때까지 문제 세그먼트를 state에서 지우고 다시 번역한다(번역문을 손으로 고치지 않는다).
- [x] `yeokja terms build --dry-run` → `yeokja terms build` → `terms.toml` 검토(일상어로 쓰인 goal·term·evidence·progress 등에 `except`, 잘못 정해진 번역어 수정) → `yeokja glossary adopt --prefer HEAD` → 남은 세그먼트 `yeokja translate upstream`.
- [x] `TS/Stlc.lean`에서 한 문장에 `{deftech}`가 둘인 두 곳(variable binding·substitution, lambda cube·Barendregt Cube)의 번역이 역할 순서를 지켰는지 확인한다.
- [x] `yeokja status --check upstream` 통과.
- [x] `ko/`의 번역된 절 제목에 파서가 쓴 `tag := "장--slug"`가 있고 한 권 안에서 겹치지 않는다.
- [x] `python3 scripts/check_scope.py`가 장 제목 번역의 모듈 이름을 확인한다.

### Task 6: 번역본 빌드와 검사

- [x] `nix develop path:../../nix#sf-in-lean -c ../../target/release/yeokja build html`이 Lean 빌드와 `check_site.py`를 통과한다.
- [x] 브라우저로 목차 쪽, 각 권 Preface의 고지와 Credits, 장 하나씩(연습 문제 상자, 접는 상자, `{ref}` 링크, 쪽 끝 문구)을 확인한다.

### Task 7: README와 배포 배선

**Files:** Create `projects/sf-in-lean/README.md`; (호출 측) `.github/pages-projects.json`, `.github/scripts/{stage-pages.sh,rebuild-translations.sh}`, `site/index.html`, `LICENSE.md`

- [x] README: 범위, 라이선스, 구조, 사용법, 원문을 올릴 때의 절차.
- [x] README 출처 표기의 모델명을 `state/**/*.yeokja.json`의 `translated_at`과 `yeokja.toml`의 provider 이력으로 확인한다.
- [x] `bash .github/scripts/rebuild-translations.sh sf-in-lean` 통과(`check_scope.py` → `status --check upstream` → `translate upstream`).
