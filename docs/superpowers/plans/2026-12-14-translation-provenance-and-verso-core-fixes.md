# 번역 출처 기록과 Verso 코어 수정 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 형식 평가기가 큰따옴표에 붙은 코드 스팬과 중괄호가 든 코드 스팬을 잘못 세지 않고, 용어집이 밑줄 강조 안의 용어를 (프로젝트가 켜면) 맞추고, Verso 파서가 번역된 제목에 겹치지 않는 태그를 넣고, state가 세그먼트마다 번역을 쓴 provider와 모델을 기록해 `status --models`로 읽을 수 있게 한다.

**Architecture:** 평가(`translate::evaluator_format`의 `mark_runs`·`verso_structure`·`verso_code_tokens`) → 용어집(`core::glossary`의 `term_uses`·`emphasis_underscores`, `ProjectSettings.glossary_emphasis`) → 파서(`parser-verso`의 `heading_metadata_splices`) → state(`core::state`의 `SegmentState.translated_by`·`Translator`·`tally_translators`) → 기록하는 곳(`translate::orchestrator`의 state writer·`fuse_file`·`settle_untranslatable`, `server::api`의 `update_segment`) → 읽는 곳(`cli status --models`).

**Tech Stack:** Rust, `serde`.

**Spec:** `docs/superpowers/specs/2026-12-14-translation-provenance-and-verso-core-fixes-design.md`

## Global Constraints

- 기존 프로젝트의 세그먼트와 state 상태를 바꾸지 않는다. 모든 Pages 프로젝트에서 변경 전·후 `status --check`의 출력과 종료 코드가 같아야 한다.
- 기존 state 파일은 그대로 읽히고, 번역할 것이 없는 실행은 state 파일을 바이트 단위로 그대로 둔다.
- 테스트를 먼저 실패시키고 구현한다. provider는 가짜로만 부른다.
- 커밋은 결함별로 나눈다. 메시지: `[core] fix: …` / `[core] feat: …` 한국어 요약.

---

### Task 1: 코드 스팬 세기 (`translate::evaluator_format`)

**Files:** Modify `crates/translate/src/evaluator_format.rs`

- [x] 실패하는 테스트: Verso·Markdown·RST에서 `"`c` takes `st` to `st'`"`의 백틱 run은 6이다(AsciiDoc에서는 둥근 따옴표가 빌린 둘을 뺀다); 닫는 따옴표가 코드 스팬 뒤에서 떨어진 번역이 통과한다; Verso에서 `` `τ₁ = {x:α→α, y:β→β}` `` 뒤의 산문이 번역되어도 통과한다; `verso_structure`가 보통 코드 스팬 안의 `{…}`와 `` ``{lean}`x` `` ``를 토큰으로 내지 않고 그 뒤의 역할은 낸다.
- [x] `mark_runs(text, mark, markup)`: 둥근 따옴표 예외를 `Markup::Asciidoc`에만.
- [x] `verso_plain_code_end`; `verso_structure`·`verso_code_tokens`가 보통 코드 스팬을 건너뛴다.

### Task 2: 밑줄 강조 안의 용어 (`core::glossary`, `core::config`)

**Files:** Modify `crates/core/src/glossary.rs`, `crates/core/src/config.rs`, `crates/translate/src/evaluator_glossary.rs`

- [x] 실패하는 테스트: 옵션이 켜지면 `{deftech}_typing context_`, `_typing context_`, `__typing context__`, `(_typing context_)`가 `typing context`에 맞고 복수형 옵션과도 같이 선다; `min_heap_size`, `_min_heap_`의 `heap`, 짝 없는 `_private`·`heap_`는 맞지 않는다; 꺼져 있으면 지금과 같고 스냅숏이 stale이 되지 않는다; Verso 평가에서 켠 용어집이 `{deftech}_typing context_`의 번역어를 요구한다.
- [x] `emphasis_underscores`, `Matching { plurals, emphasis }`, `Glossary::with_emphasis`.
- [x] `ProjectSettings.glossary_emphasis`, `Glossary::load_project`가 넘긴다.

### Task 3: 번역된 Verso 제목의 태그 (`parser-verso`)

**Files:** Modify `crates/parser-verso/src/lib.rs`, `crates/parser-verso/README.md`

- [x] 실패하는 테스트: 문서 태그가 `Hoare2`인 문서의 번역된 제목이 `file` 다음에 `tag := "Hoare2--<slug>"`를 받는다(출력 전체 비교); 문서 태그가 없으면 생성 태그가 접두사다; 같은 slug는 `-2`, `-3`…, ASCII가 없는 제목은 `section`; 원문 `tag`는 그대로이고 같은 값은 다시 만들지 않는다; 기존 메타데이터 블록에는 끝에 더한다; 번역되지 않은 제목은 태그를 받지 않지만 번호는 차지한다.
- [x] `heading_metadata_splices`, `HeadingMetadata`, `document_tag`, `explicit_tags`가 `heading_file_splices`·`heading_file_splice`를 대신한다.
- [x] README의 tag 절.

### Task 4: 번역을 쓴 모델의 기록 (`core::state`, `translate::orchestrator`, `server::api`, `cli status`)

**Files:** Modify `crates/core/src/state.rs`, `crates/core/src/config.rs`, `crates/core/src/reconcile.rs`, `crates/translate/src/orchestrator.rs`, `crates/translate/src/terms.rs`, `crates/server/src/api.rs`, `crates/cli/src/main.rs`, `crates/cli/src/commands/status.rs`

- [x] 실패하는 테스트: 필드가 없는 state 파일이 읽히고 다시 써도 바이트가 같다; 필드는 `translated_at` 다음에 쓰이고 다시 읽힌다; `tally_translators`가 기록 없는 번역을 따로 세고 첫날·마지막 날을 낸다; reconcile이 필드를 넘긴다; 번역이 `[provider]`의 type과 model을 기록하고, 번역할 것이 없는 다른 모델의 실행은 파일을 바꾸지 않고, 원문이 바뀐 세그먼트는 지금 모델을 기록한다; `fuse`도 기록한다; 번역할 글자가 없는 세그먼트는 `source`를 기록한다; `restore_earlier`가 이전 값을 되돌린다; `status --models`의 줄 모양.
- [x] `SegmentState.translated_by`, `Translator`, `TranslatorTally`, `tally_translators`, `ProviderConfig::translator`.
- [x] state writer, `fuse_file`, `settle_untranslatable`, `restore_earlier`, 서버의 `update_segment`(`manual`).
- [x] `status --models`.

### Task 5: 문서와 검증

**Files:** Modify `AGENTS.md`, `docs/translation-project-checklist.md`

- [x] `AGENTS.md`의 출처 표기 규칙 2번: `status --models`로 확인하고 `unrecorded`는 git 이력으로 확인한다.
- [x] 체크리스트에 `glossary_emphasis`와 `status --models`.
- [x] `cargo test --workspace`, `cargo clippy --workspace --all-targets`, `cargo build --release -p yeokja-cli`.
- [x] 모든 프로젝트에서 변경 전·후 바이너리의 `status --check` 출력과 종료 코드가 같다.
- [x] 모든 프로젝트의 `evaluate --mechanical-only` 전후 비교.
- [x] fp-lean·tpil·sf-in-lean 사본의 `ko/` 재구성 전후 비교.
