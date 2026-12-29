//! `Rule`: the name of the rule that gave a finding.
//!
//! Pattern: Value object with a checked constructor – lower case words joined by single `-` (the shape of a registry key).

use crate::FindingProblem;

/// The longest rule name, in bytes.
pub const RULE_MAX: usize = 64;

/// The name of a rule: `file-length`, `module-doc`. Made only by [`Rule::parse`].
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rule(String);

impl Rule {
    /// The rule named `name`.
    ///
    /// # Errors
    /// `BadRule` when `name` is empty, longer than [`RULE_MAX`], does not start with a lower case letter, holds anything but lower case
    /// letters, digits and `-`, ends with `-` or has two `-` in a row.
    pub fn parse(name: &str) -> Result<Self, FindingProblem> {
        let first = name.chars().next().ok_or(FindingProblem::BadRule)?;
        let well_formed = name.len() <= RULE_MAX
            && first.is_ascii_lowercase()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && !name.ends_with('-')
            && !name.contains("--");
        if well_formed {
            Ok(Self(name.to_owned()))
        } else {
            Err(FindingProblem::BadRule)
        }
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Rule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
