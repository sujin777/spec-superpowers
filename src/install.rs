//! Installing and removing the kit in a target project.

use crate::kit::{self, BEGIN, END};
use crate::workspace::read_opt;
use anyhow::{Context, Result};
use std::fmt;
use std::fs;
use std::path::Path;

enum Kind {
    /// A file owned entirely by the kit.
    File,
    /// A marked block appended to a file the user also edits.
    Block,
}

struct Entry {
    rel: &'static str,
    content: &'static str,
    kind: Kind,
}

const ENTRIES: &[Entry] = &[
    Entry {
        rel: ".claude/skills/spec-driven-execution/SKILL.md",
        content: kit::SKILL,
        kind: Kind::File,
    },
    Entry {
        rel: ".specify/memory/constitution.md",
        content: kit::CONSTITUTION,
        kind: Kind::Block,
    },
    Entry {
        rel: "CLAUDE.md",
        content: kit::CLAUDE_MD,
        kind: Kind::Block,
    },
    Entry {
        rel: ".specify/templates/deltas-template.md",
        content: kit::DELTAS_TEMPLATE,
        kind: Kind::File,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Created,
    Updated,
    Unchanged,
    /// The file differs from the kit's version; left alone without --force.
    Modified,
    Appended,
    Removed,
    Absent,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Outcome::Created => "생성",
            Outcome::Updated => "갱신",
            Outcome::Unchanged => "최신 상태",
            Outcome::Modified => "건너뜀 (수정되어 있음, --force 로 덮어쓰기)",
            Outcome::Appended => "추가",
            Outcome::Removed => "제거",
            Outcome::Absent => "없음",
        })
    }
}

pub struct Action {
    pub rel: &'static str,
    pub outcome: Outcome,
}

/// Byte range of the kit's marked block, end marker included.
fn find_block(s: &str) -> Option<(usize, usize)> {
    let a = s.find(BEGIN)?;
    let b = s[a..].find(END)? + a + END.len();
    Some((a, b))
}

fn write(path: &Path, content: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .with_context(|| format!("디렉터리 생성 실패: {}", dir.display()))?;
    }
    fs::write(path, content).with_context(|| format!("쓰기 실패: {}", path.display()))
}

pub fn install(target: &Path, force: bool, dry_run: bool) -> Result<Vec<Action>> {
    let mut actions = Vec::new();
    for e in ENTRIES {
        let path = target.join(e.rel);
        let current = read_opt(&path)?;
        let (outcome, new) = match e.kind {
            Kind::File => match current {
                None => (Outcome::Created, Some(e.content.to_string())),
                Some(cur) if cur == e.content => (Outcome::Unchanged, None),
                Some(_) if force => (Outcome::Updated, Some(e.content.to_string())),
                Some(_) => (Outcome::Modified, None),
            },
            Kind::Block => {
                let cur = current.unwrap_or_default();
                let block = e.content.trim();
                match find_block(&cur) {
                    Some((a, b)) if &cur[a..b] == block => (Outcome::Unchanged, None),
                    Some((a, b)) if force => (
                        Outcome::Updated,
                        Some(format!("{}{}{}", &cur[..a], block, &cur[b..])),
                    ),
                    Some(_) => (Outcome::Modified, None),
                    None => {
                        let sep = match cur.trim_end() {
                            "" => "",
                            _ => "\n\n",
                        };
                        let new = format!("{}{}{}\n", cur.trim_end(), sep, block);
                        (Outcome::Appended, Some(new))
                    }
                }
            }
        };
        if let (Some(new), false) = (new, dry_run) {
            write(&path, &new)?;
        }
        actions.push(Action {
            rel: e.rel,
            outcome,
        });
    }
    Ok(actions)
}

pub fn uninstall(target: &Path, force: bool, dry_run: bool) -> Result<Vec<Action>> {
    let mut actions = Vec::new();
    for e in ENTRIES {
        let path = target.join(e.rel);
        let outcome = match (&e.kind, read_opt(&path)?) {
            (_, None) => Outcome::Absent,
            (Kind::File, Some(cur)) => {
                if cur == e.content || force {
                    if !dry_run {
                        fs::remove_file(&path)?;
                        if let Some(dir) = path.parent() {
                            // Only removes the directory if it is now empty.
                            let _ = fs::remove_dir(dir);
                        }
                    }
                    Outcome::Removed
                } else {
                    Outcome::Modified
                }
            }
            (Kind::Block, Some(cur)) => match find_block(&cur) {
                None => Outcome::Absent,
                Some((a, b)) => {
                    let rest = format!("{}{}", cur[..a].trim_end(), cur[b..].trim_end());
                    if !dry_run {
                        if rest.trim().is_empty() {
                            fs::remove_file(&path)?;
                        } else {
                            write(&path, &format!("{}\n", rest.trim_end()))?;
                        }
                    }
                    Outcome::Removed
                }
            },
        };
        actions.push(Action {
            rel: e.rel,
            outcome,
        });
    }
    Ok(actions)
}
