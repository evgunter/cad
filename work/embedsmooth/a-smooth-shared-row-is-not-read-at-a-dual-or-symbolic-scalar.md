---
id: a-smooth-shared-row-is-not-read-at-a-dual-or-symbolic-scalar
kind: issue
title: A smooth shared row is not read at a dual or symbolic scalar, so a loft states its smooth junctions on one wall there
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by the loft-shared-row lane (2026-12-20).

**The gap.** The contact reader's net identity reads a shared row as one net only where `Posed::same_row` (`crates/geom-brep/src/contact.rs`) holds. That check compares the two charts' knots and row with `Real::same_value`. `same_value` is `false` at a dual (`Real`'s default), at `Sym` and at the recording scalar. At those scalars a shared row's certificate always falls to the crease reading (`ssi::row_crossing`, from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`). That reading proves a crease crossing, but it cannot read a smooth junction, where the walls touch along the row. It returns `Unread`, and the certificate escalates with `shared_row_crossing`.

**Where it bites.** The loft offers each wall–wall junction the nets hold value for value as a shared row (`one_row` in `crates/sweep/src/loft.rs`). Where the certificate refuses, `state_junction` states the junction as its image on one wall. At `f64` and `Interval` a smooth junction is stated as a shared row. At a dual or `Sym` the same junction is stated on one wall. The copy-out differential (`review_copy_out_differential`) therefore sees different descriptions for a loft with a smooth junction across those scalars. No fixture in its set has one today: its lofts' junctions are creases.

**What would close it.** A net identity that holds at every scalar. One way is to compare the value channel, as `one_row` does with `SpanLocate::structure_bracket`, because the builder shares the row's control points bit for bit. Another is to read a smooth junction without the identity. The derivation records at `Sym` and at the recording scalar are why `same_value` answers `false` there, so whichever reading is chosen must keep them.
