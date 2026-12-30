# Nix Pills 한국어 번역

[NixOS/nix-pills](https://github.com/NixOS/nix-pills)의 mdBook 책 *Nix Pills*
(Luca Bruno 외)의 본문(`pills/**/*.md`) 전체를
[yeokja](https://github.com/yeokja/yeokja)의 `claude_code` provider로 한국어로
번역합니다. Anthropic 사의 `claude-opus-5-5` 모델을 활용하여 번역되었으며
학습을 모두 비허용한 상태로 작업하였습니다.
원문은 `upstream` 서브모듈 커밋 `4df971884fa974c49b944ba648f2e48a82404c84`로
고정하고, 번역문은 `state/`에 저장합니다. `ko/`, `build/`, `dist/`는 다시
생성할 수 있는 산출물입니다.

## 범위

- 번역 대상: `upstream/pills/**/*.md` 22개 파일(`SUMMARY.md` 포함). 저장소
  루트의 `README.md`는 책에 나오지 않으므로 제외합니다.
- 코드 블록과 터미널 출력, 인라인 코드, URL은 원문을 보존합니다.
- Nix, Nixpkgs, NixOS, stdenv 같은 이름과 `derivation`은 영문으로 두고, 장을
  부르는 pill은 "알약"으로 옮깁니다. 용어집은 `glossary.toml`, 프로젝트 용어
  기준은 `terms.toml`에 있습니다.
- 원문은 2014~2015년에 쓴 글이라 일부 명령과 출력이 현재 Nix와 다를 수
  있습니다. 번역은 원문을 그대로 따릅니다.
- 영어판이 함께 내는 EPUB은 만들지 않습니다.

## 번역과 검증

저장소 루트에서 실행합니다. 번역하려면 인증된 Claude Code CLI가 필요합니다.

```sh
git submodule update --init projects/nix-pills/upstream
cargo build --release -p yeokja-cli
target/release/yeokja -C projects/nix-pills translate upstream/pills
target/release/yeokja -C projects/nix-pills status --check upstream/pills
target/release/yeokja -C projects/nix-pills evaluate --mechanical-only upstream/pills
```

## HTML 빌드와 Pages

Nix devShell이 mdbook과 python3 툴체인을 제공합니다.

```sh
cd projects/nix-pills
nix develop path:../../nix#nix-pills -c ../../target/release/yeokja build html
```

HTML은 `dist/site/`에 생성됩니다. 빌드는 영어 원본과 한국어판을 함께 만들고,
원문의 영어 제목 앵커를 한국어 페이지에 보존합니다
(`scripts/preserve_anchors.py`). 인쇄용 `print.html`은 장마다 앵커 이름을
구분해 합치고(`scripts/build_print.py`), 원문에 없던 깨진 로컬 링크가 생기면
`scripts/check_links.py`가 빌드를 실패시킵니다. 원문의 `linkcheck2` 렌더러는
외부 사이트를 네트워크로 검사하므로 건너뜁니다.

Deploy Pages 워크플로는 `upstream/pills` 전체의 미번역 여부를 검사한 뒤 커밋된
번역 상태로 `ko/`를 재구성해 빌드합니다. `dist-nix-pills` 산출물을 Pages의
`nix-pills/`에 배치합니다.

## 라이선스

원문은 CC BY-SA 4.0이며 번역문에도 같은 라이선스가 적용됩니다. 라이선스 전문은
`upstream/LICENSE`에 있으며 배포 사이트에도 `LICENSE.txt`로 함께 싣습니다. 모든
쪽 위에는 원문 출처와 기계 번역임을 알리는 안내(`overlay/ko/theme/header.hbs`)가
있습니다.
