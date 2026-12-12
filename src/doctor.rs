//! Prerequisite checks (`ssp doctor`) and one-shot setup (`ssp setup`).

use crate::kit::BEGIN;
use crate::workspace::read_opt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub const SUPERPOWERS_MARKETPLACE: &str = "obra/superpowers-marketplace";
pub const SUPERPOWERS_PLUGIN: &str = "superpowers@superpowers-marketplace";

pub struct Check {
    pub name: &'static str,
    pub ok: bool,
    /// Required for the workflow; a failed required check makes `doctor` exit 1.
    pub required: bool,
    pub detail: String,
    pub fix: Vec<String>,
}

/// Run an external program. On Windows, npm-installed CLIs are `.cmd` shims
/// that `Command` does not find by bare name, so retry with the extension.
pub fn run_tool(program: &str, args: &[&str], dir: &Path) -> Option<Output> {
    let attempt = |p: &str| Command::new(p).args(args).current_dir(dir).output().ok();
    attempt(program).or_else(|| {
        if cfg!(windows) {
            attempt(&format!("{program}.cmd"))
        } else {
            None
        }
    })
}

fn tool_works(program: &str, args: &[&str], dir: &Path) -> Option<String> {
    let out = run_tool(program, args, dir)?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    })
}

pub fn is_git_repo(dir: &Path) -> bool {
    tool_works("git", &["rev-parse", "--is-inside-work-tree"], dir).is_some_and(|s| s == "true")
}

/// Spec Kit has run `specify init` here. `.specify/` alone is not enough:
/// `ssp install` itself creates `.specify/memory/`.
pub fn speckit_initialized(dir: &Path) -> bool {
    let s = dir.join(".specify");
    s.join("scripts").is_dir() || s.join("templates/spec-template.md").is_file()
}

pub fn kit_installed(dir: &Path) -> bool {
    let has_block = |rel: &str| {
        read_opt(&dir.join(rel))
            .ok()
            .flatten()
            .is_some_and(|s| s.contains(BEGIN))
    };
    dir.join(".claude/skills/spec-driven-execution/SKILL.md")
        .is_file()
        && has_block("CLAUDE.md")
        && has_block(".specify/memory/constitution.md")
}

/// Claude Code's config directory: $CLAUDE_CONFIG_DIR, else ~/.claude.
pub fn claude_config_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".claude"))
}

/// Whether a `superpowers@…` plugin is recorded as installed for this user.
pub fn superpowers_installed() -> bool {
    claude_config_dir()
        .and_then(|d| {
            read_opt(&d.join("plugins/installed_plugins.json"))
                .ok()
                .flatten()
        })
        .is_some_and(|s| s.contains("\"superpowers@"))
}

pub fn superpowers_fix() -> Vec<String> {
    vec![
        format!("claude plugin marketplace add {SUPERPOWERS_MARKETPLACE}"),
        format!("claude plugin install {SUPERPOWERS_PLUGIN}"),
        "(또는 `ssp setup` 이 대신 실행합니다. 설치 후 새 Claude Code 세션을 여세요)".into(),
    ]
}

pub fn run(dir: &Path) -> Vec<Check> {
    let git_version = tool_works("git", &["--version"], dir);
    let git_repo = is_git_repo(dir);
    let claude = tool_works("claude", &["--version"], dir);
    let specify = tool_works("specify", &["--help"], dir).is_some();
    let speckit = speckit_initialized(dir);

    vec![
        Check {
            name: "git 저장소",
            ok: git_repo,
            required: true,
            detail: match (&git_version, git_repo) {
                (None, _) => "git 이 설치되어 있지 않습니다".into(),
                (Some(_), true) => "있음".into(),
                (Some(_), false) => "git 저장소가 아닙니다 (worktree 격리에 필요)".into(),
            },
            fix: match git_version {
                None => vec!["git 을 설치하세요: https://git-scm.com/downloads".into()],
                Some(_) => vec!["git init".into(), "(또는 `ssp setup`)".into()],
            },
        },
        Check {
            name: "Spec Kit 초기화",
            ok: speckit,
            required: true,
            detail: if speckit {
                "있음".into()
            } else {
                "specify init 을 실행한 흔적(.specify/scripts, 템플릿)이 없습니다".into()
            },
            fix: if specify {
                vec![
                    "specify init --here --ai claude".into(),
                    "그다음 `ssp install --force` 로 원칙 블록을 다시 넣으세요".into(),
                ]
            } else {
                vec![
                    "uv tool install specify-cli --from git+https://github.com/github/spec-kit.git"
                        .into(),
                    "specify init --here --ai claude".into(),
                    "그다음 `ssp install --force` 로 원칙 블록을 다시 넣으세요".into(),
                ]
            },
        },
        Check {
            name: "연동 키트",
            ok: kit_installed(dir),
            required: true,
            detail: if kit_installed(dir) {
                "설치됨".into()
            } else {
                "스킬·CLAUDE.md·constitution 블록 중 빠진 것이 있습니다".into()
            },
            fix: vec!["ssp install".into()],
        },
        Check {
            name: "Claude Code CLI",
            ok: claude.is_some(),
            required: false,
            detail: claude
                .map(|v| format!("있음 ({v})"))
                .unwrap_or_else(|| "PATH 에서 `claude` 를 찾지 못했습니다".into()),
            fix: vec!["https://docs.claude.com/claude-code 에서 설치하세요".into()],
        },
        Check {
            name: "Superpowers 플러그인",
            ok: superpowers_installed(),
            required: true,
            detail: if superpowers_installed() {
                "설치됨".into()
            } else {
                "설치되어 있지 않습니다 (brainstorming, TDD 등 스킬이 없음)".into()
            },
            fix: superpowers_fix(),
        },
    ]
}
