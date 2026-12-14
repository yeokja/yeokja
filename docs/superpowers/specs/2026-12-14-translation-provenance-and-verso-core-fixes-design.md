# 번역 출처 기록과 Verso 코어 수정 설계

Verso/Lean 책 *Software Foundations in Lean*(`parser = "verso"`, 8천여 세그먼트)을 번역하며
드러난 코어 결함 네 가지를 프로젝트 쪽 우회 없이 고친다. 각 절은 원인, 결정, 근거를 적는다.

공통 제약: 기존 프로젝트의 세그먼트와 state 상태(`status --check`의 출력과 종료 코드)는
바뀌지 않는다. 이미 저장된 state 파일은 그대로 유효하고, 번역할 것이 없는 실행은 state
파일을 바이트 단위로 그대로 둔다.

## 1. 큰따옴표에 붙은 코드 스팬과 중괄호가 든 코드 스팬

### 원인

`evaluate --mechanical-only`가 원문과 번역의 코드 스팬이 같은데도 어긋난다고 보고했다.
원인은 둘이다.

- **백틱 개수.** `mark_runs`는 AsciiDoc의 둥근 따옴표(`"`term`"`)가 빌려 쓴 백틱을 세지
  않는데, 이 예외를 마크업을 가리지 않고 적용했다. Verso와 Markdown에서
  `"`c` takes state `st` to `st'`"`는 따옴표 안에 든 코드 스팬 셋이지만 첫 백틱과 마지막
  백틱이 둥근 따옴표로 읽혀 원문이 6이 아니라 4로 세어졌다. 한국어는 닫는 따옴표 앞에
  조사나 서술어가 오므로(`"… `st'`로 보낸다"`) 번역에서는 그 꼴이 사라져 6으로 세어지고,
  개수가 어긋났다. 원문 쪽이 아니라 번역 쪽에만 그 꼴이 생기는 반대 경우도 같다.
  코드 스팬을 찾는 `backtick_spans`는 이미 AsciiDoc에서만 이 예외를 둔다.
- **Verso 역할 구조.** `verso_structure`와 `verso_code_tokens`는 `{이름…}` 바로 뒤의
  백틱을 역할의 코드 payload로 읽는데, 보통 코드 스팬 안인지를 보지 않았다.
  `` `τ₁ = {x:α→α, y:β→β}` ``에서 `{x:α→α, y:β→β}`가 역할 머리로, 스팬을 닫는 백틱이
  payload를 여는 백틱으로 읽혀 다음 백틱까지의 산문이 payload가 되었다. 산문은 번역되므로
  구조가 달라졌다고 보고했다.

### 결정

- `mark_runs(text, mark, markup)`: 둥근 따옴표가 빌린 백틱을 빼는 것은
  `Markup::Asciidoc`에서만 한다.
- `verso_structure`와 `verso_code_tokens`는 `{역할}`이나 `$`가 이끌지 않는 백틱을 만나면
  보통 코드 스팬으로 보고 같은 길이의 닫는 백틱 run까지 건너뛴다
  (`verso_plain_code_end`). 닫히지 않으면 여는 run만 건너뛴다. 역할 payload와 수식을 읽는
  규칙은 그대로다.

### 근거

- 둥근 따옴표는 AsciiDoc에만 있는 문법이다. 다른 마크업에서 그 자리의 백틱은 코드 표시이고
  `backtick_spans`가 이미 그렇게 읽으므로, 개수와 내용 검사가 같은 것을 보게 된다.
- 번역이 백틱을 하나 흘리면 뒤의 역할이 보통 코드 스팬 안으로 들어가 구조 토큰에서
  빠지고, 원문과 달라져 보고된다. 건너뛰는 쪽이 결함을 가리지 않는다.
- 이 절은 state를 읽기만 하는 평가기의 변경이다. `status --check`에는 영향이 없다.

## 2. 강조 표시에 붙은 용어

### 원인

용어는 낱말 경계에서만 맞고(`core::glossary::term_uses`), 경계 판정은 `_`를 낱말 글자로
본다(`min_heap_size`는 식별자 하나다). 그래서 `{deftech}_typing context_`처럼 밑줄 강조
안에 있는 용어는 앞뒤의 `_` 때문에 맞지 않았다. 프롬프트에 용어가 실리지 않고, 스냅숏에
기록되지 않고, 용어 검사도 하지 않아 용어집과 다른 번역이 통과했다. `*…*`는 `*`가 낱말
글자가 아니어서 원래 맞는다.

프롬프트에 싣는 용어, `GlossaryStale` 판정, 평가기의 용어 검사, `glossary adopt`는 모두
`term_uses` 하나를 거친다.

### 결정

`[project] glossary_emphasis = true`(기본값 `false`)이면 강조를 이루는 밑줄은 낱말 글자가
아니라 표시로 읽는다(`emphasis_underscores`).

- 밑줄 run은 앞이 글자·숫자가 아니고 뒤에 공백 아닌 글자가 오면 열고, 앞에 공백 아닌 글자가
  있고 뒤가 글자·숫자가 아니면 닫는다. Markdown, AsciiDoc, Verso가 공유하는 규칙이다.
- 길이가 같은 여는 run과 닫는 run이 짝을 이룰 때만 강조다. 짝이 없는 `_private`,
  `heap_`와, 글자 사이의 밑줄(`foo_bar`, `_min_heap_` 안의 `heap`)은 지금처럼 이름이다.
- `__term__`(굵게)도 같은 규칙이다. 역슬래시로 이스케이프한 밑줄은 표시가 아니다.
- 코드 스팬·URL·이름에 이어진 낱말을 빼는 나머지 규칙, 긴 용어가 먼저라는 규칙,
  `glossary_plurals`와의 조합은 그대로다.

**옵션으로 두는 이유.** 새로 맞는 용어는 그 세그먼트의 스냅숏에 없으므로 세그먼트가
`GlossaryStale`이 된다. 기본으로 켜 보면 기존 Pages 프로젝트 36개 가운데 17개에서 472개
세그먼트가 `GlossaryStale`이 되어 `status --check`가 실패한다(fp-lean 93, thebeambook 59,
rustc-dev-guide 56, raytracing 54, tpil 53 등). `glossary_plurals`와 같은 사정이고
같은 방식으로 푼다: 프로젝트가 켜고, `glossary adopt`로 이미 충족한 세그먼트의 스냅숏을
옮기고, 남은 것만 다시 번역한다.

세그먼트마다 "스냅숏을 기록한 규칙의 세대"를 state에 적어 옛 세그먼트만 옛 규칙으로
판정하는 방법도 있다. 새 번역에는 자동으로 적용되지만 state의 모든 새 세그먼트에 필드가
하나 늘고 두 규칙을 세그먼트 단위로 섞어 판정해야 한다. 프로젝트가 한 번 켜는 옵션이 이미
있는 관례이고 state를 바꾸지 않으므로 옵션을 택한다. 새 프로젝트는 처음부터 켠다
(체크리스트).

## 3. 번역된 Verso 제목의 태그

### 원인

Verso는 `tag`가 없는 절의 내부 태그를 제목 글자에서 만들고 ASCII가 아닌 글자를 모두 `_`로
바꾼다. 한국어 제목은 글자 수가 같으면 같은 태그가 되어 빌드가 "Duplicate tag"로 실패한다.
파서는 번역된 `#doc` 제목에 `tag`를, `tag := none`인 절에 순번 태그를, 번역된 모든 제목에
`file`을 넣지만, 원문이 `tag`를 아예 쓰지 않은 절에는 태그를 넣지 않았다. 원문의 모든 절에
`tag`나 `tag := none`이 있는 책(*Functional Programming in Lean*, *Theorem Proving in Lean*)
에서는 드러나지 않는다.

### 결정

재구성(`heading_metadata_splices`)은 번역된 제목 가운데 자기 `tag` 필드가 없는 것에
`tag := "<문서 태그>--<slug>"`를 넣는다. 옵션은 없다.

- **문서 태그**는 `#doc` 제목의 메타데이터에 원문이 적은 `tag` 값이고, 없으면 파서가
  `#doc` 제목에 넣는 `yeokja-doc-<소스 경로 해시>`다. 원문의 문서 태그는 Verso가 책 안에서
  겹치지 않기를 요구하고, 생성 태그는 경로마다 다르므로 접두사는 책 안에서 겹치지 않는다.
- **slug**는 `file`에 쓰는 것과 같다: 원문 제목 글자에서 만든 소문자 kebab-case
  (`english_heading_slug`). 원문 제목에 ASCII 글자·숫자가 없으면(`` # `⊤` ``) `section`이다.
- 한 문서에서 같은 slug가 다시 나오면 둘째부터 `-2`, `-3`…을 붙인다. 만든 태그가 문서에
  이미 적힌 태그와 같으면 다음 번호로 넘어간다.
- 번호는 태그가 없는 모든 제목이 받는다. 번역되지 않은 제목은 태그를 쓰지 않을 뿐 번호는
  차지하므로, 제목 하나를 더 번역해도 다른 제목의 태그가 바뀌지 않는다.
- 원문이 적은 `tag`(문자열)는 그대로 둔다. `tag := none`은 지금처럼
  `yeokja-part-<해시>-<순번>`으로 바뀐다. `#doc` 제목의 태그 규칙도 그대로다.
- 메타데이터 블록이 없으면 `%%%\nfile := "…"\ntag := "…"\n%%%`를 제목 다음 줄에 넣고,
  있으면 블록 끝에 없는 필드만 `file`, `tag` 순으로 더한다.

### 근거

- 태그는 원문에서만 만들어지므로 번역이 바뀌어도 같고, ASCII이며, 문서 태그가 책 안에서
  유일한 한 책 안에서 유일하다.
- `<장 태그>--<slug>`(같은 slug에는 번호)는 sf-in-lean이 조립 단계 스크립트로 붙여 빌드를
  통과시킨 꼴이다. 그 책의 장은 모두 파일 이름과 같은 `tag`를 원문에 적어 두었으므로 파서가
  내는 결과가 스크립트가 내던 결과와 바이트 단위로 같다(427개 제목).
- 항상 켜도 기존 Verso 프로젝트에는 변화가 없다. fp-lean과 tpil은 번역된 제목이 모두
  원문 `tag`나 `tag := none`을 가지므로 재구성 결과가 바이트 단위로 같다.
- 번역되지 않은 제목은 원문 그대로이므로 Verso의 자동 태그도 원문과 같다. 건드리지 않는다.

## 4. 번역을 쓴 모델의 기록

### 원인

`AGENTS.md`는 프로젝트 README에 "`state/**/*.yeokja.json`에 실제로 기록된" 모델을 적으라고
하지만 state에는 `translated_at`만 있고 모델이 없다. 실제 모델은 `yeokja.toml`의 git
이력과 타임스탬프를 견주어 추정해야 했다.

### 결정

세그먼트마다 `translated_by`를 기록한다.

```json
"translated_at": "2026-12-13T14:27:53.072264Z",
"translated_by": {
  "provider": "claude_code",
  "model": "claude-opus-5-5"
},
```

- `provider`는 번역 시점의 `[provider] type`, `model`은 `[provider] model`이다(모델이 빈
  문자열이면 `model`을 쓰지 않는다). `translate`와 `fuse`가 번역을 저장할 때 적는다.
- 모델이 쓰지 않은 번역은 `provider`가 예약값이고 `model`이 없다. 번역할 글자가 없어
  원문을 그대로 둔 세그먼트는 `source`, 검수 서버에서 사람이 고친 세그먼트는 `manual`이다.
- 필드는 선택이다. 없는 세그먼트는 읽으면 `None`이고 저장할 때 쓰지 않으므로, 기존 state
  파일은 그대로 유효하고 다시 써도 바이트가 같다. 상태 판정(`compute_status`)은 이 필드를
  보지 않는다.
- 번역이 그대로 넘어가는 곳은 필드도 함께 넘긴다: reconcile, 이름이 바뀐 파일의 입양,
  `glossary adopt --prefer`의 이전 번역 복원(이전 state의 값, 없으면 없음).
  `evaluate --audit --repair`와 `glossary adopt`의 스냅숏 갱신은 번역이 아니므로 건드리지
  않는다.
- 세그먼트 단위로 두는 이유: provider 설정이 바뀐 뒤에도 기존 번역은 다시 번역되지 않으므로
  한 파일 안에 여러 모델의 번역이 섞인다.

읽는 길은 `yeokja status <경로> --models`다. 보통의 출력 뒤에 저장된 번역을 쓴 쪽별로
세그먼트 수와 `translated_at`의 첫날·마지막 날을 적는다. 기록이 없는 번역은
`unrecorded`로 맨 끝에 모은다.

```text
Translated by:
  claude_code / claude-opus-5-5      412  2026-12-14 .. 2026-12-15
  source                               9  2026-12-14 .. 2026-12-14
  unrecorded                        7732  2026-12-13 .. 2026-12-13
```

`--models`가 없으면 `status`의 출력은 지금과 같다.

### 기록이 없는 세그먼트

이 필드가 생기기 전의 번역은 `unrecorded`로 남는다. 코어는 이를 채우지 않는다: 추정한
출처를 실제 기록과 같은 자리에 쓰면 둘을 구별할 수 없다. 그런 세그먼트의 모델은 지금처럼
`git log -p -- projects/<name>/yeokja.toml`의 provider 변경 시각과 `--models`가 보여 주는
`unrecorded`의 날짜 범위를 견주어 확인한다.

## 5. 검증

- 단위 테스트: 각 절의 재현 사례를 먼저 실패시키고 구현한다.
- `.github/pages-projects.json`의 모든 프로젝트와 sf-in-lean에서, `rebuild-translations.sh`의
  각 분기가 쓰는 소스 인자로 `status --check`를 변경 전·후 바이너리로 돌려 출력과 종료
  코드가 같아야 한다.
- 같은 소스 인자로 `evaluate --mechanical-only`를 전후로 돌려 달라진 보고를 본다.
- fp-lean, tpil, sf-in-lean의 사본에서 state로 `ko/`를 전후 바이너리로 재구성해 견준다.
  fp-lean과 tpil은 같아야 하고, sf-in-lean은 `tag` 줄만 늘어야 한다.
- `cargo test --workspace`, `cargo clippy --workspace --all-targets`.

## 6. 설정 예

```toml
[project]
source_lang = "en"
target_lang = "ko"
glossary_emphasis = true
```
