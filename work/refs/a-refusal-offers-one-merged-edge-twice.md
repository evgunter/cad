---
id: a-refusal-offers-one-merged-edge-twice
kind: issue
title: A refusal offers one merged edge twice, and can offer a name that does not resolve at its read
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by FACELOOP's probe (2026-12-26), measured on a pipe whose bore rim
is two arcs and is cut by one keyway: both arcs' names refuse, and the
offers hold `Merged([arc 0, arc 1])` twice.

`resolve_impl` (`crates/editor-core/src/resolve/mod.rs`) does
`offers.extend(merge_offers(new.eval, name))` with no check that an offer is
already there. The arm just below it, for a fragment's base, has the check.

`merge_offers` also reads every table of the evaluation, and not the one of
the read that failed. So it offered a name that does not itself resolve
there (seen where two keys are cut by two subtracts: five offers, three of
them distinct, one of which does not resolve).

Fix: one list without repeats, and only names that resolve at the read. The
first half is one line. Check for the second whether an offer from another
table is ever wanted.
