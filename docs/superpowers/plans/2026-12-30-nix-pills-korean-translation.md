# Nix Pills 한국어 번역 구현 plan

spec: `docs/superpowers/specs/2026-12-30-nix-pills-korean-translation-design.md`

1. 원문 서브모듈을 `4df9718`에 고정한다(`shallow = true`).
2. `projects/nix-pills/`에 `yeokja.toml`, `glossary.toml`, 안내 오버레이, 빌드
   스크립트를, `nix/projects/nix-pills.nix`에 devShell을 둔다.
3. 한 장을 시험 번역해 구조와 문체를 확인한 뒤 전체를 번역한다.
4. `terms build --dry-run` → `terms build` → `terms.toml` 검토 →
   `glossary adopt --prefer HEAD` → 남은 세그먼트 번역.
5. `status --check`, `evaluate --mechanical-only`, devShell 안의
   `yeokja build html`, 브라우저 확인.
6. README와 공유 배선(`pages-projects.json`, `stage-pages.sh`,
   `rebuild-translations.sh`, `LICENSE.md`, `site/index.html`)을 추가한다.
7. 기존 프로젝트 전체의 재구성과 `.github/scripts` 단위 테스트를 확인한다.
