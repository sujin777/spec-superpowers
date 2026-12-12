use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

fn ssp(dir: &Path, args: &[&str]) -> Output {
    ssp_env(dir, args, &[])
}

fn ssp_env(dir: &Path, args: &[&str], env: &[(&str, &std::ffi::OsStr)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ssp"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("SPECIFY_FEATURE");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run ssp")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn write(root: &Path, rel: &str, s: &str) {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, s).unwrap();
}

const SPEC: &str =
    "# Feature\n**Acceptance Scenarios**:\n1. **Given** a user, **When** login, **Then** ok\n";
const TASKS: &str = "# Tasks\n- [x] T001 Write failing test\n- [ ] T002 Implement\n";

fn project() -> TempDir {
    let t = TempDir::new().unwrap();
    write(
        t.path(),
        ".specify/memory/constitution.md",
        "# Constitution\n\nOur rules.\n",
    );
    write(t.path(), "CLAUDE.md", "# Project notes\n");
    write(t.path(), "specs/001-login/spec.md", SPEC);
    write(t.path(), "specs/001-login/plan.md", "# Plan\n");
    write(t.path(), "specs/001-login/tasks.md", TASKS);
    t
}

#[test]
fn install_is_idempotent_and_preserves_user_content() {
    let t = project();
    let o = ssp(t.path(), &["install"]);
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(t
        .path()
        .join(".claude/skills/spec-driven-execution/SKILL.md")
        .exists());
    let c = fs::read_to_string(t.path().join("CLAUDE.md")).unwrap();
    assert!(c.starts_with("# Project notes") && c.contains("spec-superpowers:begin"));

    let o = ssp(t.path(), &["install"]);
    assert!(
        stdout(&o).matches("최신 상태").count() == 4,
        "{}",
        stdout(&o)
    );
    let c2 = fs::read_to_string(t.path().join("CLAUDE.md")).unwrap();
    assert_eq!(c, c2);
}

#[test]
fn install_keeps_modified_skill_unless_forced() {
    let t = project();
    ssp(t.path(), &["install"]);
    let skill = t
        .path()
        .join(".claude/skills/spec-driven-execution/SKILL.md");
    fs::write(&skill, "custom").unwrap();
    let o = ssp(t.path(), &["install"]);
    assert!(stdout(&o).contains("건너뜀"));
    assert_eq!(fs::read_to_string(&skill).unwrap(), "custom");
    ssp(t.path(), &["install", "--force"]);
    assert_ne!(fs::read_to_string(&skill).unwrap(), "custom");
}

#[test]
fn dry_run_writes_nothing() {
    let t = project();
    ssp(t.path(), &["install", "--dry-run"]);
    assert!(!t.path().join(".claude").exists());
    assert_eq!(
        fs::read_to_string(t.path().join("CLAUDE.md")).unwrap(),
        "# Project notes\n"
    );
}

#[test]
fn uninstall_restores_original_files() {
    let t = project();
    ssp(t.path(), &["install"]);
    let o = ssp(t.path(), &["uninstall"]);
    assert!(o.status.success());
    assert!(!t
        .path()
        .join(".claude/skills/spec-driven-execution")
        .exists());
    assert_eq!(
        fs::read_to_string(t.path().join("CLAUDE.md")).unwrap(),
        "# Project notes\n"
    );
    assert_eq!(
        fs::read_to_string(t.path().join(".specify/memory/constitution.md")).unwrap(),
        "# Constitution\n\nOur rules.\n"
    );
}

#[test]
fn check_start_passes_and_done_fails_until_complete() {
    let t = project();
    ssp(t.path(), &["install"]);
    let o = ssp(t.path(), &["check", "001"]);
    assert!(o.status.success(), "{}", stdout(&o));

    let o = ssp(t.path(), &["check", "001", "--stage", "done"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("T002 Implement"));

    write(
        t.path(),
        "specs/001-login/tasks.md",
        &TASKS.replace("- [ ] T002", "- [x] T002"),
    );
    let o = ssp(t.path(), &["check", "001", "--stage", "done"]);
    assert!(o.status.success(), "{}", stdout(&o));
}

#[test]
fn check_start_fails_on_missing_files_and_clarifications() {
    let t = project();
    fs::remove_file(t.path().join("specs/001-login/plan.md")).unwrap();
    write(
        t.path(),
        "specs/001-login/spec.md",
        &format!("{SPEC}\n- auth via [NEEDS CLARIFICATION: which?]\n"),
    );
    let o = ssp(t.path(), &["check"]);
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(
        out.contains("plan.md 없음") && out.contains("NEEDS CLARIFICATION"),
        "{out}"
    );
}

#[test]
fn deltas_block_done_until_resolved() {
    let t = project();
    write(
        t.path(),
        "specs/001-login/tasks.md",
        &TASKS.replace("- [ ] T002", "- [x] T002"),
    );
    let o = ssp(
        t.path(),
        &[
            "delta",
            "add",
            "-f",
            "001",
            "--task",
            "T002",
            "--target",
            "spec.md › US1",
            "--change",
            "min length 8 -> 12",
            "--reason",
            "security",
        ],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let doc = fs::read_to_string(t.path().join("specs/001-login/deltas.md")).unwrap();
    assert!(doc.contains("# Spec Deltas — 001-login"));

    let o = ssp(t.path(), &["check", "001", "--stage", "done"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("min length 8 -> 12"));

    assert!(stdout(&ssp(t.path(), &["delta", "list", "--open"])).contains("#1 [미반영]"));
    assert!(ssp(t.path(), &["delta", "resolve", "1"]).status.success());
    let o = ssp(t.path(), &["check", "001", "--stage", "done"]);
    assert!(o.status.success(), "{}", stdout(&o));
}

#[test]
fn status_lists_features() {
    let t = project();
    write(t.path(), "specs/002-signup/spec.md", SPEC);
    let out = stdout(&ssp(t.path(), &["status"]));
    assert!(
        out.contains("001-login") && out.contains("1/2") && out.contains("002-signup"),
        "{out}"
    );
}

#[test]
fn ambiguous_feature_is_an_error() {
    let t = project();
    write(t.path(), "specs/002-signup/spec.md", SPEC);
    let o = ssp(t.path(), &["check"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("후보"));
}

#[test]
fn outside_project_is_an_error() {
    let t = TempDir::new().unwrap();
    let o = ssp(t.path(), &["status"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn doctor_reports_what_is_missing() {
    let t = TempDir::new().unwrap();
    let cfg = TempDir::new().unwrap();
    let o = ssp_env(
        t.path(),
        &["doctor"],
        &[("CLAUDE_CONFIG_DIR", cfg.path().as_os_str())],
    );
    assert_eq!(o.status.code(), Some(1));
    let out = stdout(&o);
    assert!(out.contains("git init"), "{out}");
    assert!(out.contains("specify init --here --ai claude"), "{out}");
    assert!(out.contains("superpowers@superpowers-marketplace"), "{out}");
}

#[test]
fn doctor_detects_installed_superpowers() {
    let t = TempDir::new().unwrap();
    let cfg = TempDir::new().unwrap();
    write(
        cfg.path(),
        "plugins/installed_plugins.json",
        r#"{"version":2,"plugins":{"superpowers@superpowers-marketplace":[{}]}}"#,
    );
    let out = stdout(&ssp_env(
        t.path(),
        &["doctor"],
        &[("CLAUDE_CONFIG_DIR", cfg.path().as_os_str())],
    ));
    assert!(
        out.contains("Superpowers 플러그인") && !out.contains("claude plugin install"),
        "{out}"
    );
}

#[test]
fn install_alone_does_not_count_as_speckit_init() {
    let t = TempDir::new().unwrap();
    let cfg = TempDir::new().unwrap();
    let out = stdout(&ssp_env(
        t.path(),
        &["install"],
        &[("CLAUDE_CONFIG_DIR", cfg.path().as_os_str())],
    ));
    assert!(
        out.contains("Spec Kit 초기화") && out.contains("ssp setup"),
        "{out}"
    );
}

#[test]
fn setup_initializes_git_and_installs_kit() {
    let t = TempDir::new().unwrap();
    let cfg = TempDir::new().unwrap();
    let o = ssp_env(
        t.path(),
        &["setup", "--no-plugin"],
        &[("CLAUDE_CONFIG_DIR", cfg.path().as_os_str())],
    );
    let out = stdout(&o);
    assert!(t.path().join(".git").is_dir(), "{out}");
    assert!(t
        .path()
        .join(".claude/skills/spec-driven-execution/SKILL.md")
        .is_file());
    // Spec Kit and Superpowers are still missing.
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert!(out.contains("건너뜀 (--no-plugin)"), "{out}");
}

#[cfg(unix)]
#[test]
fn setup_installs_superpowers_through_claude_cli() {
    use std::os::unix::fs::PermissionsExt;
    let t = TempDir::new().unwrap();
    write(t.path(), ".specify/scripts/bash/common.sh", "");
    let cfg = TempDir::new().unwrap();
    let bin = TempDir::new().unwrap();
    let fake = bin.path().join("claude");
    fs::write(
        &fake,
        "#!/bin/sh\ncase \"$*\" in\n  --version) echo '9.9.9 (Claude Code)';;\n  'plugin install superpowers@superpowers-marketplace')\n    mkdir -p \"$CLAUDE_CONFIG_DIR/plugins\"\n    echo '{\"plugins\":{\"superpowers@superpowers-marketplace\":[]}}' > \"$CLAUDE_CONFIG_DIR/plugins/installed_plugins.json\"\n    echo installed;;\n  *) echo \"ok: $*\";;\nesac\n",
    )
    .unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.path().to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let o = ssp_env(
        t.path(),
        &["setup"],
        &[
            ("CLAUDE_CONFIG_DIR", cfg.path().as_os_str()),
            ("PATH", path.as_os_str()),
        ],
    );
    let out = stdout(&o);
    assert!(o.status.success(), "{out}");
    assert!(
        out.contains("$ claude plugin marketplace add obra/superpowers-marketplace"),
        "{out}"
    );
    assert!(
        out.contains("준비 완료") && out.contains("새 Claude Code 세션"),
        "{out}"
    );
}
