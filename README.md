# fs-module-formats

The module that works WITH the installed format packages: "what format is this thing" (`fs-formats-finding`: find, settle, conflicts, evidence, sources) and "which objects are embedded in this text" (`fs-formats-embeds`: the reader of embedded objects through the commonmark links and html formats). Every notation and file format stays its own package `fs-format-<name>`; the shared words of the format kind are `fs-core-format`; a format package never depends on this module.

Written with AI assistance (Claude), reviewed by the maintainers.
