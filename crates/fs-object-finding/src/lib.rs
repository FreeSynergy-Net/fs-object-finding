//! Pattern: Value kinds of the object contract – the finding of a check: where (a place in a file), how serious (a level) and which rule.
//!
//! A check (an operator of the kind `Check`, see `fs-core-operators`) reads code and gives the list of findings; a finding is DATA, never a
//! refusal. One kind of finding for every producer: the lint rules and the diagnostics of a build. This crate holds the values and their
//! text forms; it holds no rule and no file access.
//!
//! The text forms: a place `path:line:column` or `path:line:column..line:column` (lines and columns count from 1; the path is relative, with
//! `/`, without `..` and without `:`); a level `error`, `warning` or `note`; a rule name lower case words joined by `-`.
//!
//! The crate depends on `fs-core-objects` among the FreeSynergy crates.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod finding;
mod kinds;
mod level;
mod place;
mod problem;
mod rule;

pub use finding::Finding;
pub use kinds::{FindingLevel, FindingPlace, FindingRule};
pub use level::Level;
pub use place::{PATH_MAX, Place, Position};
pub use problem::FindingProblem;
pub use rule::{RULE_MAX, Rule};
