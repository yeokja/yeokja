# Software Foundations in Lean 한국어 번역 설계

이슈: yeokja/yeokja#21

## 목표

[`plclub/sf-in-lean`](https://github.com/plclub/sf-in-lean)(Software Foundations in Lean,
Apache-2.0)의 세 권 — Logical Foundations(LF), Hoare Logic(HL), Type Systems(TS) — 을 고정된
원문으로 삼아 yeokja로 영어 → 한국어로 번역하고, 원문과 같은 Verso/Lean 빌드로 만든 학생용
(`student`) HTML을 GitHub Pages `sf-in-lean/`(<https://yeokja.moreal.dev/sf-in-lean/>)에
배포한다.

완료 상태는 다음 조건을 모두 만족해야 한다.

- 원문 저장소가 `projects/sf-in-lean/upstream` 서브모듈로
  `712dd01e1b4b4ff8956368ce9a995c2d4b892055`에 고정되어 있다.
- `verso-spans.json`이 원문이 고정한 Verso(`8ac48ddeafdfb6ec7ee3a16c3fcf8c545f6f7c22`)의
  공식 파서 `Verso.Parser.document`로 만든 것이다.
- 번역 범위의 모든 세그먼트가 번역 상태이고 `yeokja status --check upstream`이 통과한다.
- `yeokja evaluate --mechanical-only upstream`에 남은 항목이 모두 확인된 오탐이다.
- 번역을 겹친 트리에서 `sfl-lf`·`sfl-hl`·`sfl-ts`의 `student` 빌드가 오류 없이 끝나고
  (책 전체가 Lean으로 검사된다), `scripts/check_site.py`가 통과한다.
- 모든 쪽에 비공식 기계 번역임이 드러나고, 산출물에 원문의 `LICENSE`·`NOTICE`와 원작
  Software Foundations의 MIT 고지가 실려 있다.
- Pages 배포 배선, 랜딩 페이지 항목, `LICENSE.md` 표, README 출처 표기가 갖춰져 있다.

## 조사 결과

- **저작자.** Mike Hicks와 Benjamin C. Pierce가 이끄는 SF-in-Lean 팀(`Credits.lean`). 원작
  Software Foundations(Rocq)의 Logical Foundations와 Programming Language Foundations를 Lean으로
  옮긴 저작물이다.
- **라이선스.** Apache-2.0. 근거는 `LICENSE`(전문), `NOTICE`("Copyright 2025-2026 The
  Software Foundations in Lean contributors"와 원작이 "its own separate license terms"로
  배포된다는 문장), `README.md`의 License 절, `lakefile.toml`의 `license = "Apache-2.0"`이다.
  코드와 산문을 가르지 않고, 파일별 예외가 없다. `old/`에는 원작의 Rocq `.v` 파일이 있으나
  책의 일부가 아니다.
- **원작의 라이선스.** 원작은 MIT 문면으로 배포된다. 원문 저장소에는 그 사본이 없으므로
  <https://softwarefoundations.cis.upenn.edu/lf-current/LICENSE>의 본문을 그대로
  `overlay/LICENSE-software-foundations`에 둔다(`plf-current/LICENSE`와 바이트가 같다). 저작권
  줄은 "Copyright (c) 2026"이고 저작권자 이름이 없다. 문면을 고치거나 보태지 않는다.
- **원문의 AI 정책.** `CONTRIBUTING.md`는 책의 산문에 AI가 쓴 글을 받지 않는다. 라이선스
  조건은 아니지만, 이 번역은 기계 번역이므로 원문 쪽으로 가는 것이 없어야 하고(번역 PR·이슈를
  보내지 않는다) 독자가 원문 팀의 글로 오해하지 않아야 한다.
- **형식.** Verso(Manual 장르). 장마다 `.lean` 파일 하나이고 `#doc (Manual) "제목" =>` 뒤가
  본문이다. 권 루트 `LF.lean`·`HL.lean`·`TS.lean`은 `{include LF.Basics}` 줄만 가지며,
  `Credits.lean`은 각 권의 Preface가 `{include 2 Credits}`로 싣는다. `HL/Slang.lean`은
  `../TS/Slang.lean`을 가리키는 링크다(같은 장이 두 권에 실린다). `#doc`이 없는 모듈은
  `LF/Scratch.lean`, `LF/CustomTactics.lean`, `TS/AttributeDecls.lean`, `TS/StlcCommon.lean`,
  `Bib.lean`이다.
- **프로젝트 문법(`SFLMeta/`).** 지시문 `full`·`terse`·`instructors`·`hide`·`ignore`·`dev`·
  `solution`·`quiz`·`quizSolution`·`exercise`·`details`·`citation`·`epigraph`, 코드 블록
  `lean`·`display`·`leanOutput`·`recall`·`bnf`, 역할 `{name}`·`{tactic}`·`{lean}`·
  `{ref "Tag"}[글자]`·`{volumeName}[]`·`{volumeNumber}[]`·`{leanVersion}[]`·`{deftech}`·
  `{tech}`·`{citet}`·`{citep}`. 수식과 그림 파일은 없다.
- **변형.** 빌드는 권마다 `student`(본문 전체, 풀이 생략)·`solutions`·`terse`(강의용 요약)·
  `grading` 네 변형을 낸다. `student`에서는 `terse`·`instructors`·`hide`·`ignore` 블록과 풀이가
  나오지 않고, `dev` 노트는 긴급도가 `NOW`인 것만 남는다.
- **툴체인.** `lean-toolchain`은 `leanprover/lean4:v4.34.0`, Verso는 `v4.34.0-patch1`
  (`8ac48dde…`). 공유 추출기 `projects/fp-lean/tools/VersoSpans.lean`이 이 조합에서 고치지
  않고 컴파일되어 돈다.
- **빌드.** `lake build sfl-lf sfl-hl sfl-ts` 뒤 `lake env .lake/build/bin/sfl-<권> student`가
  `_out/<권>/student/html`(Verso 다중 쪽 HTML)과 `_out/<권>/student/lean`(추출한 연습 문제용
  Lean 프로젝트)을 내고, 실행 파일이 추출한 프로젝트에서 `lake build`를 한 번 더 돌려 검사한다.
  모든 쪽 끝에 찍히는 문구는 `SFL_BUILD_STAMP` 환경 변수에서 오고, 없으면 작업 디렉터리에서
  `git rev-parse`를 부른다.
- **분량.** Verso 문서 31개, 공식 span 5,566개(문단 4,347, 목록 항목 757, 제목 461, 인용 1),
  세그먼트 8,153개.

## 범위

- **번역.** 세 권의 모든 장과 `Credits.lean`의 산문: 장·절 제목, 문단, 목록 항목, 인용.
  `student` HTML에 나오지 않는 `terse`·`instructors`·`hide`·`dev`·풀이 블록의 산문도 번역한다.
  `verso` 파서는 공식 span을 그대로 따르고 지시문 이름으로 span을 고르는 기능이 없다. 공식
  manifest에서 span을 덜어 낸 사본을 만들면 "공식 파서가 본 그대로"라는 보증이 깨지고, 번역을
  비워 두면 `status --check`가 통과하지 않는다. 전체의 약 6분의 1을 더 번역하는 비용으로
  manifest를 손대지 않고 원문 갱신 때 덜어 낼 범위를 다시 맞추는 일도 없앤다.
- **번역하지 않음.** 모든 코드 블록(`lean`·`display`·`leanOutput`·`bnf`와 이름 없는 블록)과
  그 안의 주석·비형식 증명, 역할의 코드와 키(`{lean}`…, `{ref "Tag"}`), 지시문 인자(연습 문제
  이름, `gradeTheorem` 식별자), `tag`·`file` 메타데이터, `{include …}`, Lean 식별자와 택틱 이름,
  사람 이름, 문헌 제목, 시리즈 이름 Software Foundations, 언어 이름 `Imp`. Lean 주석과 verbatim
  블록의 영어 글은 tpil·fp-lean과 같게 원문 그대로 두고, 고지에 그 사실을 적는다.
- **범위 밖.**
  - `solutions`·`terse`·`grading` 변형과 추출한 Lean 프로젝트(`_out/<권>/student/lean`).
    독자용은 `student` HTML 하나다. 연습 문제를 풀 Lean 파일은 원문 저장소에서 받도록 목차
    쪽이 안내한다.
  - 저장소 문서(`README.md`, `CONTRIBUTING.md`, `STYLE-*.md` 등), `old/`, `proofread/`,
    `gradescope/`, `Bib.lean`(서지 데이터).

## 접근 방식

### 1. 공식 span manifest

`scripts/update-verso-spans.sh`는 tpil의 것과 같은 구조다. book 루트가 원문 루트이고, 대상은
`Credits.lean`, 권 루트 셋, `LF/`·`HL/`·`TS/` 바로 아래의 정규 파일 가운데 `#doc`을 가진 것이다
(`find -type f`가 `HL/Slang.lean` 링크를 빼고, `#doc` 검사가 일반 Lean 모듈을 뺀다). 원문
루트에서 `lake build Verso` 뒤 `lake env lean --run`으로 fp-lean의 추출기를 돌린다. 추출기는
`Verso.Doc.Concrete`에만 기대므로 프로젝트 사본을 두지 않는다. Verso나 원문을 올린 뒤에는
번역 상태를 보기 전에 다시 만든다.

### 2. `yeokja.toml`

- 소스는 `parser = "verso"`, `parser_manifest = "verso-spans.json"`이다. 권 루트와
  `Credits.lean`은 파일마다 소스 하나(`pattern`은 중괄호 묶음을 읽지 않는다), 권 디렉터리는
  `*.lean`에 `exclude`로 `#doc` 없는 모듈과 `HL/Slang.lean`을 뺀다. 파서는 manifest에 없는
  파일을 거부하므로 원문에 새 모듈이 생기면 조용히 빠지지 않고 실패한다.
- `verso` 파서에는 인라인 태그를 켤 수 없다.
- **프롬프트.** `[provider].prompt_template`은 기본 프롬프트의 규칙(마크업과 인라인 코드 보존,
  GFM 경고 마커 보존, Verso 역할 머리 보존과 조사 앞 강조 `*…*`, 합쇼체)을 그대로 옮기고 장
  제목 규칙 하나를 더한 것이다. 장 제목은 `Module: Subtitle` 꼴이고 콜론 앞은 Lean 모듈
  이름(파일 이름이자 본문이 "`Lists` 장"처럼 가리키는 이름)이므로 그대로 두고 부제만 옮긴다.
  규칙 없이는 모델이 `Lists`·`Tactics`·`Automation`처럼 일반 낱말로도 읽히는 이름을 옮긴다.
  용어집의 전체 세그먼트 항목으로 제목마다 번역을 박아 두는 방법은 원문에 장이 생길 때마다
  항목을 더해야 하므로 쓰지 않는다. 템플릿은 기본 프롬프트의 사본이므로 코어의 기본 규칙이
  바뀌면 손으로 맞춰야 한다. `scripts/check_scope.py`가 `state/`의 장 제목 번역이 모듈 이름을
  지키는지 확인한다.
- provider `claude_code`/`claude-opus-5-5`, `concurrency = 6`, `glossary_plurals = true`,
  `glossary_emphasis = true`, `auto_evaluate`, `max_retries = 3`. `glossary_emphasis`는
  `{deftech}_typing context_`처럼 밑줄 강조에 붙은 용어에도 용어집을 적용한다. 이 책은 용어를
  정의하는 자리를 거의 모두 그렇게 쓰므로, 끄면 정의하는 자리만 용어집을 벗어난다.

### 3. 용어집

기존 Lean 프로젝트(tpil, fp-lean, mil)와 같은 번역어를 쓴다: 증명(proof), 정리(theorem),
보조정리(lemma), 택틱(tactic), 명제(proposition), 가설(hypothesis), 하위 목표(subgoal), 귀납
가설(induction hypothesis), 귀납적 타입(inductive type), 생성자(constructor), 패턴 매칭,
타입 클래스, 다형성, 암시적 인자, 증명 항, 논리곱·논리합·함의, 존재·전칭 한정자, 배중률,
증명 보조기(proof assistant), 연습 문제(exercise).

이 책에서 새로 정하는 것:

- 호어 논리(Hoare logic), 호어 삼중쌍(Hoare triple), 사전 조건·사후 조건, 최약 사전 조건,
  루프 불변식.
- **단언(assertion).** tpil의 용어 기준은 "주장"이지만 거기서는 일반 낱말이다. 이 책의
  assertion은 프로그램 상태에 대한 술어라는 호어 논리의 기술 용어이고, "주장"은 claim·
  statement의 번역과 겹치므로 따로 구분되는 "단언"으로 둔다.
- 연산 의미론(operational semantics), 작은 걸음(small-step)·큰 걸음(big-step), 서브타이핑,
  서브타입, 타입 시스템, 타입 부여 관계(typing relation), 타입 문맥(typing context), 추론
  규칙, 단순 타입 람다 대수, 자유 변수·묶인 변수, 정규형, "타입이 올바"(well-typed; 어간까지만
  두어 활용형을 모두 허용).
- **연습 문제 등급.** 본문의 advanced·optional은 화면 레이블(`patches/korean-ui.patch`)과 같은
  심화·선택으로 둔다. advanced는 일반 뜻으로 쓰인 곳("advanced undergraduates" 등)을
  `except`로 뺀다. optional은 이 책에서 일반 뜻으로 쓰여도 "선택"으로 옮겨지므로 예외가 없다.
- **장 이름 Preface.** 본문이 장을 가리킬 때도 제목과 같은 "머리말"이다.
- **원작의 권 제목.** Credits가 가리키는 Rocq판의 Logical Foundations·Programming Language
  Foundations도 논리적 기초·프로그래밍 언어 기초로 옮긴다. 같은 이름을 이 책의 권 제목으로는
  옮기고 원작 제목으로는 영어로 두면 한 문단 안에서 표기가 갈린다.
- **Part II.** Hoare2의 제목은 "2부"다(Hoare의 "1부"와 짝). "Part I"은 항목으로 두지 않는다.
  복수형 규칙(`glossary_plurals`)이 "part is"를 같은 용어로 읽기 때문이다.
- **권 제목.** 다른 Verso 프로젝트처럼 제목을 옮긴다: 논리적 기초(Logical Foundations), 호어
  논리(Hoare Logic), 타입 시스템(Type Systems). 뒤의 둘은 본문 용어와 같은 낱말이라 영어로
  두면 용어집과 부딪친다. 시리즈 이름 Software Foundations(와 Software Foundations in Lean)는
  원작과 원문 프로젝트를 가리키는 고유 이름이므로 옮기지 않는다.
- goal, term, evidence, progress, preservation, substitution, derivation처럼 일상어로도 쓰이는
  낱말은 손으로 용어집에 넣지 않는다. 첫 번역 뒤 `yeokja terms build`가 쓰임을 보고 정하고,
  검토에서 일상어 쓰임에 `except`를 둔다.

### 4. 조립 트리

base는 `upstream`, overlay는 `ko`(`require_base`)와 `overlay`(목차 쪽 `index.html`, 원작 MIT
고지)다. 단계는 다음 순서다.

1. **Lake 작업 디렉터리를 트리 밖으로.** 트리의 `.lake`를 `build/lake`를 가리키는 링크로
   바꾼다. 트리는 조립할 때마다 새로 만들어지므로 이렇게 해야 Verso와 바뀌지 않은 모듈을 다시
   빌드하지 않는다. `update-verso-spans.sh`가 원문 서브모듈에 남긴 `.lake`가 트리에 파일별
   링크로 들어와 빌드가 서브모듈 안으로 쓰는 일도 없어진다.
2. **`patches/korean-ui.patch`.** 번역 세그먼트가 아닌 화면 문구를 옮긴다: 연습 문제 상자의
   "Exercise"와 "Advanced"·"Optional"·"Manually graded", 퀴즈의 "Quiz"·"Show solution", 개발자
   노트 레이블. `{volumeName}[]`가 찍는 권 이름은 `Volume.koreanName`을 더해 한국어 제목으로
   바꾸되 `Volume.name`은 그대로 둔다. 권장 인용(`:::citation`의 BibTeX)이 `name`을 쓰고,
   인용은 원문을 가리켜야 하기 때문이다.
3. **`scripts/prepare_tree.py`.**
   - `HL/Slang.lean`을 트리 안의 `../TS/Slang.lean`으로 다시 잇는다. base 링크는 원문
     서브모듈의 영어 파일로 풀리므로, 그대로 두면 HL 권의 그 장만 영어로 나온다.
   - `{deftech}`·`{tech}`에 `(key := "원문 표시 문구")`를 붙인다. Verso는 표시 문구를 기본
     키로 쓰므로 번역하면 정의와 참조가 끊긴다. 키는 `state/`의 세그먼트에서 원문과 번역의
     역할을 종류별로 나온 순서대로 짝지어 얻는다. 표를 손으로 두지 않으므로 번역 문장이
     바뀌어도 따라가고, 번역이 역할을 빠뜨리면 실패한다. 한 세그먼트에 같은 종류의 역할이
     둘 이상인 곳(`TS/Stlc.lean`의 두 문장)은 번역이 그 순서를 지켜야 하므로 번역 뒤에 눈으로
     확인한다.
   - `:::details "…"`의 요약 문구(지시문 인자라 번역 세그먼트가 아님, 고유 23종)를 표에 따라
     옮긴다. 표에 없는 문구가 나오면 실패한다.
   - 각 권 Preface의 메타데이터 블록 바로 뒤에 고지 문단을 넣는다. 번역된 파일에 패치를 대면
     번역 문장이 바뀔 때마다 패치가 깨지므로 스크립트로 넣는다.

### 5. 비공식 기계 번역 표시

원문 팀의 글로 오해할 여지를 없애는 것이 조건이므로 세 곳에 둔다.

- **모든 쪽.** `SFL_BUILD_STAMP`를 "비공식 한국어 기계 번역 · 원문 plclub/sf-in-lean
  <개정> · yeokja로 번역"으로 지정한다. 원문 빌드가 이 문구를 모든 쪽 끝에 찍는다. 개정은
  빌드 때 서브모듈에서 읽는다.
- **각 권 Preface 첫머리.** 기계 번역이며 원저자와 SF-in-Lean 프로젝트가 만들거나 검토하거나
  승인하지 않았다는 것, 정확한 내용은 원문을 따르라는 것, 오류는 원문 저장소가 아니라 yeokja
  저장소에 알리라는 것, 원문의 저작자·라이선스와 가한 변경(산문 번역, 화면 문구).
- **목차 쪽(`overlay/index.html`).** 같은 고지, 세 권으로 가는 링크, `LICENSE`·`NOTICE`·
  `LICENSE-software-foundations` 링크.

### 6. 빌드와 검사

`build.html`은 `lake build sfl-lf sfl-hl sfl-ts` 뒤 권마다 `sfl-<권> student`를 돌리고,
`_out/<권>/student/html`을 `site/<권>`으로 옮기고, 목차 쪽과 `LICENSE`·`NOTICE`·
`LICENSE-software-foundations`를 `site/`에 복사한 뒤 `scripts/check_site.py`를 돌린다. 책이
Lean으로 검사되므로 번역이 역할이나 코드 참조를 망가뜨리면 빌드가 실패한다.

`scripts/check_site.py`의 실패 조건:

- 권마다 기대한 장 쪽이 없다(원문의 `file :=` 이름 그대로, 대소문자까지).
- 로컬 링크의 대상 파일이 없거나, 대상에 없는 앵커를 가리키는 링크가 원문 사이트보다 많다.
  (Verso는 장 쪽의 맨 위 제목에 id를 두지 않아 목차의 `Basics/#Basics` 같은 링크는 원문에서도
  앵커가 없다. 번역된 절의 id는 파서가 쓰는 `tag := "장--slug"`에서 온다.)
- 쪽 목록이나 쪽별 구조 개수(제목 단계별, 절, 코드 블록, 연습 문제, 퀴즈, 접는 상자, 표,
  목록 항목)가
  `scripts/site-baseline.json`과 다르다. 기준은 번역을 겹치지 않은 원문을 같은 조립 단계와
  같은 빌드로 만든 사이트에서 잰 것이며(`build.baseline` 대상이 다시 만든다), 원문 서브모듈을
  올리면 다시 만든다.
- 장 쪽 산문의 한글 글자 수가 원문 산문의 라틴 글자 수의 0.15배에 못 미친다(번역이 빠진
  채 영어가 실림). 쪽 끝 문구가 없거나, Preface에 고지가 없다.
- `<html>`에 `lang="ko"`가 없는 쪽이 있다. Verso는 `lang`을 쓰지 않고 `<html>` 태그는 Verso의
  테마 코드가 찍으므로(원문 저장소의 `SFLMeta`가 아니라 의존성), `build_site.sh`가 만든 쪽의
  첫 `<html>`을 `<html lang="ko">`로 바꾼다. 태그가 기대한 꼴이 아니면 빌드가 실패한다.
- `Credits`에 나오는 사람 이름이 원문 철자 그대로 있지 않다.
- `LICENSE`·`NOTICE`·`LICENSE-software-foundations`가 원문·고정한 문면과 바이트가 다르다.

`scripts/check_scope.py`는 모델도 Lean도 부르지 않고 범위를 확인한다: 권 루트가 싣는 장이
모두 manifest에 있는지, manifest에 없는 `.lean`이 `exclude`에 적혀 있는지, `HL/Slang.lean`이
여전히 링크인지, `details` 요약이 모두 표에 있는지, 참조하는 모듈 이름이 대소문자까지 실제
파일과 같은지, `state/`의 장 제목 번역이 콜론 앞 모듈 이름을 그대로 두는지. `rebuild-translations.sh`의 분기가 재구성 전에 부른다.

### 7. 배포

- `nix/projects/sf-in-lean.nix`: tpil과 같은 셸(`elan`, `git`, `curl`, `python3`, CA 번들).
  `nix/flake.nix`가 디렉터리를 스캔하므로 따로 등록할 것이 없다.
- `.github/pages-projects.json`: `project = "sf-in-lean"`, `target = "html"`,
  `artifact = "dist-sf-in-lean"`, `artifact_path = "projects/sf-in-lean/dist"`. 문구의 개정은
  `git rev-parse`만 쓰므로 `unshallow`가 필요 없고, 중첩 서브모듈도 없다.
- `stage-pages.sh`: `dist-sf-in-lean`의 `site`를 `sf-in-lean/`에 올린다.
- `rebuild-translations.sh`: `check_scope.py` → `status --check upstream` → `translate
  upstream`. 확인을 먼저 하므로 CI가 provider를 부르지 않는다.
- `LICENSE.md` 표에 `sf-in-lean | Apache-2.0`.

## 위험

- **원문 변동.** TS 권은 초안이고 원문이 활발히 바뀐다. 서브모듈을 올리면 manifest, 사이트
  기준, `details` 표, UI 패치가 함께 움직여야 하며, 각각 어긋나면 실패하도록 되어 있다.
- **빌드 시간.** 세 권의 정교화와 추출한 프로젝트 세 개의 빌드가 CI에서 캐시 없이 돈다.
- **영어로 남는 글.** Lean 주석, `display` 블록의 문장, verbatim 블록의 비형식 증명(TS 권에
  몇 곳)은 영어다.
- **한글 제목과 Verso의 태그.** Verso는 태그 없는 절의 내부 태그를 제목 글자에서 만들고
  ASCII 밖의 글자를 모두 `_`로 바꾸므로, 한글 제목끼리 태그가 겹치면 빌드가 "Duplicate tag"로
  실패한다. `verso` 파서가 번역된 제목에 `tag := "장--slug"`를 쓰는 것에 기대며, 영어를 그대로
  둔 가짜 번역으로는 드러나지 않고 실제 한글 제목에서만 드러나는 문제다.
- **번역 모델 기록.** `translated_by`가 생기기 전에 번역된 세그먼트는 `yeokja status upstream
  --models`에 `unrecorded`로 나온다. 이 프로젝트의 `[provider]`는 처음부터
  `claude_code`/`claude-opus-5-5` 하나였으므로 그 세그먼트도 같은 모델의 번역이다.
