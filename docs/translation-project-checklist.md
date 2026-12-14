# 번역 프로젝트 추가 체크리스트

새 `projects/<name>/` 번역 프로젝트를 추가할 때 기존 프로젝트들에서 반복적으로
나타난 단계를 정리한 것입니다. 이 문서는 새 프로젝트를 만들지는 않습니다 —
규모가 있는 추가 작업은 `docs/superpowers/`의 design spec → implementation plan
워크플로를 따르고(예: `docs/superpowers/specs/2026-08-30-devguide-korean-translation-design.md`
와 그 짝인 `plans/` 문서 참고), 이 체크리스트는 그 spec/plan을 쓸 때 빠뜨리기
쉬운 항목을 확인하는 용도로 씁니다.

## 1. 원문 고정

- 원문을 `projects/<name>/upstream` 서브모듈로 추가하고 특정 커밋에 고정합니다
  (`.gitmodules`에 등록).
- 얕은 클론이 링크 검증이나 `sphinx-last-updated-by-git` 같은 도구와 충돌하지
  않는지 확인합니다.

## 2. `yeokja.toml`

- `[[sources]]`로 파서·패턴·출력 경로를 지정합니다. 필요하면 `[[tables]]`로
  번역 제외 컬럼을 지정합니다 (`yeokja inspect`, `yeokja coverage`로 먼저
  확인). CSV 원문(`parser = "csv"`)도 첫 행을 열 이름으로 삼아 같은 규칙으로 번역할
  열을 고릅니다. bookdown/R Markdown은 `parser = "rmarkdown"`이고, 인라인 R 인자
  (`` `r HideExample('1.1', 'Show Example Solution')` ``)는 `inline_code_captures`
  정규식의 캡처 그룹만 번역합니다(설계는
  `docs/superpowers/specs/2026-10-25-rmarkdown-parser-design.md`). Bikeshed 명세
  (`Markup Shorthands: markdown yes`)는 `parser = "bikeshed"`이고 자동 링크
  `[=term=]`·절 참조 `[[#id|text]]`는 표시 글자만, `<pre class=metadata>`는
  `Abstract:`만 번역하며, 바뀐 `<dfn>`에는 `lt=`가 붙습니다(설계는
  `docs/superpowers/specs/2026-10-30-bikeshed-parser-design.md`).
- MkDocs 사이트(`parser = "mkdocs"`)는 `mkdocs.yml`의 `markdown_extensions`를 보고 소스
  옵션을 맞춥니다. `pymdownx.arithmatex`가 없으면 `math = false`(기본값 `true`; 끄면
  `$`가 수식 구분자가 아니라 글자로 읽히고 수식 보존 검사도 돌지 않습니다), `def_list`가
  있으면 `definition_lists = true`(기본값 `false`; 용어 줄과 `:   ` 정의가 따로
  세그먼트가 되고 표시와 줄 구조는 원문 그대로 남습니다). 두 옵션은 `mkdocs` 전용이며,
  `[[sources]]`의 모르는 키는 설정 오류입니다(설계는
  `docs/superpowers/specs/2026-11-15-mkdocs-def-list-and-math-option-design.md`).
  admonition·details 머리는 Python-Markdown이 받는 대로 공백 없이 쓴 꼴(`!!!note`,
  `???+tip "제목"`)도 읽으므로 원문을 정규화한 사본을 둘 필요가 없습니다.
- Hugo 사이트(`parser = "hugo"`)는 TOML(`+++`)·YAML(`---`) 프런트매터와 단축 코드만 있는
  줄(`{{< note >}}`, `{{< /note >}}`)을 원문 그대로 두고 본문을 `markdown`과 같게 읽습니다.
  프런트매터에서 번역할 키는 `front_matter_keys = ["title", "description"]`처럼 적은
  것만 번역하며(기본값 없음; `slug`·`aliases` 같은 값은 넣지 않습니다), 번역은 유효한
  TOML/YAML 문자열로 돌아갑니다(설계는
  `docs/superpowers/specs/2026-11-24-hugo-markdown-front-matter-and-link-split-design.md`).
- `[provider]`에 실제로 쓸 provider/model을 명시합니다. 나중에 provider를
  다른 프로젝트와 통일하려고 바꾸더라도, **이미 번역된 세그먼트는 재번역되지
  않는 한 원래 모델의 결과물로 남는다**는 점을 감안해 README 출처 표기 시점에
  실제 이력을 다시 확인해야 합니다 (AGENTS.md 참고).
- 인라인 태그 전송(`inline_tags = true`, 설계는
  `docs/superpowers/specs/2026-09-22-inline-tag-transport-design.md`와 같은 날짜의 1b
  문서)을 켭니다. 켤 수 있는 소스: mdBook처럼 `$` 수식이 없는 CommonMark 렌더러로
  빌드하는 `markdown`·`hugo` 소스, `dollarmath`·`amsmath`를 켜지 않은 `myst` 소스, remark-math
  없이 빌드하는 `mdx` 소스, `rmarkdown` 소스(수식·참조·인용은 원자로 간다), `bikeshed` 소스(자동 링크는 링크 태그, `[[…]]`·`|var|`는 글자), `math = false`인 `mkdocs` 소스(수식을 켠 `mkdocs` 소스에는 켤 수 없습니다). 강조·링크·MyST 역할의 레이블은 태그로 주고받고 문법은
  직렬화기가 쓰므로 조사 앞 강조·코드 스팬 변경·링크 손실 같은 결함이 구조적으로 생기지
  않습니다. XML 어휘 파서(`xhtml`, `cnxml`, `pretext`;
  `docs/superpowers/specs/2026-10-25-xml-vocabulary-profiles-design.md`)는 설정 없이
  언제나 태그로 주고받습니다. 그 밖의 파서에는 아직 켤 수 없고, 커스텀 `prompt_template`을 쓰면
  `{inline_tags}` 자리표시자가 필요합니다(템플릿의 Markdown 강조 규칙 문장은 태그 모드에서
  모델이 보지 않는 문법이므로 자리표시자로 바꿉니다).
- `[derive]`로 upstream 오버레이와 `ko/` 오버레이를 구성합니다.
- `[build.html]`(또는 pdf/epub)에 실제 빌드 명령을 정의합니다.

## 3. 용어집과 평가

- `glossary.toml`로 도메인 용어를 통일합니다.
- 첫 번역을 마친 뒤 `yeokja terms build`로 프로젝트 용어 기준(`terms.toml`)을
  만듭니다. 반복되는 용어와 제목·레이블의 번역어를 모델이 한 번 정하고, 이미 그
  번역어를 쓰는 번역은 그대로 받아들입니다. 먼저 `--dry-run`으로 후보를 보고,
  실행 뒤 출력되는 남은 세그먼트 수와 `terms.toml`을 검토합니다. 잘못 정해진
  번역어는 고치거나 지우고, 형용사 용법처럼 예외가 필요한 곳은 `except`를 둡니다.
  그다음 `yeokja glossary adopt --prefer HEAD`로 다시 받아들이고(용어를 빼거나
  예외를 둔 덕에 이전 번역으로 충분해진 세그먼트는 이전 번역이 되살아납니다), 남은 세그먼트만
  `yeokja translate`로 다시 번역합니다. `glossary.toml`을 손으로 고친 뒤에도
  `glossary adopt`를 먼저 돌립니다. 설계는
  `docs/superpowers/specs/2026-10-06-project-term-base-design.md`를 따릅니다.
- 옮기지 않는 제목(커밋 제목, 글·책 제목) 속의 용어는 `except`로 뺄 필요가 없습니다.
  용어의 출현이 모두 링크 글자·큰따옴표·강조 구간 안에 있고, 용어보다 긴 그 구간이
  번역에 그대로 남아 있으면 용어 검사는 번역어를 요구하지 않습니다. `except`는 다른
  뜻으로 쓰인 낱말(`in the future`, `entry points to`)과, 구분 기호 없이 영어로 남기는
  이름(괄호 안의 약어 풀이, 영어 그대로 두는 제목 세그먼트)에 씁니다.
- 용어는 낱말 단위로 맞습니다. `[project]`에 `glossary_plurals = true`를 두면 용어의
  영어 규칙 복수형(`-s`, `-es`, `-ies`)도 그 용어로 읽으므로 복수형 항목을 따로 둘
  필요가 없고, `terms build`도 복수형 항목을 따로 쓰지 않습니다. 기본값은 `false`입니다.
  이미 번역한 프로젝트에서 켜면 복수형이 새로 맞는 세그먼트가 Glossary stale이 되므로
  `yeokja glossary adopt`로 받아들인 뒤 남은 것만 다시 번역합니다.
- 밑줄 강조 안의 용어(`_typing context_`, `{deftech}_term_`)는 `[project]`에
  `glossary_emphasis = true`를 두어야 맞습니다. 기본값은 `false`이고(`_`를 낱말 글자로
  읽어 `foo_bar` 같은 식별자와 같이 취급), 새 프로젝트는 첫 번역 전에 켭니다. 이미 번역한
  프로젝트에서 켜면 `glossary_plurals`와 같은 절차(`glossary adopt` 뒤 남은 것만 다시
  번역)를 따릅니다. 짝이 없는 밑줄과 글자 사이의 밑줄은 켜도 이름으로 남습니다.
- 용어집을 바꾼 뒤 어느 세그먼트가 어긋나는지는 `yeokja glossary adopt` 다음에
  `yeokja evaluate --mechanical-only`로 봅니다. `evaluate`는 Glossary stale·Context
  changed 세그먼트도 현재 용어집으로 평가하고 로그 줄의 `status`로 구분해 줍니다.
- 번역어를 원어 그대로 두는 쪽으로 바꿀 때는 `glossary adopt`가 이전 번역어에 원어를
  병기한 번역("대형 페이지(huge page)")도 받아들입니다. adopt 뒤 state에서 이전 번역어를
  찾아 남은 세그먼트를 다시 번역합니다.
- `[evaluation]`에서 `auto_evaluate`를 켜고, 필요하면 `style_evaluate`,
  `max_retries`를 조정합니다.
- 번역할 글자가 없는 세그먼트(코드 스팬·URL·숫자와 단위·문장부호뿐인 것)는 provider를
  부르지 않고 원문 그대로 기록됩니다. 프롬프트에 "그대로 복사하라"는 규칙을 둘 필요가
  없습니다.
- 인라인 태그 소스에서 태그가 깨진 응답과 직렬화기가 확인하지 못한 응답은 저장되지
  않고 재시도되며, `max_retries` 뒤에도 남으면 그 세그먼트는 Pending으로 남습니다.
  `translate`를 다시 돌려도 남는 세그먼트는 로그의 "Inline tags rendered unverified"와
  "Inline tags never held"에서 이유를 봅니다.

## 4. README

- 범위, 라이선스(원문 라이선스 보존 방식 포함), 재현 명령(`translate`,
  `status --check`, `build`)을 적습니다.
- 루트 `LICENSE.md`의 번역 프로젝트 표에 원문 라이선스를 한 줄 추가합니다.
  프로젝트를 제거할 때는 그 줄도 지웁니다.
- yeokja와 실제 번역 모델을 언급할 때는 **AGENTS.md의 "번역 프로젝트 README의
  출처 표기 규칙"을 그대로 따릅니다** — yeokja 하이퍼링크, 실제 사용 모델명,
  학습 비허용 고지 문장. 실제 사용 모델은 `yeokja status <소스 경로> --models`가
  세그먼트의 기록(`translated_by`)에서 세어 줍니다.
- `state/`는 커밋 대상(진실의 원천), `ko/`·`build/`·`dist/`는 재구성
  가능한 산출물이므로 `.gitignore`에 추가한다는 점을 명시합니다.

## 5. CI/Pages 배포 배선

배포 대상에 포함하려면 다음 두 곳에 항목을 추가합니다 (`.github/workflows/pages.yml`
상단 주석 참고):

- `.github/pages-projects.json`: `project`, `target`, `artifact`,
  `artifact_path` (필요하면 `unshallow`, `rebuild_daily`) 항목을 추가합니다.
- `.github/scripts/stage-pages.sh`: 새 프로젝트의 스테이징 경로를 추가합니다.
- 빌드 툴체인은 `nix/projects/<name>.nix`의 devShell에 선언합니다(계약은
  `nix/README.md`, 설계는 `docs/superpowers/specs/2026-09-12-nix-devshells-design.md`).
  CI와 로컬 모두 `nix develop path:../../nix#<name> -c ../../target/release/yeokja build <target>`으로
  빌드하므로 `pages.yml`에는 프로젝트별 설치 스텝을 두지 않습니다.
- CI는 번역을 하지 않고 커밋된 `state/`에서 `ko/`를 재구성만 하며,
  `status --check`가 미번역 세그먼트를 발견하면 실패합니다. 배포 전 로컬에서
  `.github/scripts/rebuild-translations.sh <project>`로 같은 과정을 재현해
  검증할 수 있습니다.

## 6. 검증

- `yeokja status --check`로 미번역 세그먼트가 없는지 확인합니다.
- `yeokja evaluate --mechanical-only`(또는 전체 평가)로 기계적 품질을 확인합니다.
  `evaluator="Alignment"` 항목은 번역이 이웃 세그먼트의 내용을 담은 경우(번호
  밀림·중복)이므로 하나씩 확인해, 실제 문제인 세그먼트는 state에서 번역을 지우고
  다시 번역합니다. 대명사를 이름으로 풀어 쓴 경우 같은 오탐도 남을 수 있습니다.
  `evaluator="Format"`의 코드 스팬 변경·괄호 두 겹·괄호 짝 오류와
  `evaluator="Link"`의 Markdown 링크 목적지·코드 참조 링크 누락은 번역 중에는
  자동 재시도 대상이지만, 검사 도입 전에 저장된 번역에는 남아 있을 수 있으므로
  같은 방법으로 지우고 다시 번역합니다. 인라인 태그 소스의
  `evaluator="InlineStructure"`는 번역에 원문보다 많은 인라인 HTML(태그 잔재 `<b>`,
  `</a2>` 포함)·링크·이미지·각주 참조가 있거나, `mkdocs`·`rmarkdown` 소스에서 글자
  대괄호가 링크로 읽히는 경우(`[59:56](top-byte ignore 영역)`)이며, 같은 방법으로 다시
  번역합니다. 번역이 맨 URL에 링크를 건 경우처럼 해롭지 않은 추가도 여기에 나옵니다.
- 빌드 산출물(HTML/PDF/EPUB)의 링크·앵커·경고를 프로젝트별 검증 스크립트나
  빌드 도구의 엄격 모드(예: `--fail-on-warning`)로 확인합니다.

## 7. 파서를 바꾼 뒤

파서가 바뀌면 원문은 그대로여도 세그먼트 모양이 바뀌어 기존 state의 대부분이
`ContextChanged`로 보입니다. `translate`로 바로 밀어붙이면 이웃 수백 세그먼트가
이유 없이 재번역되므로, 대신 `yeokja reconcile`로 state를 새 모양에 옮깁니다.

- `yeokja reconcile <path> --dry-run`으로 파일별 kept/added/dropped/context_hash
  갱신 수를 먼저 확인합니다. 계획에 적을 영향 수치는 이 출력으로 확정합니다.
- 수치가 예상과 맞으면 `yeokja reconcile <path>`로 실제로 state를 옮깁니다.
  원문이 같은 세그먼트는 번역을 그대로 가져가고 `context_hash`만 갱신되며,
  원문 문자열이 새로 생긴 세그먼트(파서가 문장을 다르게 나눈 경우 포함)는
  added로, 짝이 없는 옛 세그먼트는 dropped로 나오고 새 세그먼트는 Pending으로
  남습니다. state 파일이 아직 없는 원문은 건너뜁니다.
- 그 뒤에는 새 세그먼트만 `translate`합니다.
- 원문 서브모듈을 올린 뒤에는 `reconcile`을 쓰지 않습니다 — 그때의
  `ContextChanged`는 실제 문맥 변화일 수 있어, 파서 이관과 같은 방식으로
  일괄 수용하면 진짜 재번역이 필요한 변화를 놓칩니다.
