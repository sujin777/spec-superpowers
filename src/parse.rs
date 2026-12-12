//! Pure parsers for Spec Kit markdown artifacts.

use std::collections::BTreeSet;

/// Lines that carry content: outside fenced code blocks and HTML comments.
pub fn content_lines(s: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut in_comment = false;
    for (i, line) in s.lines().enumerate() {
        let t = line.trim_start();
        if in_comment {
            if t.contains("-->") {
                in_comment = false;
            }
            continue;
        }
        if t.starts_with("```") || t.starts_with("~~~") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if let Some(pos) = t.find("<!--") {
            if !t[pos..].contains("-->") {
                in_comment = true;
            }
            if t.starts_with("<!--") {
                continue;
            }
        }
        out.push((i, line));
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub line: usize,
    pub id: Option<String>,
    pub done: bool,
    pub parallel: bool,
    pub text: String,
}

/// Checkbox items (`- [ ]`, `- [x]`) in tasks.md.
pub fn parse_tasks(s: &str) -> Vec<Task> {
    let mut out = Vec::new();
    for (i, line) in content_lines(s) {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) else {
            continue;
        };
        let (done, after) = if let Some(r) = rest.strip_prefix("[ ]") {
            (false, r)
        } else if let Some(r) = rest
            .strip_prefix("[x]")
            .or_else(|| rest.strip_prefix("[X]"))
        {
            (true, r)
        } else {
            continue;
        };
        let text = after.trim().to_string();
        let id = text
            .split_whitespace()
            .next()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
            .filter(|w| {
                w.len() > 1 && w.starts_with('T') && w[1..].chars().all(|c| c.is_ascii_digit())
            })
            .map(str::to_string);
        out.push(Task {
            line: i,
            id,
            done,
            parallel: text.contains("[P]"),
            text,
        });
    }
    out
}

fn heading_level(t: &str) -> Option<usize> {
    let n = t.chars().take_while(|&c| c == '#').count();
    (1..=6)
        .contains(&n)
        .then_some(n)
        .filter(|_| t[n..].starts_with(' '))
}

fn is_list_item(t: &str) -> bool {
    if t.starts_with("- ") || t.starts_with("* ") {
        return true;
    }
    let digits = t.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && (t[digits..].starts_with(". ") || t[digits..].starts_with(") "))
}

/// Number of acceptance criteria in spec.md: Given/When/Then lines, plus list
/// items under a heading named "Acceptance…" / "수용 기준" / "인수 기준".
pub fn count_acceptance(s: &str) -> usize {
    let mut found = BTreeSet::new();
    let mut section: Option<usize> = None;
    for (i, line) in content_lines(s) {
        let t = line.trim();
        if let Some(level) = heading_level(t) {
            let title = t.trim_start_matches('#').to_lowercase();
            if title.contains("acceptance")
                || title.contains("수용 기준")
                || title.contains("인수 기준")
            {
                section = Some(level);
            } else if section.is_some_and(|l| level <= l) {
                section = None;
            }
            continue;
        }
        let lower = t.to_lowercase();
        let gwt = lower.contains("given") && lower.contains("then");
        if gwt || (section.is_some() && is_list_item(t)) {
            found.insert(i);
        }
    }
    found.len()
}

/// Unresolved `[NEEDS CLARIFICATION…]` markers left by /speckit.specify.
pub fn count_clarifications(s: &str) -> usize {
    content_lines(s)
        .iter()
        .map(|(_, l)| l.matches("NEEDS CLARIFICATION").count())
        .sum()
}

/// Split a markdown table row into raw cells. `\|` is kept as part of a cell.
pub fn split_row(line: &str) -> Option<Vec<String>> {
    let t = line.trim();
    let inner = t.strip_prefix('|')?;
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cur.push('\\');
                cur.push(chars.next().unwrap());
            }
            '|' => cells.push(std::mem::take(&mut cur).trim().to_string()),
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        cells.push(cur.trim().to_string());
    }
    Some(cells)
}

fn is_separator(cells: &[String]) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
}

pub fn escape_cell(s: &str) -> String {
    s.replace('\n', " ").replace('|', "\\|")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delta {
    pub line: usize,
    pub cells: Vec<String>,
}

impl Delta {
    pub fn num(&self) -> &str {
        &self.cells[0]
    }
    pub fn status(&self) -> &str {
        self.cells.last().map(String::as_str).unwrap_or("")
    }
    pub fn cell(&self, i: usize) -> &str {
        self.cells.get(i).map(String::as_str).unwrap_or("")
    }
    pub fn resolved(&self) -> bool {
        is_resolved(self.status())
    }
}

pub fn is_resolved(status: &str) -> bool {
    let s = status.trim().to_lowercase();
    s.contains("반영됨") || matches!(s.as_str(), "resolved" | "done" | "applied")
}

/// Data rows of the deltas table (header and separator rows skipped).
pub fn parse_deltas(s: &str) -> Vec<Delta> {
    content_lines(s)
        .into_iter()
        .filter_map(|(i, line)| split_row(line).map(|c| (i, c)))
        .filter(|(_, c)| c.len() >= 2 && c[0] != "#" && !is_separator(c))
        .map(|(line, cells)| Delta { line, cells })
        .collect()
}

const DELTA_HEADER: &str = "| # | 날짜 | 관련 작업 | 대상 문서·섹션 | 변경 내용 | 이유 | 상태 |\n|---|------|-----------|----------------|-----------|------|------|";

fn render_row(cells: &[String]) -> String {
    format!("| {} |", cells.join(" | "))
}

/// Append a delta row after the last table row. `fields` are the raw (unescaped)
/// values for every column except `#`. Returns the new document and the row number.
pub fn append_delta(s: &str, fields: &[&str]) -> (String, u32) {
    let next = parse_deltas(s)
        .iter()
        .filter_map(|d| d.num().parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    let mut cells = vec![next.to_string()];
    cells.extend(fields.iter().map(|f| escape_cell(f)));
    let row = render_row(&cells);

    let last_table_line = content_lines(s)
        .into_iter()
        .filter(|(_, l)| l.trim_start().starts_with('|'))
        .map(|(i, _)| i)
        .next_back();
    let mut lines: Vec<String> = s.lines().map(str::to_string).collect();
    match last_table_line {
        Some(i) => lines.insert(i + 1, row),
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(DELTA_HEADER.to_string());
            lines.push(row);
        }
    }
    (lines.join("\n") + "\n", next)
}

/// Mark delta `num` as resolved (반영됨).
pub fn resolve_delta(s: &str, num: u32) -> Result<String, String> {
    let deltas = parse_deltas(s);
    let d = deltas
        .iter()
        .find(|d| d.num().parse::<u32>().ok() == Some(num))
        .ok_or_else(|| format!("델타 #{num} 을(를) 찾지 못했습니다"))?;
    let mut cells = d.cells.clone();
    *cells.last_mut().unwrap() = "반영됨".to_string();
    let mut lines: Vec<String> = s.lines().map(str::to_string).collect();
    lines[d.line] = render_row(&cells);
    Ok(lines.join("\n") + "\n")
}

/// Today's date (UTC) as YYYY-MM-DD.
pub fn today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    format!("{y:04}-{m:02}-{d:02}")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_parsed_with_ids_and_state() {
        let s = "# Tasks\n- [ ] T001 Setup\n- [x] T002 [P] Write test in tests/a.rs\n- [X] T003 done\n* [ ] loose item\n- not a task\n```\n- [ ] T999 in code\n```\n";
        let t = parse_tasks(s);
        assert_eq!(t.len(), 4);
        assert_eq!(t[0].id.as_deref(), Some("T001"));
        assert!(!t[0].done);
        assert!(t[1].done && t[1].parallel);
        assert!(t[2].done);
        assert_eq!(t[3].id, None);
    }

    #[test]
    fn acceptance_counts_gwt_and_section_items() {
        let s = "## User Story 1\n**Acceptance Scenarios**:\n1. **Given** a user, **When** login, **Then** ok\n2. **Given** x, **When** y, **Then** z\n\n## 수용 기준\n- 비밀번호는 12자 이상\n- 실패 5회 시 잠금\n\n## Other\n- not counted\n";
        assert_eq!(count_acceptance(s), 4);
    }

    #[test]
    fn comments_and_fences_ignored() {
        let s = "<!--\n- [ ] T1 hidden\nNEEDS CLARIFICATION\n-->\n<!-- one line NEEDS CLARIFICATION -->\n- [ ] T2 shown [NEEDS CLARIFICATION: auth?]\n";
        assert_eq!(parse_tasks(s).len(), 1);
        assert_eq!(count_clarifications(s), 1);
    }

    #[test]
    fn split_row_keeps_escaped_pipes() {
        let c = split_row(r"| 1 | a \| b | 미반영 |").unwrap();
        assert_eq!(c, vec!["1", r"a \| b", "미반영"]);
    }

    #[test]
    fn deltas_append_and_resolve() {
        let base = crate::kit::DELTAS_TEMPLATE;
        assert!(parse_deltas(base).is_empty());
        let (s, n) = append_delta(
            base,
            &["2026-01-01", "T012", "spec.md", "a|b", "why", "미반영"],
        );
        assert_eq!(n, 1);
        let (s, n) = append_delta(&s, &["2026-01-02", "-", "plan.md", "c", "why", "미반영"]);
        assert_eq!(n, 2);
        let d = parse_deltas(&s);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].cell(4), r"a\|b");
        assert!(!d[0].resolved());
        let s = resolve_delta(&s, 1).unwrap();
        let d = parse_deltas(&s);
        assert!(d[0].resolved() && !d[1].resolved());
        assert!(resolve_delta(&s, 9).is_err());
    }

    #[test]
    fn append_creates_table_when_missing() {
        let (s, n) = append_delta("# Deltas\n", &["d", "t", "x", "c", "r", "미반영"]);
        assert_eq!(n, 1);
        assert_eq!(parse_deltas(&s).len(), 1);
    }

    #[test]
    fn resolved_status_values() {
        assert!(is_resolved("반영됨"));
        assert!(is_resolved("Resolved"));
        assert!(!is_resolved("미반영"));
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_819), (2027, 1, 1));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    }
}
