use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

fn ssp(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ssp"))
        .args(args)
        .current_dir(dir)
        .env_remove("SPECIFY_FEATURE")
        .output()
        .expect("run ssp")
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
