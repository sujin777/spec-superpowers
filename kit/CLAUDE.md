<!-- spec-superpowers:begin -->
# 개발 워크플로우: Spec Kit × Superpowers

Spec Kit은 **무엇을/왜**(spec, plan, tasks), Superpowers는 **어떻게 제대로**(TDD, 디버깅, 리뷰, 검증)를 맡는다.

## 0단계: 작업 크기를 먼저 판정하고 사용자에게 알린다

| 크기 | 기준 | 경로 |
|---|---|---|
| **S** | 버그 수정, 1~2개 파일, 동작 명세 변경 없음 | Superpowers만: systematic-debugging → test-driven-development → verification-before-completion |
| **M** | 기존 기능 확장, 수용 기준이 몇 개 추가됨 | 간단한 `/speckit.specify`(수용 기준 중심) → `/speckit.tasks` → `spec-driven-execution` |
| **L** | 새 기능, 여러 모듈, 새 API·데이터 모델 | 아래 전체 흐름 |

판단이 애매하면 한 단계 큰 쪽을 선택하고, 사용자가 원하면 낮춘다.

## 전체 흐름 (L)

1. **brainstorming** (Superpowers) — 대화로 요구사항 구체화. 결과물은 계획이 아니라 다음 단계의 입력이다.
2. `/speckit.specify` → `/speckit.clarify` — `spec.md` 확정 (수용 기준 필수)
3. `/speckit.plan` — 기술 설계
4. `/speckit.tasks` → `/speckit.analyze` — 작업 분해와 일관성 검사
5. **spec-driven-execution** 스킬 — worktree, 서브에이전트, TDD, 리뷰, 명세 동기화, 완료 검증, 마무리

## 사용하지 않는 것 (중복 방지)

- Superpowers **writing-plans / executing-plans** → `tasks.md`가 그 역할을 한다
- Spec Kit **`/speckit.implement`** → `spec-driven-execution`이 대체한다

## 항상 지킬 것

- 테스트 없이 구현 코드를 쓰지 않는다.
- 명세와 다르게 구현했다면 `ssp delta add`로 `specs/NNN-*/deltas.md`에 기록한다.
- 진행 상황은 `ssp status`, 단계 점검은 `ssp check <기능> --stage start|done`으로 확인한다.
- "완료"는 테스트를 실제로 실행한 결과를 확인한 뒤에만 말한다.
<!-- spec-superpowers:end -->
