---
id: a-split-refusal-cites-keys-with-no-site-accessor
kind: issue
title: a split's refusal cites the operand's entities by key, and no accessor reads them out for a node's site
status: open
opened: 2026-11-30
priority: P2
cost: M
---


Found by `vgeom/node-failure-site`'s sweep. A node's refusal now carries
its site in its operands' names (`NodeErrorKind::site`,
`crates/editor-core/src/eval/site.rs`), read from the kernel's
`BooleanError::site` (`crates/topo/src/boolean/site.rs`). A split
node's refusal, `NodeErrorKind::Split` (`eval/wire.rs`,
`verb_refused`'s `VerbError::Split` arm), wraps `topo::SplitError`,
whose `Finish(SplitFinishError)` arms cite the operand's entities by key
(about fifteen key fields in `crates/topo/src/splitting/finish.rs`,
`pub enum SplitFinishError`), and whose `Join(JoinError)` may too. There
is no `SplitError::site()`, so the evaluator cannot say where a split's
refusal stands and `site()` answers empty for it.

Wanted: `SplitError::site()` in the shape of `BooleanError::site`
(entries of `EntityId` plus an optional point, exhaustive with no
catch-all arm), keys tagged by the body each indexes (the operand, or
the split tool). The evaluator then reads them through `eval::site` in
`wire_split` (evaluator ground: BORDERS, TALLY).
