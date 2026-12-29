//! `Finding`: what a check found: the place, the level, the rule and the text.
//!
//! Pattern: Value object (plain data, compared by value) – the answer of a check is a list of these, never a refusal.

use crate::{Level, Place, Rule};

/// One finding. The text is the message key of the rule (a stable word, shown through the text objects of the translations), never a
/// sentence made in code; `fix` is an optional hint of the same kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Where.
    pub place: Place,
    /// How serious.
    pub level: Level,
    /// Which rule gave it.
    pub rule: Rule,
    /// The message key.
    pub text: String,
    /// A hint how to fix it (a message key), when the rule knows one.
    pub fix: Option<String>,
}
