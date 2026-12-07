---
id: main-red-two-pi-seam-slow-rows-at-the-default-eps
kind: issue
title: main red: two pi_seam slow rows fail at the default eps on main 35edaedac and 6725808b15, so any PR editing their file reds its gate
status: closed
opened: 2026-12-07
priority: P1
cost: M
closed: 2026-12-07
pr: 8705
---


Found by HELDRECORDS `rim-wrap` (PR 8688), whose diff edits
`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs` and so runs
that file's slow rows at the gate.

## Measured

Both fail identically on a clean worktree of `origin/main` at
`35edaedac` (local, `cargo nextest run -p sweep --test all`, default ε)
and on PR 8688's gate (`test (kernel)`, slow set), whose diff does not
change what either test reaches:

- `pi_seam_and_kiss_through_the_boolean::a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
  (`pi_seam_and_kiss_through_the_boolean.rs:892`): "k = 0.9, order 0:
  refuses". The union at `k = 0.9` builds in member order 0, where the
  row pins the wall root's escalation. The same row is listed at 1e-6
  in `main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c`.
- `pi_seam_and_kiss_through_the_boolean::the_sphere_capped_tube_turned_within_a_hair_of_aligned`
  (`:1530`): "turned 0.005729577951308232°, tube ∪ cap: builds:
  Err(Escalated { decision: Coincidence(SectorSide, Moot), … margin
  −4.99999974756804e-9 … predicate curve_face_departure })".

The TANG rows that last pinned these
(`a-rim-offset-half-the-zero-band-builds-in-one-member-order-only`,
`a-near-aligned-capped-tube-refuses-by-operand-order`) are closed.

## Done when

Each row is green on main at the default ε, or re-pinned to what main
does with the reason.

## 2026-12-07 — Bisected and re-pinned (HELDRECORDS `pi-seam-main-red`)

Both rows are red on main at `136eef5b8` and green on the branch at ε
1e-9, 1e-6 and 1e-12. Bisected with `git bisect run --first-parent`, the
one row alone:

- **`a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders`
  turned at PR 8039** (`splice/stretch-reading`, merged 2026-12-02; good
  at `dc4b0d955`, where its pin last moved). The `±0.9` arm no longer
  escalates the meridian root's chord (`curve_pair_span_end_chord`). Both
  member orders build at every ε: census `(4, 7, 5, 1)`, tier 3, the rim
  keeping the first operand's circle, each order's volume within
  `slack(k)` of the closed form (about `0.3·k·zero·V` off), and the two
  orders equal to `2e-15`. It is the answer
  `work/germ/boolean-in-span-readings-of-grazing-roots-are-levered-by-arc-length.md`
  said a slope-levered reading would give: the offset is inside the zero
  band. Better, so re-pinned to the build: `k ∈ {0, ±¼, ±½, ±0.9}` build
  alike. No order asymmetry.
- **`the_sphere_capped_tube_turned_within_a_hair_of_aligned` turned at
  PR 8579** (`splice/germ-plane-since-7920`; good at `dd11fe763`). At
  `apart = ±√(R·escalate)` the union refuses in both orders
  `Coincidence(SectorSide, Moot)` on `curve_face_departure`, margin
  `apart²/2R = escalate/2`, which is in band at every ε. That is the reading
  `work/splice/a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure.md`
  closed as the honest answer (C5's end rule leaves the gray zone
  undecided). It is a typed refusal that a ruling stands behind, so the row
  pins it, matched on the decision, the predicate and the margin to
  `1e-3·zero`, not behind `pinned_red`. ∖ and ∩ still part the pair at
  that pose, at every ε. That op asymmetry is filed on SPLICE's slate,
  P3:
  `work/splice/the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part.md`.

The file's 28 rows run at each ε (`--run-ignored all`): 26 pass. The two
reds are `#[ignore]`d and outside every gate:
`a_slab_on_a_bores_rulings_from_inside_answers_every_op` (disabled red,
`work/tang/a-slab-on-a-bores-rulings-from-inside-refuses-at-the-join-in-every-op.md`)
and the probe `narrow_review_corner_on_ball_battery`.
