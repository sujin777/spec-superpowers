# spec-superpowers (`ssp`)

[Spec Kit](https://github.com/github/spec-kit)(명세 기반 개발)과 [Superpowers](https://github.com/obra/superpowers)(에이전트 실행 규율)를 **역할을 나눠** 함께 쓰기 위한 Rust CLI입니다.

| 담당 | 도구 |
|---|---|
| 무엇을/왜: `spec.md`, `plan.md`, `tasks.md` | Spec Kit |
| 어떻게 제대로: worktree, TDD, 디버깅, 리뷰, 완료 검증 | Superpowers |
| 둘을 잇는 실행 단계 + 단계 점검 | `spec-driven-execution` 스킬 + `ssp` |

## 왜 필요한가

| 단점 | 보완 |
|---|---|
| Superpowers: 명세가 남지 않음 | Spec Kit 명세가 PR과 함께 남음 |
| Spec Kit: 구현 품질을 보장하지 않음 | 모든 작업이 TDD·서브에이전트 리뷰·완료 검증을 거침 |
| Spec Kit: 명세와 코드가 어긋남 | 구현 중 변경을 `deltas.md`에 기록, 반영 전에는 `ssp check --stage done` 실패 |
| 둘 다: 계획 문서 중복 | `tasks.md`가 유일한 실행 계획 (`writing-plans`, `/speckit.implement` 미사용) |
| 둘 다: 절차가 무거움 | 작업 크기(S/M/L)에 따라 경로 선택 |

## 설치

```bash
cargo install --git https://github.com/sujin777/spec-superpowers
```

대상 프로젝트에서:

```bash
specify init --here --ai claude   # 1) Spec Kit 초기화 (먼저!)
ssp setup                         # 2) git init + 연동 키트 + Superpowers 플러그인 + 점검
```

`ssp setup`은 다음을 순서대로 처리합니다.

1. git 저장소가 아니면 `git init` (worktree 격리에 필요)
2. 연동 키트 설치 (`ssp install`과 같음)
3. Superpowers가 없으면 `claude plugin marketplace add obra/superpowers-marketplace` → `claude plugin install superpowers@superpowers-marketplace` 실행
4. `ssp doctor`로 최종 점검

플러그인을 설치한 뒤에는 **Claude Code 세션을 새로 열어야** 스킬이 보입니다.

> Spec Kit은 `ssp`보다 **먼저** 초기화하세요. `specify init`이 constitution 파일을 템플릿으로 덮어쓸 수 있습니다. 순서가 바뀌었다면 `specify init` 후 `ssp install --force`를 실행하면 원칙 블록이 다시 들어갑니다.

무엇이 빠졌는지만 보려면 `ssp doctor`를 실행하세요.

`ssp install`이 설치하는 것 (모든 파일이 바이너리에 내장):

| 경로 | 내용 | 방식 |
|---|---|---|
| `.claude/skills/spec-driven-execution/SKILL.md` | 연결 스킬 | 파일 (수정돼 있으면 `--force` 없이는 건드리지 않음) |
| `.specify/memory/constitution.md` | 실행 원칙 6개 | 마커 블록 추가 (기존 내용 보존) |
| `CLAUDE.md` | S/M/L 판정과 흐름 규칙 | 마커 블록 추가 (기존 내용 보존) |
| `.specify/templates/deltas-template.md` | 명세 변경 기록 양식 | 파일 |

여러 번 실행해도 안전하고, `--dry-run`으로 미리 볼 수 있으며, `ssp uninstall`로 원래대로 되돌립니다.

## 워크플로우

| 크기 | 기준 | 경로 |
|---|---|---|
| S | 버그 수정, 1~2개 파일 | Superpowers만 (debugging → TDD → verification) |
| M | 기존 기능 확장 | 간단한 spec → tasks → `spec-driven-execution` |
| L | 새 기능, 여러 모듈 | 전체 흐름 |

L 전체 흐름:

1. **brainstorming** (Superpowers)
2. `/speckit.specify` → `/speckit.clarify`
3. `/speckit.plan`
4. `/speckit.tasks` → `/speckit.analyze`
5. `ssp check --stage start` 통과 확인
6. **spec-driven-execution** — worktree → 작업마다 서브에이전트 + TDD + 리뷰 → 명세 변경은 `ssp delta add`
7. `ssp check --stage done` 통과 + 수용 기준 → 테스트 매핑 + `/speckit.analyze`
8. **finishing-a-development-branch**

Claude Code에는 "spec-driven-execution으로 구현해줘"라고 요청하면 됩니다.

## 명령어

```text
ssp setup [경로] [--no-plugin] [--force]   git init + 키트 + Superpowers + 점검을 한 번에
ssp doctor [경로]                          사전 조건 점검 (빠진 것이 있으면 종료 코드 1)
ssp install [경로] [--force] [--dry-run]   키트 설치
ssp uninstall [경로] [--force] [--dry-run] 키트 제거
ssp status                                 기능별 작업 진행·미반영 델타·수용 기준 수
ssp check [기능] [--stage start|done]      단계 점검 (실패 시 종료 코드 1)
ssp delta add -f <기능> --change .. --reason .. [--task T012] [--target "spec.md › US2"]
ssp delta list -f <기능> [--open]
ssp delta resolve -f <기능> <번호>
```

`기능`은 전체 이름(`003-user-auth`), 번호 접두사(`003`) 또는 경로로 지정합니다. 생략하면 `$SPECIFY_FEATURE` → 현재 git 브랜치 → 기능이 하나뿐이면 그것 순서로 정합니다.

### `check`가 보는 것

| 항목 | start | done |
|---|---|---|
| spec.md / plan.md / tasks.md 존재 | 실패 | 실패 |
| 수용 기준 (Given/When/Then 줄 또는 "수용 기준"/"Acceptance" 섹션 목록) 1개 이상 | 실패 | 실패 |
| 미해결 `[NEEDS CLARIFICATION]` | 실패 | 실패 |
| 미완료 작업 (`- [ ]`) | 정보 | 실패 |
| 미반영 명세 변경 (deltas.md) | 경고 | 실패 |
| constitution 실행 원칙 설치 여부 | 경고 | 경고 |

코드 블록과 HTML 주석 안의 내용은 무시합니다. "수용 기준마다 테스트가 있는지"는 자동으로 판단할 수 없어 안내만 출력합니다.

### `doctor`가 보는 것

| 항목 | 필수 | 판단 기준 |
|---|---|---|
| git 저장소 | ✓ | `git rev-parse --is-inside-work-tree` |
| Spec Kit 초기화 | ✓ | `.specify/scripts/` 또는 `.specify/templates/spec-template.md` |
| 연동 키트 | ✓ | 스킬 파일 + CLAUDE.md·constitution 블록 |
| Claude Code CLI | | `claude --version` |
| Superpowers 플러그인 | ✓ | `~/.claude/plugins/installed_plugins.json` (또는 `$CLAUDE_CONFIG_DIR`)의 `superpowers@…` |

종료 코드: `0` 통과, `1` 점검 실패, `2` 사용 오류(프로젝트·기능을 찾지 못함 등).

## 개발

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

키트 파일 원본은 `kit/`에 있고 빌드할 때 바이너리에 포함됩니다.

## 참고

스킬·명령어 이름은 2026년 중반 기준의 Spec Kit / Superpowers를 따릅니다. 이름이 바뀌었다면 `kit/SKILL.md`를 맞춰 주세요.

## 라이선스

MIT
