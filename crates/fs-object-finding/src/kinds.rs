//! The three kinds of object of a finding: `FindingPlace`, `FindingLevel`, `FindingRule`.
//!
//! Pattern: Template method with a sealed call – each kind brings its check, only the contract (`Object::make`) calls it.
//!
//! Plain vocabulary of a check, so every kind is `Open` (no mask), sight everyone, the widest ceiling for an AI seat. A weakening is a
//! breaking change of a kind: the golden row in `tests/declaration.rs` turns red and forces the `VERSION` step in the same head.

use fs_core_objects::{AiCeiling, CheckToken, Declared, Kind, Marking, Sight};

use crate::{FindingProblem, Level, Place, Rule};

macro_rules! finding_kind {
    ($(#[$doc:meta])* $kind:ident, $name:literal, $value:ty, $parse:expr, $text:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug)]
        pub struct $kind;

        impl Declared for $kind {
            const NAME: &'static str = $name;
            const VERSION: u32 = 1;
            const MARKING: Marking = Marking::Open;
            const SIGHT: Sight = Sight::Everyone;
            const AI_CEILING: AiCeiling = AiCeiling::ReadWrite;
        }

        impl Kind for $kind {
            type Value = $value;
            type Problem = FindingProblem;

            fn check(_token: &CheckToken, raw: &str) -> Result<$value, FindingProblem> {
                ($parse)(raw)
            }

            fn text(value: &$value) -> String {
                ($text)(value)
            }
        }
    };
}

finding_kind!(
    /// The kind of object "place in a file": `Object::<FindingPlace>::make(id, "crates/x/src/lib.rs:12:1")`.
    FindingPlace,
    "finding-place",
    Place,
    Place::parse,
    Place::to_string
);
finding_kind!(
    /// The kind of object "level of a finding": `error`, `warning` or `note`.
    FindingLevel,
    "finding-level",
    Level,
    Level::parse,
    |level: &Level| level.word().to_owned()
);
finding_kind!(
    /// The kind of object "rule of a finding": `file-length`.
    FindingRule,
    "finding-rule",
    Rule,
    Rule::parse,
    |rule: &Rule| rule.as_str().to_owned()
);
