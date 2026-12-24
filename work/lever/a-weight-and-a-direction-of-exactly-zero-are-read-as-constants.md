---
id: a-weight-and-a-direction-of-exactly-zero-are-read-as-constants
kind: issue
title: A weight of exactly zero, and a direction of exactly zero, take an arm by value and leave a constant or another expression
status: open
opened: 2026-12-24
---

**What happens.** Two readers branch on a value that is exactly zero at this
run's parameters, and the arm they take is another expression than the one
other parameters would take. A decision levered by it then re-values to
another margin than the build there decides (EX2, and the header of
`crates/editor-core/tests/revalue_corpus.rs`).

- `crates/geom-brep/src/extent.rs`, `Spread::weighted`: a weight whose
  `point_value()` is `0.0` gave the bounds as the literal `T::zero()`.
  **Cured** (2026-12-24, BOXFINISH): the bounds are the greater and the
  lesser of the two products, one expression at every weight. What is left
  of this row is the next.
- `crates/topo/src/link.rs`, `Distance::of_dirs`: `lesser` with a
  `point_value()` of `0.0` drops the first term of the minimum.

**What is not known.** No `revalue` row reads either today, and neither was
driven: they are found by reading, in the sweep for the contact reader's
`Norms::magnitude`, which had the same shape and did part a row. In both a
weight's sign is also asked (`structure_ascends`), so the arms taken either
side of zero differ too, and the exact zero is one case of three.

**A cure that fits the contact reader's case.** Where the two arms agree at
zero, the choice is `Real::select_le_zero`, which the expression holds.
