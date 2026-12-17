---
id: a-volumes-sign-is-read-off-its-interval-re-derivation-at-every-door
kind: unit
title: a volume's sign is read off its interval re-derivation at every door, and the stated rounding bound goes
status: closed
opened: 2026-12-11
priority: P1
cost: M
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/certified-role
refs: [8299, 8350, 5119]
closed: 2026-12-15
pr: 9016
---


Cut from the re-posing census's question on a volume sign read with no
interval lane (`topo::props::rounding_bound`, `certify_role`'s
`lane_free` arm). Three designers agreed on their first reports, and
each corrected the question: "a scalar with no interval lane" is not a
kind of scalar. Not put to Ev: the answer applies D10 (a role is read
off the certified sign of its volume, by its enclosure alone), DL3 and
DL5.3 as written, and the principle of PR 8299.

## The finding

`certify: Option<T::QuadLane>` holds two different things under `None`,
and the stated bound (`ROUNDING_TERMS · u · Σ_f (n_f + 1) · R_f · D_f²`,
"a stated bound, not a certificate") was written to fill the gap.

1. **A structural door at a certifying scalar** (`f64`, `Interval`,
   `Probe`, `Sym`). The scalar has the lane; the door does not pass it.
   The one argument carries both the measuring lane (certified
   quadrature) and the certifying read (the closed-form faces re-derived
   at `Interval`), so giving up the first gives up the second.
   `role_walk` already takes `measure` and `certify` apart, and
   `solid_contain::at_infinity_side` measures in closed form and
   certifies through the lane.
2. **A dual.** Its value scalar certifies. A role is a selection, with
   no tangent; DL5.3 takes a selection at a dual on its value alone, and
   DL3 gives a door's finding at a dual to the base scalar on the value
   channel. Today a dual build reads `[V − b, V + b]` where its base
   reads the re-derivation, so the two can differ.

## What is built, in two halves

- **This unit, now:** at every certifying scalar a role read certifies
  through the scalar's own interval re-derivation, at the structural
  doors too (they keep "measured in closed form; a face needing
  quadrature refuses typed"). After it, the lane-free arm is reachable
  only at a dual.
- **The dual half** is BOXFINISH's ground: its dispatched units
  `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` and
  `a-bodys-stored-numbers-map-to-the-base-scalar-by-one-total-map` apply
  the value-channel read to one caller. The designers' answer does it
  once, in the reader (`certify_role` / `role_walk`), so the piece sort,
  `at_infinity_side` and every other caller inherit it. This unit builds
  that reader shape where it can without the body map, says what is
  left, and deletes `rounding_bound`, `ROUNDING_TERMS`, the `lane_free`
  arm and `SignLimit::Scalar` only when nothing reaches them. If a dual
  still reaches them, they stay, charged as they are, and the deletion
  is a row parked on BOXFINISH's unit; no dual read is turned into a
  refusal to get there.
- `[geom-brep.face-anchored.bound]` in `crates/geom-brep/README.md`
  describes `rounding_bound` and goes with it (written by an agent's fix
  pass in PR 6505; `git log -S` finds no ruling of Ev's behind it).
- The docs of `classify_shells_structural`,
  `validate_geometric_structural` and `validate_pseudomanifold_structural`
  that still say "decides on the walk's own sums" are rewritten.

## What moves

`shell_role_reader::a_needles_orientation_through_the_structural_doors`
(a valid needle refused `VolumeSignUnresolved { Scalar }` at the
structural door where the certified door validates it) and
`tier3_tests::a_lane_free_read_never_takes_the_rounded_sums_sign` are
re-stated on the certified read. Moves are toward a decision; any body
that newly refuses goes to the orchestrator before the PR branch is
pushed.

## Not this unit

Whether the `_structural` doors earn their place (no production caller
outside `topo/examples/lane2_e2e.rs`): PR 8350's units decide what a
validator at a dual means. `loop_winding`'s
`T::quad_lane().ok_or(Unwound::Uncertified)` and
`QuadLaneOf::material_sign` are the same conflation one reading over
and are filed, not built.

**Tier:** single FULL review on Fable 5.2 (M: a typed door's contract
changes; the claims are whether any role can now be read uncertified).
