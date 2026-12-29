# fs-object-finding

The finding of a check (a lint rule over code) as value kinds of the object contract: a place in a file (`path:line:column` or a range), a level (`error`, `warning`, `note`) and a rule name. A check (an operator of the kind `Check`) gives a list of findings; a finding is data, never a refusal. One kind of finding for every producer, the lint rules and the diagnostics of a build.

This crate holds the values and their text forms. It holds no rule and reads no file.

Written with AI help (Claude Sonnet 5.5).
