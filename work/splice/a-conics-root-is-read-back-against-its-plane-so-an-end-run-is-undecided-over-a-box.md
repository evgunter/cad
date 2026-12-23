---
id: a-conics-root-is-read-back-against-its-plane-so-an-end-run-is-undecided-over-a-box
kind: issue
title: The end rule reads a conic's root back against the plane it is a root of, a zero by construction, so over a box the run is undecided and a pin turned about x loses its certificate
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [delete-the-box-scalar-sweep-leaf-switch]
---


Found by `boxfinish/a-turned-pins-census-over-a-real-box`, on a scratch
merge of the switch's deletion with main (`05b661ad1c`) and that unit's
two prototype fixes. **It takes a certificate main gives**, so it stands
before the deletion.

**The case.** A pin of radius 0.5 ± 1e-4 and height 2, turned an eighth
of a turn about x and set beside a unit cube whose edge crosses it. Main
certifies it in one leaf. With the gate at the body's own node the leaf
refuses on 80 `curve_face_end_run_at`, `[−1.2e-7, 1.2e-7]` at ± 1e-4;
still undecided at ± 1e-5 and at ± 1e-3. A bore reads 32 of them with
every number of its document in the box, and none with the radius alone.

**What reads wide.** `place_by_runs` asks the run from a conic's root to
an end (`curve_face/cross.rs`, `on`). `run_within_reading`
(`curve_face/carrier_distance.rs`) reads the distance of both ends of the
run, so it evaluates the carrier at the root and measures that point
against the plane it is a root of. That is zero by construction. Its
expression takes the root's angle and then its sine and cosine, and only
the first-order part cancels (linear part 1.7e-12, remainder 1.2e-7).
The normal form neither proves it zero nor encloses it (17 terms over 3).

For a line and a plane the root is already never read
(`line_run_from_a_root`), for this reason.

**A direction (inferred, not built).** On a circle the height over a
plane is one harmonic, so its difference from the root's height factors
as `2A·sin((θ − θ*)/2)·sin(…)`: read from the run's length and the end,
with the root's own height never formed. A root a search found is not
zero by construction, so its enclosure stays owed there.

**What done is.** The pin turned about x certifies in one leaf at ± 1e-4
and ± 1e-3 on a merge with the deletion, and `f64`'s record does not move.
