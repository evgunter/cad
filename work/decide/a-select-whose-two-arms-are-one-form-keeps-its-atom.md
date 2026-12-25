---
id: a-select-whose-two-arms-are-one-form-keeps-its-atom
kind: issue
title: a Select whose two arms are one form keeps its atom, so a gap zero as a form over an arc's crests reads not zero
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero]
---


Filed by COINCIDE's `two-caps-flush-on-one-constant-plane-are-not-shown-identically-zero` lane, 2026-12-21, from a measured replay.

## Finding

Two planar faces on one plane, one of them bounded by a circle (a pin's start cap flush with a plate's, `crates/editor-core/tests/two_caps_flush_on_one_plane.rs`), replayed with every variable a symbol. The kernel's verdict (`topo::boolean::seated_pair_decided`) stands on three Zeros. The plane ladder's tilt and offset are `0` as forms and discharge. The gap over the faces (`geom_brep::plane_gap::FacesReach::sup`) does not. Its early form, rendered twelve atoms deep, is

```text
max(max(0, abs(abs(max(min(max(0, select(min(π − 2·abs(atan(1)), 0), 0, 0)),
                           max(0, select(min(−abs(π) + π, 0), 0, 0))), 0)))),
    abs(abs(max(min(max(0, select(min(π − 2·abs(atan(1)), 0), 0, 0)), …), 0))))
```

The circle's cover reads the gap through `geom::curves::boxes::ArcWindow::extent`, whose crest test is a `select_le_zero(crest, end)`. The gap's normal and offset are zero as forms, so both arms are the zero form. The `Select` door in `combine` (`crates/geom-core/src/sym.rs`, the `SymOp::Select` arm) folds only where A0 reads a constant rational decision or the decision read certifies its sign. Its own comment says a both-candidates-equal fold "would still have to prove the decision describable, and does not happen here". Here the decision is `min(π − π/2, 0)`, exactly `0`. A0 cannot read it as a rational, and the decision read declines a tie by design (`signed::read_decision`'s docs). So the atom stays, and every `max`/`abs` above it stays, around a form that is zero whichever arm is taken.

## What is open

Two ways the atom goes, either of them this program's call:

1. **Fold `select(d, x, x)` to `x`.** At `f64`, `select_le_zero(NaN, x, x)` is NaN (`crates/geom-core/src/real.rs`), so the fold changes the function where `d` is not describable. Whether that matters under E12's conditioning (a theorem only where the construction takes the decisions it took) is the question the code comment leaves open.
2. **Fold the decision, a closed constant.** Both decisions quoted above are constants with no symbol in them. `min(−abs(π) + π, 0)` needs only `abs(π) → π`; `min(π − 2·abs(atan(1)), 0)` needs the sign of a constant. An A0-family constant fold (cf. the closed `a0-leaves-max-and-min-of-constants-opaque`, which taught A0 `max` and `min` of two constants) would read each decision exactly and fold the `Select` on its value, with no NaN question, since a closed constant is describable.

The coincidence door no longer waits on this, but for two cylinders. It reads two carriers over their ball (`topo::boolean::seated_carriers_over_ball`), whose bound is zero as a form wherever the carriers are.

Consumers that would read this atom away: `topo::one_record`'s class reading (`PlaneGap::of` over a merged face's region), and `editor_core::coincide::replay::prove_row`'s second rung, which reads the row's own margin (for a plane glue row, the same faces' gap) to discharge it and to say why not. Any other reading of a quantity through an arc's crests that a door asks the tier about meets the same atom: a margin read over a curved region whose function vanishes identically.
