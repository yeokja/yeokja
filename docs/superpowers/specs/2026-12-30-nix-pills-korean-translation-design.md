# Nix Pills 한국어 번역 설계

이슈: yeokja/yeokja#22

## 목표

[`NixOS/nix-pills`](https://github.com/NixOS/nix-pills)의 *Nix Pills*(Luca Bruno
외, CC BY-SA 4.0)를 고정된 원문으로 삼아 본문 전체를 한국어로 번역하고, mdBook
HTML을 GitHub Pages `nix-pills/`에 배포한다. 완료 조건은 다음과 같다.

- 원문이 `projects/nix-pills/upstream` 서브모듈로
  `4df971884fa974c49b944ba648f2e48a82404c84`에 고정되어 있다.
- `yeokja status --check upstream/pills`가 통과하고
  `yeokja evaluate --mechanical-only upstream/pills`에 실제 결함이 없다.
- 한국어 빌드가 성공하고, 영어 빌드에 없던 깨진 로컬 링크·앵커가 없다.
- Pages 배선, 랜딩 카드, `LICENSE.md` 표, README 출처 표기가 갖춰져 있다.

## 조사 결과

- **라이선스.** `LICENSE`가 CC BY-SA 4.0 전문이다. 커밋 `89e5624`가 기존 기여자
  전원의 동의(원문 이슈 #36)를 근거로 추가했다. 예외 표기는 없다.
- **형식.** 표준 mdBook 책이다. 수식, 각주, 이미지, include, GFM 경고 표시가
  없다. 안내 상자는 빈 줄로 본문과 구분된 `<div class="info">`라 안쪽 산문이
  그대로 세그먼트가 된다. `book.toml`에는 옛 URL redirect 21개와 `linkcheck2`
  렌더러가 있다.
- **규모.** Markdown 22개(`SUMMARY.md` 포함), 27,476단어, 세그먼트 1,785개.
- **적합성.** `markdown` 파서가 건너뛰는 구간은 코드 펜스, 터미널 출력을 담은
  `<pre>` 두 곳, 안내 상자 안의 코드뿐이다. 코어 변경은 필요 없다.
- **파일럿.** `08-generic-builders.md` 88세그먼트를 번역해 기계 평가 0건, 구조
  보존과 합쇼체를 확인했다.

## 범위

- 번역: `upstream/pills/**/*.md` 전체.
- 번역하지 않음: 코드 블록과 터미널 출력, 인라인 코드, URL, 저장소 `README.md`.
- 영어 EPUB 빌드(`mdbook-epub`와 후처리)는 재현하지 않는다. 산출물은 HTML
  하나다.

## 결정

1. **용어.** `nix-dev`·`zero-to-nix` 용어집과 맞춘다(`derivation`은 영어 그대로,
   스토어, 클로저, 속성 집합). 책 이름 *Nix Pills*는 그대로 두고, 장을 부르는
   `pill`은 "알약"으로 옮긴다.
2. **빌드.** `linkcheck2`는 외부 사이트를 네트워크로 검사하므로 환경 변수로
   `optional` 처리해 건너뛴다. 원문 `book.toml`은 고치지 않는다. 로컬 링크는
   `check_links.py`가 영어 빌드와 비교해 검사한다.
3. **앵커.** 영어 제목 앵커를 `preserve_anchors.py`가 한국어 쪽에 보존한다.
   인쇄용 쪽은 `build_print.py`가 장별로 앵커를 구분해 다시 만든다. 세 스크립트는
   `rust-api-guidelines`의 것에서 가져왔다.
4. **라이선스 고지.** CC BY-SA 4.0의 출처·변경 표시는 모든 쪽 위의
   안내(`overlay/ko/theme/header.hbs`)로 하고, 라이선스 전문을 사이트에 함께
   싣는다. 번역물도 CC BY-SA 4.0이다.

## 위험

- 원문은 2014~2015년 글이라 일부 명령과 출력이 현재 Nix와 다르다. 번역은 원문을
  따르고 내용을 고치지 않는다.
