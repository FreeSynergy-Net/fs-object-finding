//! `Level`: how serious a finding is.
//!
//! Pattern: Closed set – three words, in the order of their weight.

use crate::FindingProblem;

/// How serious a finding is. The order is the weight: a note is less than a warning, a warning less than an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// Something worth knowing.
    Note,
    /// Something that should change.
    Warning,
    /// Something that must change.
    Error,
}

impl Level {
    /// The word of the level.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    /// The level of `word`.
    ///
    /// # Errors
    /// `UnknownLevel` for any other text (the words are exact: no case folding, no spaces).
    pub fn parse(word: &str) -> Result<Self, FindingProblem> {
        match word {
            "note" => Ok(Self::Note),
            "warning" => Ok(Self::Warning),
            "error" => Ok(Self::Error),
            _ => Err(FindingProblem::UnknownLevel),
        }
    }
}
