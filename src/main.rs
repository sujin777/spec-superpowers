//! ssp — Spec Kit × Superpowers integration CLI.

mod check;
mod doctor;
mod install;
mod kit;
mod parse;
mod workspace;

use anyhow::{Context, Result};
use check::{Level, Stage};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use workspace::Workspace;

#[derive(Parser)]
#[command(name = "ssp", version, about = "Spec Kit × Superpowers 연동 도구")]
struct Cli {
    /// 프로젝트 경로 (기본: 현재 디렉터리에서 위로 탐색)
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 연동 키트(스킬, constitution 원칙, CLAUDE.md 규칙, deltas 양식)를 설치
    Install {
        /// 설치할 프로젝트 경로
        #[arg(default_value = ".")]
        target: PathBuf,
        /// 수정된 파일과 이전 버전 블록도 덮어쓰기
        #[arg(long)]
        force: bool,
        /// 바꿀 내용만 보여주고 쓰지 않기
        #[arg(long)]
        dry_run: bool,
    },
    /// 한 번에 준비: git init, 키트 설치, Superpowers 플러그인 설치, 점검
    Setup {
        /// 준비할 프로젝트 경로
        #[arg(default_value = ".")]
        target: PathBuf,
        /// Superpowers 플러그인은 설치하지 않기
        #[arg(long)]
        no_plugin: bool,
        /// 이미 설치된 키트 파일도 최신 버전으로 덮어쓰기
        #[arg(long)]
        force: bool,
    },
    /// 사전 조건 점검: git, Spec Kit, 키트, Claude CLI, Superpowers (빠진 것이 있으면 종료 코드 1)
    Doctor {
        #[arg(default_value = ".")]
        target: PathBuf,
    },
    /// 설치한 키트를 제거
    Uninstall {
        #[arg(default_value = ".")]
        target: PathBuf,
        /// 수정된 키트 파일도 제거
        #[arg(long)]
        force: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// 기능별 진행 상황
    Status,
    /// 단계 점검 (실패 시 종료 코드 1)
    Check {
        /// 기능 (이름, 번호 접두사 또는 경로). 생략 시 현재 브랜치
        feature: Option<String>,
        #[arg(long, value_enum, default_value_t = Stage::Start)]
        stage: Stage,
    },
    /// 구현 중 명세 변경 기록 (deltas.md)
    #[command(subcommand)]
    Delta(DeltaCmd),
}

#[derive(Subcommand)]
enum DeltaCmd {
    /// 명세 변경 추가
    Add {
        #[arg(short, long)]
        feature: Option<String>,
        /// 관련 작업 ID (예: T012)
        #[arg(long)]
        task: Option<String>,
        /// 대상 문서·섹션 (예: "spec.md › US2")
        #[arg(long)]
        target: Option<String>,
        /// 변경 내용
        #[arg(long)]
        change: String,
        /// 변경 이유
        #[arg(long)]
        reason: String,
    },
    /// 명세에 반영했음을 표시
    Resolve {
        #[arg(short, long)]
        feature: Option<String>,
        /// 델타 번호
        num: u32,
    },
    /// 명세 변경 목록
    List {
        #[arg(short, long)]
        feature: Option<String>,
        /// 미반영 항목만
        #[arg(long)]
        open: bool,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("오류: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn workspace(root: &Option<PathBuf>) -> Result<Workspace> {
    Workspace::discover(root.as_deref().unwrap_or(Path::new(".")))
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.cmd {
        Cmd::Install {
            target,
            force,
            dry_run,
        } => {
            let target = workspace::canonical(&target)?;
            println!("설치 대상: {}{}", target.display(), dry_run_note(dry_run));
            print_actions(&install::install(&target, force, dry_run)?);
            println!();
            let missing = print_doctor(&target, true);
            if missing > 0 {
                println!("\n남은 준비 {missing}개 — `ssp setup` 으로 한 번에 처리할 수 있습니다.");
            }
        }
        Cmd::Setup {
            target,
            no_plugin,
            force,
        } => return setup(&workspace::canonical(&target)?, no_plugin, force),
        Cmd::Doctor { target } => {
            let target = workspace::canonical(&target)?;
            println!("점검 대상: {}", target.display());
            if print_doctor(&target, false) > 0 {
                return Ok(ExitCode::from(1));
            }
        }
        Cmd::Uninstall {
            target,
            force,
            dry_run,
        } => {
            println!("제거 대상: {}{}", target.display(), dry_run_note(dry_run));
            print_actions(&install::uninstall(&target, force, dry_run)?);
        }
        Cmd::Status => status(&workspace(&cli.root)?)?,
        Cmd::Check { feature, stage } => {
            let ws = workspace(&cli.root)?;
            let f = ws.resolve(feature.as_deref())?;
            let label = match stage {
                Stage::Start => "시작 점검",
                Stage::Done => "완료 점검",
            };
            println!("■ {} — {label}", f.name);
            let findings = check::run(&ws, &f, stage)?;
            let fails = findings.iter().filter(|x| x.level == Level::Fail).count();
            for x in &findings {
                let mark = match x.level {
                    Level::Pass => "✓",
                    Level::Info => "•",
                    Level::Warn => "!",
                    Level::Fail => "✗",
                };
                println!("  {mark} {}", x.msg);
                for d in &x.details {
                    println!("      - {d}");
                }
            }
            if fails > 0 {
                println!("결과: 실패 ({fails}개 항목)");
                return Ok(ExitCode::from(1));
            }
            println!("결과: 통과");
        }
        Cmd::Delta(cmd) => delta(&workspace(&cli.root)?, cmd)?,
    }
    Ok(ExitCode::SUCCESS)
}

/// Print doctor results. With `only_missing`, passing checks are omitted.
/// Returns the number of failed required checks.
fn print_doctor(dir: &Path, only_missing: bool) -> usize {
    let checks = doctor::run(dir);
    let mut missing = 0;
    for c in &checks {
        let mark = match (c.ok, c.required) {
            (true, _) => "✓",
            (false, true) => "✗",
            (false, false) => "!",
        };
        if c.ok && only_missing {
            continue;
        }
        println!("  {mark} {} {}", pad(c.name, 22, false), c.detail);
        if !c.ok {
            missing += usize::from(c.required);
            for f in &c.fix {
                println!("        → {f}");
            }
        }
    }
    if !only_missing {
        println!(
            "결과: {}",
            if missing == 0 {
                "준비 완료".to_string()
            } else {
                format!("필수 항목 {missing}개 미비")
            }
        );
    }
    missing
}

fn setup(dir: &Path, no_plugin: bool, force: bool) -> Result<ExitCode> {
    println!("준비 대상: {}", dir.display());

    println!("\n[1/3] git 저장소");
    if doctor::is_git_repo(dir) {
        println!("  ✓ 이미 git 저장소입니다");
    } else {
        match doctor::run_tool("git", &["init"], dir) {
            Some(o) if o.status.success() => println!("  ✓ git init 완료"),
            Some(o) => println!(
                "  ✗ git init 실패: {}",
                String::from_utf8_lossy(&o.stderr).trim()
            ),
            None => println!(
                "  ✗ git 을 찾지 못했습니다 — https://git-scm.com/downloads 에서 설치하세요"
            ),
        }
    }

    println!("\n[2/3] 연동 키트");
    print_actions(&install::install(dir, force, false)?);

    println!("\n[3/3] Superpowers 플러그인");
    let mut plugin_changed = false;
    if doctor::superpowers_installed() {
        println!("  ✓ 이미 설치되어 있습니다");
    } else if no_plugin {
        println!("  - 건너뜀 (--no-plugin)");
    } else if doctor::run_tool("claude", &["--version"], dir).is_none() {
        println!("  ✗ `claude` CLI 를 찾지 못했습니다. Claude Code 설치 후 아래를 실행하세요:");
        for f in doctor::superpowers_fix() {
            println!("        → {f}");
        }
    } else {
        // `marketplace add` fails harmlessly when the marketplace is already added.
        let steps: [&[&str]; 2] = [
            &[
                "plugin",
                "marketplace",
                "add",
                doctor::SUPERPOWERS_MARKETPLACE,
            ],
            &["plugin", "install", doctor::SUPERPOWERS_PLUGIN],
        ];
        for args in steps {
            println!("  $ claude {}", args.join(" "));
            match doctor::run_tool("claude", args, dir) {
                Some(o) => {
                    let text = format!(
                        "{}{}",
                        String::from_utf8_lossy(&o.stdout),
                        String::from_utf8_lossy(&o.stderr)
                    );
                    for line in text.lines().filter(|l| !l.trim().is_empty()).take(5) {
                        println!("    {line}");
                    }
                }
                None => println!("    실행 실패"),
            }
        }
        plugin_changed = doctor::superpowers_installed();
        if plugin_changed {
            println!("  ✓ 설치 완료 — 새 Claude Code 세션을 열어야 스킬이 보입니다");
        } else {
            println!("  ✗ 설치를 확인하지 못했습니다. 위 출력을 확인하거나 직접 실행하세요:");
            for f in doctor::superpowers_fix() {
                println!("        → {f}");
            }
        }
    }

    println!("\n최종 점검");
    let missing = print_doctor(dir, false);
    if plugin_changed {
        println!("※ 지금 열려 있는 Claude Code 세션은 다시 시작하세요.");
    }
    Ok(if missing == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn dry_run_note(dry: bool) -> &'static str {
    if dry {
        " (dry-run: 파일을 바꾸지 않음)"
    } else {
        ""
    }
}

fn print_actions(actions: &[install::Action]) {
    for a in actions {
        println!("  {:<48} {}", a.rel, a.outcome);
    }
}

fn status(ws: &Workspace) -> Result<()> {
    let feats = ws.features()?;
    if feats.is_empty() {
        println!("specs/ 아래에 기능이 없습니다.");
        return Ok(());
    }
    println!(
        "{}{}{}{}",
        pad("기능", 32, false),
        pad("작업", 10, true),
        pad("미반영 델타", 14, true),
        pad("수용 기준", 12, true)
    );
    for f in feats {
        let tasks = f.read("tasks.md")?.map(|s| parse::parse_tasks(&s));
        let tasks = match tasks {
            Some(ts) => format!("{}/{}", ts.iter().filter(|t| t.done).count(), ts.len()),
            None => "-".into(),
        };
        let deltas = f
            .read("deltas.md")?
            .map(|s| {
                parse::parse_deltas(&s)
                    .iter()
                    .filter(|d| !d.resolved())
                    .count()
            })
            .unwrap_or(0);
        let criteria = f
            .read("spec.md")?
            .map(|s| parse::count_acceptance(&s).to_string())
            .unwrap_or_else(|| "-".into());
        println!(
            "{}{}{}{}",
            pad(&f.name, 32, false),
            pad(&tasks, 10, true),
            pad(&deltas.to_string(), 14, true),
            pad(&criteria, 12, true)
        );
    }
    if !ws.constitution_has_principles() {
        println!("\n! constitution에 실행 원칙이 없습니다 — `ssp install` 을 실행하세요");
    }
    Ok(())
}

/// Terminal display width: Hangul and CJK characters take two columns.
fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| match c as u32 {
            0x1100..=0x115F
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFF00..=0xFF60 => 2,
            _ => 1,
        })
        .sum()
}

fn pad(s: &str, width: usize, right: bool) -> String {
    let fill = " ".repeat(width.saturating_sub(display_width(s)));
    if right {
        format!("{fill}{s}")
    } else {
        format!("{s}{fill}")
    }
}

fn delta(ws: &Workspace, cmd: DeltaCmd) -> Result<()> {
    match cmd {
        DeltaCmd::Add {
            feature,
            task,
            target,
            change,
            reason,
        } => {
            let f = ws.resolve(feature.as_deref())?;
            let path = f.path("deltas.md");
            let base = f
                .read("deltas.md")?
                .unwrap_or_else(|| kit::DELTAS_TEMPLATE.replace("NNN-feature-name", &f.name));
            let date = parse::today();
            let (doc, n) = parse::append_delta(
                &base,
                &[
                    &date,
                    task.as_deref().unwrap_or("-"),
                    target.as_deref().unwrap_or("-"),
                    &change,
                    &reason,
                    "미반영",
                ],
            );
            std::fs::write(&path, doc)?;
            println!("델타 #{n} 추가: {}", path.display());
        }
        DeltaCmd::Resolve { feature, num } => {
            let f = ws.resolve(feature.as_deref())?;
            let path = f.path("deltas.md");
            let s = f
                .read("deltas.md")?
                .with_context(|| format!("{} 이(가) 없습니다", path.display()))?;
            let doc = parse::resolve_delta(&s, num).map_err(anyhow::Error::msg)?;
            std::fs::write(&path, doc)?;
            println!("델타 #{num} 반영됨으로 표시: {}", path.display());
        }
        DeltaCmd::List { feature, open } => {
            let f = ws.resolve(feature.as_deref())?;
            let ds = f
                .read("deltas.md")?
                .map(|s| parse::parse_deltas(&s))
                .unwrap_or_default();
            let shown: Vec<_> = ds.iter().filter(|d| !open || !d.resolved()).collect();
            if shown.is_empty() {
                println!("{}: 표시할 명세 변경이 없습니다", f.name);
            }
            for d in shown {
                println!(
                    "#{} [{}] {} {} — {} (이유: {})",
                    d.num(),
                    d.status(),
                    d.cell(2),
                    d.cell(3),
                    d.cell(4),
                    d.cell(5)
                );
            }
        }
    }
    Ok(())
}
