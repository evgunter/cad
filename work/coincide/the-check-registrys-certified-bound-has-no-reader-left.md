---
id: the-check-registrys-certified-bound-has-no-reader-left
kind: issue
title: run_checks asks for a certifying scalar, though no check reads a bracket any more
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found while the connectedness check stopped classifying shells
(`perf/count-solids`).

`run_checks`, `run_checks_on` and `run_checks_at_rest_on`
(`crates/editor-core/src/checks.rs`) are bound `at_rest::LocalizeLane +
CertifiedBounds + topo::CertifiedPolicy`. No resident under them names
either certified bound: `checks/pieces.rs` asks `Decide + AtRestPolicy`,
and nothing in `checks/at_rest.rs` or its modules asks more than
`LocalizeLane`. The reason recorded for the bound (`geom-core/src/real.rs`,
the entry dated 2026-08-29, ratified by Ev in conversation) names two
readers of a bracket, `SolidSeparation::certify` and `classify_shells`, and
no check calls either now.

What the bound still does is refuse a dual at compile time, which that
entry also gives as a reason: a dual grants no certificate (DL1). So the
choice is between keeping it for that and saying only that, or taking it
off with its three `// bounds: checks` markers and the entry in
`scripts/gates/bounds-allowlist.sh`. The entry is Ev's, so removing it is a
question for Ev.

So that entry's text is out of date too: it says the bracket-derived
verdicts of those two decide whether a finding is emitted. It is left as it
is, to be put right with whatever is decided here.


## Read 2026-12-26 (nothing run)

Who runs the registry, and at which scalars: outside tests the callers are
`viewer::evalseam` (`run_checks_at_rest_on`) and `pncad-py`
(`py/checks.rs`, `product_memo.rs`). `LocalizeLane` (`checks/at_rest.rs`)
is implemented for `f64`, `Probe`, `Interval`, `Dual` and `Sym`. So with
the certified bounds off, nothing else in the signature keeps a dual out:
`LocalizeLane` admits it and answers `Unlocalized::Lane`. The certified
bounds are the only thing that refuses a dual, as the row says.
`topo::CertifiedPolicy` requires `geom_core::Certifies` itself
(`props.rs`).

Not a duplicate and not fixed: the three `// bounds: checks` markers and the
bounds are all still there.
