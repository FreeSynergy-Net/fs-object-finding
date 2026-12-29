//! `FindingProblem`: why a text is no place, level or rule.
//!
//! Pattern: Value object – a plain code, compared by value. The code words are the names of the variants.

/// Why a text is no place, level or rule of a finding; the first rule it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FindingProblem {
    /// Not the text form of the kind (the separators are missing, too many or in the wrong place).
    BadForm,
    /// A path that is empty, absolute, longer than the limit, has a `..` part, an empty part, a backslash, a colon or a control character.
    BadPath,
    /// A line or a column that is not a whole number from 1.
    BadPosition,
    /// An end before the start.
    EndBeforeStart,
    /// A level that is none of `error`, `warning`, `note`.
    UnknownLevel,
    /// A rule name that is not lower case words joined by `-`, or longer than the limit.
    BadRule,
}

impl FindingProblem {
    /// The code word (the name of the variant).
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::BadForm => "BadForm",
            Self::BadPath => "BadPath",
            Self::BadPosition => "BadPosition",
            Self::EndBeforeStart => "EndBeforeStart",
            Self::UnknownLevel => "UnknownLevel",
            Self::BadRule => "BadRule",
        }
    }
}

impl std::fmt::Display for FindingProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for FindingProblem {}
