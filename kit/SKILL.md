---
name: spec-driven-execution
description: Use when implementing a feature that has Spec Kit artifacts (specs/NNN-*/tasks.md). Executes tasks.md with Superpowers discipline - git worktree isolation, one subagent per task, TDD, code review per task, spec-delta tracking, and verification against spec.md acceptance criteria before completion.
---

# Spec-Driven Execution (Spec Kit × Superpowers)

Spec Kit 산출물을 **유일한 기준**으로 삼고, Superpowers의 실행 규율로 구현한다.
이 스킬은 `/speckit.implement`와 Superpowers `writing-plans`를 대체한다. 둘 다 사용하지 않는다.

점검은 `ssp` CLI로 한다 (`cargo install --git https://github.com/sujin777/spec-superpowers`).
`ssp`가 없으면 아래 각 단계의 점검 항목을 직접 파일을 읽어 확인한다.

## 1. 시작 조건 (하나라도 실패하면 중단)

1. 대상 기능을 정한다. `ssp status`로 목록을 보고, 여러 개면 사용자에게 어느 것인지 묻는다.
2. `ssp check <기능> --stage start`를 실행한다. 종료 코드가 0이 아니면 **중단**하고 출력을 그대로 보고한다.
   이 명령은 spec.md·plan.md·tasks.md 존재, 수용 기준 존재, 미해결 `[NEEDS CLARIFICATION]`을 검사한다.
3. `/speckit.analyze`를 실행(또는 최근 결과 확인)한다. CRITICAL 이슈가 있으면 중단하고 보고한다.

## 2. 격리 환경

- **using-git-worktrees** 스킬로 기능 브랜치 worktree를 만든다 (브랜치명은 기능 디렉터리명과 동일, 예: `003-user-auth`).
- 기준선 테스트를 실행해 깨끗한 상태인지 확인한다. 이미 실패하는 테스트가 있으면 사용자에게 보고하고 진행 여부를 묻는다.

## 3. 실행 루프 (작업마다 반복)

**subagent-driven-development** 스킬을 따르되, 계획 문서는 `tasks.md`를 사용한다.

각 작업에 대해:

1. **컨텍스트 구성** — 서브에이전트에 넘길 것:
   - 작업 ID와 설명 (tasks.md의 해당 줄)
   - 관련 수용 기준 (spec.md에서 해당 User Story 부분)
   - 관련 설계 (plan.md, data-model.md, contracts/ 중 해당 부분)
   - constitution의 실행 원칙
2. **구현** — 서브에이전트는 **test-driven-development** 스킬을 따른다.
   실패하는 테스트 → 최소 구현 → 리팩터. 테스트 없이 구현하지 않는다.
3. **실패 처리** — 테스트가 예상과 다르게 실패하면 **systematic-debugging** 스킬로 원인부터 분석한다. 추측으로 고치지 않는다.
4. **리뷰** — **requesting-code-review** 스킬로 리뷰를 받는다. 리뷰 지적은 **receiving-code-review** 스킬에 따라 검토 후 반영한다.
5. **체크** — 리뷰를 통과하면 `tasks.md`의 해당 줄을 `- [x]`로 바꾸고 커밋한다.
6. **명세 차이 기록** — 구현 중 명세와 다른 결정을 내렸다면(API 형태 변경, 범위 축소/확대, 새 제약 발견 등) 즉시 기록한다:
   `ssp delta add --feature <기능> --task T012 --target "spec.md › US2" --change "무엇이 바뀌었나" --reason "왜"`
   명세를 조용히 무시하지 않는다.

병렬 처리: `[P]` 표시 작업은 서로 다른 파일을 다룰 때만 동시에 실행한다. 순서 의존 작업은 반드시 순차 실행한다.

중대한 명세 문제(수용 기준끼리 모순, 구현 불가능)를 발견하면 루프를 멈추고 사용자에게 보고한다. `/speckit.clarify` 재실행을 제안한다.

## 4. 명세 동기화

`ssp delta list --feature <기능>`으로 미반영 항목을 보고, 각각을 spec.md / plan.md에 반영한 뒤
`ssp delta resolve --feature <기능> <번호>`로 표시한다.

## 5. 완료 조건

**verification-before-completion** 스킬을 따르며, 아래를 **실제 명령 실행 결과로** 확인한 뒤에만 "완료"라고 말한다:

- [ ] `ssp check <기능> --stage done` 통과 (모든 작업 체크, 미반영 델타 없음)
- [ ] 전체 테스트 통과 (실행 출력 확인)
- [ ] `spec.md`의 수용 기준마다 대응하는 통과 테스트가 있음 — 기준 → 테스트 이름 매핑표를 작성해 보고
- [ ] `/speckit.analyze` 재실행 결과 CRITICAL/HIGH 이슈 없음

하나라도 실패하면 완료가 아니다. 무엇이 남았는지 보고한다.

## 6. 마무리

**finishing-a-development-branch** 스킬로 넘어간다. PR 설명에는 다음을 포함한다:
- 기능 디렉터리 경로 (`specs/NNN-*/`)
- 수용 기준 → 테스트 매핑표
- 반영된 명세 변경 요약 (`ssp delta list` 기준)
