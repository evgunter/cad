---
id: a-boxed-lofts-copies-census-differs-from-the-one-at-the-nominal
kind: issue
title: Two copies of a boxed loft give four more census findings over the box than at f64
status: closed
priority: P2
cost: E
opened: 2026-12-24
closed: 2026-12-26
pr: 10798
---

## Finding

`a_boxed_lofts_copies_census_as_at_the_nominal::a_boxed_lofts_copies_census_as_at_the_nominal`
(`crates/editor-core/tests/a_boxed_lofts_copies_census_as_at_the_nominal.rs:77`)
fails its last assertion, "the same findings over the box". The four pairs
of rails agree. Over the box the census says 37 findings and at `f64` 33:
the four more are `CensusEscalated`, among the `UnrecordedContact`s that
come first in both lists.

Measured on a cloud session's box, dev profile, default ε, once on each of
two commits of main: `a49f608ca5` and `d58e082365`, both of 2026-12-24. The
same four on both. It takes 70 s there and is in the slow set, so no PR
gate runs it unless the diff edits its file.

Not looked at: which four pairs escalate, since which commit, and whether
the nightly has it red.

**Closed 2026-12-26.** The row passes on main at 6f56cef9e00 (default ε, 60 s). It was one
finding with `boxfinish/main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not`.
