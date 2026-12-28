---
id: readers-of-the-implicit-outward-normal-read-poison-on-a-spline-face
kind: issue
title: Readers that call implicit_outward_normal on a face's carrier read poison on a spline face, an escalation or a kernel fault where it is a limit
status: open
opened: 2026-11-27
priority: P2
cost: M
refs: [other-readers-map-a-declined-face-normal-to-a-kernel-fault]
---


Filed by the LATHE declined-normal lane (`lathe/declined-normal-readers`,
2026-11-27). It is the blind spot of that lane's sweep: readers that
never ask `face_normal`'s doors, so never see `NoNormalAt`.

## What

`geom_brep::implicit_outward_normal` (and `face_normal::surface_outward_normal`
over it) folds `implicit_gradient`, whose `Nurbs` and `Approx` arm is
`poison_vec()`. The boolean admits `Nurbs` operands
(`boolean::reduce::boolean_arm_exists`). So a reader that calls it on a
face's carrier without asking the kind reads a poison normal on a
spline face:

- **If the poison reaches a decided margin**, the margin is `Indeterminate`
  (`MarginKind::Invalid`). The refusal is typed, but it reads as an
  in-band escalation, where it is the reading's limit.
- **If the reader tests for poison itself**, it decides what the poison
  means. `splitting::join::leave_on` reads it as a cone apex and
  refuses `JoinError::SectionInvariant`. **A spline face cannot reach it**:
  `splitting::classify::carrier_gate` refuses every `Nurbs`, `Approx`
  and `Spindle` face before the split reads any crossing (PR 7828's
  review).

So every production hit refuses typed, as an escalation. That is
misclassified, not silent and not a fault, which is why this is P2.

## Hit list

`grep -rn "implicit_outward_normal(\|surface_outward_normal(\|chart_outward_normal(" crates/topo/src`,
less `face_normal.rs`. None of these was checked for a kind guard
upstream. Each feeds a decided margin:

- `boolean/reduce.rs` (≈2186): a junction's glued face, `junction_end_which`;
- `boolean/reduce.rs` (≈2406): `face_corner_within_pi`;
- `boolean/trace.rs` (≈527): `crossing`, through `surface_outward_normal`;
- `injective.rs` (≈1453): `chart_outward_normal`, from a chart normal the
  caller holds, so likely not this shape;
- `ruled_region.rs` (≈701): a ruled region, so a quadric by construction,
  likely not this shape;
- `splitting/join.rs` (≈434): `leave_on`, gated as above.

Five more hits are test code and are not in this item:
`boolean/contact_verify.rs` (≈1572, ≈1619) and `bound_side.rs`
(≈1795, ≈2115, ≈2366).

## Done when

Each hit either asks the kind first (a spline face refusing as the
reading's limit, typed), or states why no spline face reaches it. One
door that reads a face's outward normal at a point on its carrier, and
says why where it reads none, would serve them all
(`face_normal::face_outward_normal_at_foot` is that door for the
analytic kinds).

## 2026-12-24: the split's reader is reached by a spline face

The split's carrier gate passes a `Nurbs` wall
(`sectarms/a-plane-splits-no-loft-its-wall-reaches`), so `leave_on` is no
longer gated. Each null-edge half on such a wall carries the germ its cut
was read at (`SplitReduction::section_germs`) and takes its direction from
that, so none asks `leave_on`, whose poison arm stays the guard.

## Read 2026-12-26 (nothing run)

The hit list by function, as the same grep reads now:

- `boolean/reduce.rs`: the junction-end reader and `face_corner_within_pi`
  both call `implicit_outward_normal` on the face's described carrier with
  no kind check in the function itself. Upstream guards were not traced.
- `boolean/trace.rs` `crossing`: no spline face reaches it. Each caller
  goes through `meetings` first, whose opening lines refuse `Nurbs` and
  `Approx` as `TraceFault::Unsupported`. This hit is settled until
  `work/trace/a-spline-or-approximating-face-has-no-trace.md` lifts that
  refusal, which then has to give `crossing` a spline normal.
- New since the list: `census/run_sheets.rs` `Side::normal` is safe, its
  `Sheet::Spline` arm reads the chart jet instead. `census/off_surface.rs`
  drops a poison cosine (`filter(!is_poison)`), so a spline face there is
  passed over and not escalated.

What is left to trace is whether a spline face reaches the two `reduce.rs`
readers (both in `junction_window`, over a glued rim junction's faces).
A junction can likely hold one: `rim_wedge.rs` reads a spline face at a rim
through its chart image (`rim_image`) and does not turn the kind away.
`junction_window` has two call sites in the edge × face sweep, one end on
the carrier and both ends on it; neither was traced for a kind guard.
