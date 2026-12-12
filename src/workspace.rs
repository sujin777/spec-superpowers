//! Locating the Spec Kit project and its feature directories.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Workspace {
    pub root: PathBuf,
}

#[derive(Debug, Clone)]
pub struct Feature {
    pub name: String,
    pub dir: PathBuf,
}

impl Feature {
    pub fn path(&self, file: &str) -> PathBuf {
        self.dir.join(file)
    }

    pub fn read(&self, file: &str) -> Result<Option<String>> {
        read_opt(&self.path(file))
    }
}

pub fn read_opt(p: &Path) -> Result<Option<String>> {
    match fs::read_to_string(p) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("읽기 실패: {}", p.display())),
    }
}

/// Canonical absolute path without the Windows verbatim prefix (`\\?\`), which
/// `canonicalize` adds and which confuses people when printed.
pub fn canonical(p: &Path) -> Result<PathBuf> {
    let c = p
        .canonicalize()
        .with_context(|| format!("경로를 찾을 수 없습니다: {}", p.display()))?;
    Ok(strip_verbatim(c))
}

pub fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p
    }
}

impl Workspace {
    pub fn discover(start: &Path) -> Result<Self> {
        let start = canonical(start)?;
        for dir in start.ancestors() {
            if dir.join(".specify").is_dir() || dir.join("specs").is_dir() {
                return Ok(Self {
                    root: dir.to_path_buf(),
                });
            }
        }
        bail!(
            "Spec Kit 프로젝트를 찾지 못했습니다 (.specify/ 또는 specs/ 없음): {}",
            start.display()
        )
    }

    pub fn features(&self) -> Result<Vec<Feature>> {
        let specs = self.root.join("specs");
        if !specs.is_dir() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in fs::read_dir(&specs)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type()?.is_dir() && name.starts_with(|c: char| c.is_ascii_digit()) {
                out.push(Feature {
                    name,
                    dir: entry.path(),
                });
            }
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    /// Resolve a feature from a query (full name, number prefix or path). With no
    /// query: $SPECIFY_FEATURE, then the current git branch, then the only feature.
    pub fn resolve(&self, query: Option<&str>) -> Result<Feature> {
        let feats = self.features()?;
        if feats.is_empty() {
            bail!("specs/ 아래에 기능 디렉터리가 없습니다. /speckit.specify 로 먼저 만드세요.");
        }
        let query = match query {
            Some(q) => q.to_string(),
            None => {
                let implicit = std::env::var("SPECIFY_FEATURE")
                    .ok()
                    .into_iter()
                    .chain(current_branch(&self.root))
                    .find(|c| feats.iter().any(|f| &f.name == c));
                match implicit {
                    Some(name) => name,
                    None if feats.len() == 1 => return Ok(feats[0].clone()),
                    None => bail!(
                        "기능을 지정하세요. 후보: {}",
                        feats
                            .iter()
                            .map(|f| f.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                }
            }
        };
        let key = Path::new(&query)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(query.clone());
        if let Some(f) = feats.iter().find(|f| f.name == key) {
            return Ok(f.clone());
        }
        let matches: Vec<_> = feats
            .iter()
            .filter(|f| f.name.starts_with(&format!("{key}-")) || f.name.starts_with(&key))
            .collect();
        match matches.as_slice() {
            [one] => Ok((*one).clone()),
            [] => bail!("기능 '{query}' 을(를) 찾지 못했습니다"),
            many => bail!(
                "'{query}' 에 해당하는 기능이 여러 개입니다: {}",
                many.iter()
                    .map(|f| f.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }

    pub fn constitution_has_principles(&self) -> bool {
        read_opt(&self.root.join(".specify/memory/constitution.md"))
            .ok()
            .flatten()
            .is_some_and(|s| s.contains(crate::kit::BEGIN))
    }
}

fn current_branch(root: &Path) -> Option<String> {
    let out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(root)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbatim_prefix_is_stripped() {
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\C:\Users\me\proj")),
            PathBuf::from(r"C:\Users\me\proj")
        );
        assert_eq!(
            strip_verbatim(PathBuf::from(r"\\?\UNC\server\share")),
            PathBuf::from(r"\\server\share")
        );
        assert_eq!(
            strip_verbatim(PathBuf::from("/home/me")),
            PathBuf::from("/home/me")
        );
    }
}
