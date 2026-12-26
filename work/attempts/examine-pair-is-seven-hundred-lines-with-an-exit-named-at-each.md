---
id: examine-pair-is-seven-hundred-lines-with-an-exit-named-at-each
kind: issue
title: The sweep's examine_pair is some 700 lines, and what each of its exits names its candidate is hard to check
status: open
opened: 2026-12-25
priority: P3
---


`crates/topo/src/boolean/reduce.rs`, `examine_pair`: one edge against one
face, in some 700 lines, with an exit at every arm. Each exit says what the
search makes of the pair (`Examined::{Clear, Stands, Deferred, Split}`), and a
pair named clear leaves nothing on the record, so an exit that names wrongly
is a wrong certificate. Whoever checks that reads the whole function. Found by
the review of PR 10503, which moved it out of the sweep's loop and left its
arms as they were.

**A likely cure**: a function to each arm (the curved face, the lying line,
the conic, the two ends, the crossing), each answering `Examined`, so that an
arm's names are read in one place.

**Done** when no arm's naming needs another arm read to check it.
