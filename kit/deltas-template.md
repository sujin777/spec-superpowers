# Spec Deltas — NNN-feature-name

구현 중 명세(spec.md / plan.md)와 다르게 결정한 내용을 기록한다.
머지 전에 모든 항목이 "반영됨"이어야 한다 (`ssp check --stage done`이 검사한다).

- 추가: `ssp delta add --feature NNN --task T012 --target "spec.md › US2" --change "..." --reason "..."`
- 반영 표시: spec.md/plan.md를 고친 뒤 `ssp delta resolve --feature NNN <번호>`

| # | 날짜 | 관련 작업 | 대상 문서·섹션 | 변경 내용 | 이유 | 상태 |
|---|------|-----------|----------------|-----------|------|------|
