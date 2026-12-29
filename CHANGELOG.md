# Changelog

Version = tag.

## 0.1.0

- **Added (AI-written, Claude Sonnet 5.5): the kinds `FindingPlace`, `FindingLevel`, `FindingRule` and the values `Place`, `Position`, `Level`, `Rule`, `Finding`.** The text forms: a place `path:line:column` or `path:line:column..line:column` (a relative path with `/`, without `..` and `:`, up to 512 bytes; lines and columns from 1), a level `error`, `warning` or `note` (ordered by weight), a rule name of lower case words joined by single `-` (up to 64 bytes). A text that breaks a rule is refused with a code (`FindingProblem`). Rows through the object contract and the golden declaration rows (all `Open`, sight everyone).
