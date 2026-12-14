# Software Foundations in Lean 한국어 번역

[Software Foundations in Lean](https://github.com/plclub/sf-in-lean)(Mike Hicks, Benjamin C.
Pierce와 SF-in-Lean 팀)의 **비공식 한국어 기계 번역** 프로젝트입니다. 세 권 — 논리적
기초(Logical Foundations), 호어 논리(Hoare Logic), 타입 시스템(Type Systems) — 의 산문을
한국어로 옮기고, 원문과 같은 Verso/Lean 빌드로 학생용 HTML을 만듭니다.

[yeokja](https://github.com/yeokja/yeokja)와 함께 Anthropic 사의 `claude-opus-5-5` 모델을
활용하여 번역되었으며 학습을 모두 비허용한 상태로 작업하였습니다.

원저자와 SF-in-Lean 프로젝트가 만들거나 검토하거나 승인한 번역이 아니며, 사람이 전체를
감수하지 않았습니다. 원문 프로젝트는 책의 산문에 AI가 쓴 글을 받지 않으므로
(`upstream/CONTRIBUTING.md`의 AI policy) **이 번역과 관련된 것은 무엇도 원문 저장소로 보내지
않습니다.** 번역 오류는 [yeokja 저장소](https://github.com/yeokja/yeokja/issues)에 알려 주십시오.

## 라이선스와 변경 고지

- 원문은 Apache License 2.0으로 배포됩니다(`upstream/LICENSE`, `upstream/NOTICE`). 이 한국어판은
  원문의 산문을 한국어로 옮기고 화면 문구를 바꾼 2차적 저작물이며 같은 라이선스를 따릅니다.
  빌드 산출물에 원문의 `LICENSE`와 `NOTICE`를 그대로 싣고, 각 권 Preface 첫머리와 목차 쪽,
  모든 쪽의 끝 문구에 변경 사실과 비공식 기계 번역임을 밝힙니다.
- 원문은 Benjamin C. Pierce 외의 원작 [Software Foundations](https://softwarefoundations.cis.upenn.edu/)
  (Rocq)를 Lean으로 옮긴 저작물이고, 원작은 별도의 라이선스(MIT)로 배포됩니다. 원문 저장소에는
  그 사본이 없으므로 <https://softwarefoundations.cis.upenn.edu/lf-current/LICENSE>의 본문을
  `overlay/LICENSE-software-foundations`에 그대로 두고 산출물에 함께 싣습니다.
- 원문은 `upstream/` 서브모듈의 고정된 커밋으로 추적합니다.

## 범위

- 번역: 세 권의 모든 장과 `Credits.lean`의 제목·문단·목록 항목. 학생용 HTML에 나오지 않는
  블록(`terse`, `instructors`, `hide`, `dev`, 풀이)의 산문도 번역 상태에 들어 있습니다. 파서가
  공식 span을 그대로 따르기 때문입니다.
- 번역하지 않음: Lean 코드와 그 주석, `display`·verbatim 블록 안의 글, 역할의 코드와 참조 키,
  지시문 인자, 사람 이름, 문헌 제목, 시리즈 이름 Software Foundations.
- 빌드하지 않음: `solutions`·`terse`·`grading` 변형. 연습 문제를 풀 Lean 파일은 원문
  저장소에서 받습니다.

## 구조와 처리 방식

`fp-lean`·`tpil`과 같은 공식 Verso AST 추출기(`../fp-lean/tools/VersoSpans.lean`)를 씁니다. 각
Lean 파일의 `#doc` 본문을 원문이 고정한 Verso revision의 `Verso.Parser.document`로 파싱해
번역할 byte range만 `verso-spans.json`에 기록합니다.

```text
upstream/            원문 저장소 (읽기 전용 git submodule)
state/               번역 상태 (*.yeokja.json, 진실의 원천)
ko/                  state에서 재구성되는 번역 출력 (커밋하지 않음)
overlay/             목차 쪽(index.html)과 원작 Software Foundations의 MIT 고지
patches/             화면 문구와 권 이름을 한국어로 바꾸는 패치
scripts/             manifest 갱신, 조립 트리 손질, 빌드, 범위·사이트 검사
verso-spans.json     공식 Verso 파서가 낸 번역 span manifest
build/tree/          원문과 번역을 겹친 일회용 빌드 트리 (커밋하지 않음)
build/lake/          Lake 작업 디렉터리. 조립을 다시 해도 남아 증분 빌드에 쓰임 (커밋하지 않음)
dist/site/           완성된 HTML: index.html, lf/, hl/, ts/ (커밋하지 않음)
yeokja.toml          번역·조립·빌드 설정
glossary.toml        한국어 용어집
terms.toml           `yeokja terms build`가 만든 프로젝트 용어 기준
```

조립 단계(`yeokja.toml`의 `[derive]`):

1. 트리의 `.lake`를 `build/lake`로 잇습니다.
2. `patches/korean-ui.patch`가 연습 문제·퀴즈·개발자 노트의 화면 문구와 `{volumeName}[]`가 찍는
   권 이름을 한국어로 바꿉니다. 권장 인용(`:::citation`)은 원문 제목 그대로입니다.
3. `scripts/prepare_tree.py`가 `HL/Slang.lean`을 번역된 `TS/Slang.lean`으로 잇고(원문에서 두
   권이 같은 파일을 링크로 나눠 씀), `{deftech}`·`{tech}`에 원문의 참조 키를 붙이고,
   `:::details "…"`의 요약 문구를 옮기고, 각 권 Preface 첫머리에 고지를 넣습니다.

## 사용법

저장소 루트에서 CLI를 빌드한 뒤 이 디렉터리에서 실행합니다. Lean 툴체인은 Nix devShell이
제공합니다.

```sh
cargo build --release --manifest-path ../../Cargo.toml -p yeokja-cli
python3 scripts/check_scope.py
../../target/release/yeokja status --check upstream
../../target/release/yeokja translate upstream
nix develop path:../../nix#sf-in-lean -c ../../target/release/yeokja build html
```

- 번역문을 고칠 때는 `ko/`가 아니라 `state/`의 `translation` 필드를 고칩니다.
- `build html`은 세 권을 Lean으로 검사하며 빌드한 뒤 `scripts/check_site.py`로 쪽 목록, 로컬
  링크와 앵커, 쪽별 구조 개수(`scripts/site-baseline.json`과 비교), 고지, `lang="ko"`, 사람
  이름 철자, 라이선스 파일을 확인합니다.
- 장 제목 `Module: Subtitle`의 콜론 앞은 Lean 모듈 이름이라 옮기지 않습니다. `yeokja.toml`의
  `prompt_template`이 이 규칙을 모델에 주고 `scripts/check_scope.py`가 `state/`에서 확인합니다.

## 원문을 올릴 때

1. `upstream` 서브모듈을 새 커밋에 고정합니다.
2. `nix develop path:../../nix#sf-in-lean -c ./scripts/update-verso-spans.sh`로 manifest를 다시
   만듭니다.
3. `python3 scripts/check_scope.py`로 새 장, 새 `#doc` 없는 모듈(`yeokja.toml`의 `exclude`),
   새 `:::details` 요약 문구(`scripts/prepare_tree.py`의 표)를 확인합니다.
4. `yeokja translate upstream`으로 바뀐 세그먼트를 번역합니다.
5. `nix develop path:../../nix#sf-in-lean -c ../../target/release/yeokja build baseline`으로
   `scripts/site-baseline.json`을 다시 만든 뒤 `build html`을 돌립니다.
   `patches/korean-ui.patch`가 적용되지 않으면 바뀐 `SFLMeta/` 파일에 맞춰 고칩니다.
