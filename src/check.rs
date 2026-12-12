//! Stage gates for spec-driven execution.

use crate::parse;
use crate::workspace::{Feature, Workspace};
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Stage {
    /// 구현 시작 전: 명세가 갖춰졌는가
    Start,
    /// 머지 전: 작업과 명세 동기화가 끝났는가
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Pass,
    Info,
    Warn,
    Fail,
}

#[derive(Debug)]
pub struct Finding {
    pub level: Level,
    pub msg: String,
    pub details: Vec<String>,
}

#[derive(Default)]
struct Report(Vec<Finding>);

impl Report {
    fn push(&mut self, level: Level, msg: impl Into<String>) -> &mut Finding {
        self.0.push(Finding {
            level,
            msg: msg.into(),
            details: Vec::new(),
        });
        self.0.last_mut().unwrap()
    }
}

const MAX_DETAILS: usize = 10;

fn details<I: IntoIterator<Item = String>>(items: I) -> Vec<String> {
    let all: Vec<String> = items.into_iter().collect();
    let extra = all.len().saturating_sub(MAX_DETAILS);
    let mut out: Vec<String> = all.into_iter().take(MAX_DETAILS).collect();
    if extra > 0 {
        out.push(format!("… 외 {extra}개"));
    }
    out
}

pub fn run(ws: &Workspace, f: &Feature, stage: Stage) -> Result<Vec<Finding>> {
    let mut r = Report::default();

    let spec = f.read("spec.md")?;
    let plan = f.read("plan.md")?;
    let tasks = f.read("tasks.md")?;
    for (name, content, hint) in [
        ("spec.md", &spec, "/speckit.specify"),
        ("plan.md", &plan, "/speckit.plan"),
        ("tasks.md", &tasks, "/speckit.tasks"),
    ] {
        match content {
            Some(_) => r.push(Level::Pass, format!("{name} 있음")),
            None => r.push(
                Level::Fail,
                format!("{name} 없음 — {hint} 를 먼저 실행하세요"),
            ),
        };
    }

    let mut criteria = 0;
    if let Some(spec) = &spec {
        criteria = parse::count_acceptance(spec);
        if criteria == 0 {
            r.push(
                Level::Fail,
                "spec.md에 수용 기준이 없습니다 (Given/When/Then 시나리오 또는 '수용 기준' 섹션)",
            );
        } else {
            r.push(Level::Pass, format!("수용 기준 {criteria}개"));
        }
        let unclear = parse::count_clarifications(spec);
        if unclear > 0 {
            r.push(
                Level::Fail,
                format!("spec.md에 미해결 [NEEDS CLARIFICATION] {unclear}개 — /speckit.clarify 를 실행하세요"),
            );
        }
    }

    if let Some(tasks) = &tasks {
        let ts = parse::parse_tasks(tasks);
        let done = ts.iter().filter(|t| t.done).count();
        let total = ts.len();
        if total == 0 {
            r.push(Level::Fail, "tasks.md에 체크박스 작업(- [ ])이 없습니다");
        } else {
            match stage {
                Stage::Start => {
                    r.push(Level::Pass, format!("작업 {done}/{total} 완료"));
                    if done == total {
                        r.push(Level::Warn, "모든 작업이 이미 완료 상태입니다");
                    }
                }
                Stage::Done if done == total => {
                    r.push(Level::Pass, format!("작업 {total}개 모두 완료"));
                }
                Stage::Done => {
                    r.push(
                        Level::Fail,
                        format!("미완료 작업 {}개 ({done}/{total})", total - done),
                    )
                    .details = details(ts.iter().filter(|t| !t.done).map(|t| t.text.clone()));
                }
            }
        }
    }

    match f.read("deltas.md")? {
        None if stage == Stage::Start => {
            r.push(
                Level::Info,
                "deltas.md 없음 — 명세와 다른 결정이 생기면 `ssp delta add` 로 기록하세요",
            );
        }
        None => {
            r.push(Level::Pass, "명세 변경 기록 없음");
        }
        Some(s) => {
            let ds = parse::parse_deltas(&s);
            let open: Vec<_> = ds.iter().filter(|d| !d.resolved()).collect();
            if open.is_empty() {
                r.push(Level::Pass, format!("명세 변경 {}건 모두 반영됨", ds.len()));
            } else {
                let level = if stage == Stage::Done {
                    Level::Fail
                } else {
                    Level::Warn
                };
                r.push(
                    level,
                    format!(
                        "미반영 명세 변경 {}건 — spec.md/plan.md에 반영 후 `ssp delta resolve`",
                        open.len()
                    ),
                )
                .details = details(
                    open.iter()
                        .map(|d| format!("#{} {} — {}", d.num(), d.cell(3), d.cell(4))),
                );
            }
        }
    }

    if !ws.constitution_has_principles() {
        r.push(
            Level::Warn,
            "constitution에 실행 원칙이 없습니다 — `ssp install` 을 실행하세요",
        );
    }

    if stage == Stage::Done && criteria > 0 {
        r.push(
            Level::Info,
            format!("수용 기준 {criteria}개 각각에 대응하는 통과 테스트를 매핑표로 보고하세요 (자동 검사 불가)"),
        );
    }

    Ok(r.0)
}
