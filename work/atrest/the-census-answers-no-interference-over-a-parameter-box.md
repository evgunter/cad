---
id: the-census-answers-no-interference-over-a-parameter-box
kind: issue
title: The ⊔ census answers no interference over a parameter box: at Interval the overlap is unlocalized at nominal and the product does not finish over a box; at Sym the registry nests a session or does not return
status: open
opened: 2026-12-10
priority: P2
cost: H
---


## Finding

Filed by SYM from `work/sym/the-chain-demo-detects-no-self-intersection.md`
(measured 2026-12-10, release at opt-level 1, default ε).

The ratified door for "two parts share material" is the `⊔` census
(DESIGN.md `[operations.operators]`: `⊔` "reports an overlap as an
interference finding"). On the tour's four-link chain
(`demos/tour/src/chain.rs`, a `⊔` of four bars, five pins and a target,
adjacent bars butted end to end) it answers on the advisory lane and on
no certified one:

- **`f64`, per draw** (`run_checks`, `CheckEvidence::Interference`):
  at nominal the adjacent bars are contact rows and do not overlap; at
  each of the study's 512 draws every adjacent pair is reported
  overlapping (512/512 at each of the three joints). This works.
- **`Interval`, nominal box** (`EvalOptions::param_box` at the
  analyzed box's nominal): the census decides the same overlaps, but
  every one is `Overlap::Unlocalized` ("this evaluation's scalar has no
  lane to intersect them", `checks/at_rest.rs` `LocalizeLane`, whose
  default is the one `f64` overrides).
- **`Interval`, the whole analyzed box (±3σ per joint)**: `run_checks`
  refuses `ChecksError::Product`: the product does not finish, 33 ×
  "an edge's stored curve does not certify against its faces … Recourse:
  narrow the box, or evaluate at the symbolic scalar".
  This is the mechanism of BOXFINISH's
  `work/boxfinish/a-chains-link-refuses-at-an-edges-stored-curve-with-the-box-arm-off.md`
  (same chain, the same "stored curve does not certify" at the edge
  certificate). Its fix reaches `drive.rs`, which is BOXFINISH and
  CERTREAD ground, so the plain-`Interval` half of this row waits on
  it.
- **`Sym<Interval>`, the whole box**, evaluated inside
  `geom_core::sym::with_session_retry` (the leaf certifies there:
  `demos/tour/src/chaintol.rs`) and the registry run after the session
  closes: the same 33 refusals.
- **`Sym<Interval>` with the registry run inside the session**: the
  default configuration panics on a nested session (filed on COINCIDE:
  `work/coincide/run-checks-inside-a-symbolic-session-nests-the-coincidence-doors-session.md`);
  with `unproven_coincidence: Advisory::Off`, the census at the NOMINAL
  box had not returned after 12 minutes and was killed.

So on the certified lane nothing says "these two parts interpenetrate
over this box" or "they do not": the drive (`pncad::analysis::drive`)
reads assertions per leaf and never the census, and the census itself
does not run over a leaf. The chain's study states the interference on
its advisory lane only (`demos/tour/src/mcchain.rs` `interference`).

## What a fix needs

A census over one certified leaf, read the way `drive::assertion_at`
reads an assertion: the leaf's replay at its own lane, the product
gathered there (it finishes there, or the leaf would not have
certified), the pairs decided at that lane, and an overlap localized or
honestly unlocalized. Whether a per-leaf census belongs to the drive's
report or to a door beside `assertion_at` is the design half.
