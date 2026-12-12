//! Files embedded into the binary at build time.

pub const SKILL: &str = include_str!("../kit/SKILL.md");
pub const CONSTITUTION: &str = include_str!("../kit/constitution-addendum.md");
pub const CLAUDE_MD: &str = include_str!("../kit/CLAUDE.md");
pub const DELTAS_TEMPLATE: &str = include_str!("../kit/deltas-template.md");

pub const BEGIN: &str = "<!-- spec-superpowers:begin -->";
pub const END: &str = "<!-- spec-superpowers:end -->";
