//! `Place`: where in a file a finding is.
//!
//! Pattern: Value object with a checked constructor and ONE text form (`path:line:column` or `path:line:column..line:column`).

use crate::FindingProblem;

/// The longest path, in bytes.
pub const PATH_MAX: usize = 512;

/// A line and a column, both counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    line: u32,
    column: u32,
}

impl Position {
    /// The position `line`, `column`.
    ///
    /// # Errors
    /// `BadPosition` when either is 0.
    pub const fn new(line: u32, column: u32) -> Result<Self, FindingProblem> {
        if line == 0 || column == 0 {
            Err(FindingProblem::BadPosition)
        } else {
            Ok(Self { line, column })
        }
    }

    /// The line, from 1.
    #[must_use]
    pub const fn line(self) -> u32 {
        self.line
    }

    /// The column, from 1.
    #[must_use]
    pub const fn column(self) -> u32 {
        self.column
    }

    fn parse(text: &str) -> Result<Self, FindingProblem> {
        let (line, column) = text.split_once(':').ok_or(FindingProblem::BadForm)?;
        let number = |part: &str| {
            let plain = !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
                && !part.starts_with('0');
            plain
                .then(|| part.parse::<u32>().ok())
                .flatten()
                .ok_or(FindingProblem::BadPosition)
        };
        Self::new(number(line)?, number(column)?)
    }
}

/// A place in a file: a relative path and a start, optionally an end (a range). Made only by [`Place::new`] and [`Place::parse`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    path: String,
    start: Position,
    end: Option<Position>,
}

fn path_is_good(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= PATH_MAX
        && !path.starts_with('/')
        && !path
            .chars()
            .any(|c| c.is_control() || c == '\\' || c == ':')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != ".." && part != ".")
}

impl Place {
    /// The place at `start` (to `end`, when given) in `path`.
    ///
    /// # Errors
    /// `BadPath` for an empty, absolute or too long path, a part that is empty, `.` or `..`, a backslash, a colon or a control character;
    /// `EndBeforeStart` when `end` lies before `start`.
    pub fn new(path: &str, start: Position, end: Option<Position>) -> Result<Self, FindingProblem> {
        if !path_is_good(path) {
            return Err(FindingProblem::BadPath);
        }
        if end.is_some_and(|end| end < start) {
            return Err(FindingProblem::EndBeforeStart);
        }
        Ok(Self {
            path: path.to_owned(),
            start,
            end,
        })
    }

    /// The place of the text form.
    ///
    /// # Errors
    /// `BadForm` when the colons or the `..` are missing, else the problem of the part ([`Place::new`], [`Position::new`]).
    pub fn parse(text: &str) -> Result<Self, FindingProblem> {
        let (path, rest) = text.split_once(':').ok_or(FindingProblem::BadForm)?;
        let (start, end) = match rest.split_once("..") {
            Some((start, end)) => (Position::parse(start)?, Some(Position::parse(end)?)),
            None => (Position::parse(rest)?, None),
        };
        Self::new(path, start, end)
    }

    /// The relative path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The start.
    #[must_use]
    pub const fn start(&self) -> Position {
        self.start
    }

    /// The end of a range, when there is one.
    #[must_use]
    pub const fn end(&self) -> Option<Position> {
        self.end
    }
}

impl std::fmt::Display for Place {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}:{}", self.path, self.start.line, self.start.column)?;
        if let Some(end) = self.end {
            write!(f, "..{}:{}", end.line, end.column)?;
        }
        Ok(())
    }
}
