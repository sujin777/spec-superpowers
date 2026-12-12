<!-- spec-superpowers:begin -->
## 실행 원칙 (Superpowers 연동)

이 조항은 Spec Kit의 모든 단계(specify, plan, tasks)와 구현 단계에 적용된다.

### I. 테스트 우선 (NON-NEGOTIABLE)
모든 구현 작업은 실패하는 테스트로 시작한다. `/speckit.tasks`로 만든 작업 목록에는
구현 작업마다 그보다 앞선 테스트 작업이 있어야 한다.

### II. 원인 분석 우선
버그와 테스트 실패는 원인을 분석하기 전에 고치지 않는다.

### III. 단일 실행 계획
`specs/NNN-*/tasks.md`가 유일한 실행 계획이다. 별도의 계획 문서를 만들지 않는다.
구현은 `/speckit.implement`가 아닌 `spec-driven-execution` 스킬로 진행한다.

### IV. 명세 동기화
구현 중 명세와 다른 결정은 `specs/NNN-*/deltas.md`에 기록하고, 머지 전에
`spec.md`·`plan.md`에 반영한다. 반영되지 않은 delta가 있으면 머지할 수 없다 (`ssp check --stage done`으로 검사).

### V. 작업 단위 리뷰
작업 하나는 서브에이전트 하나가 맡고, 끝나면 코드 리뷰를 통과해야 체크할 수 있다.

### VI. 수용 기준 추적성
`spec.md`의 모든 수용 기준은 하나 이상의 자동화된 테스트로 검증된다.
<!-- spec-superpowers:end -->
