---
id: a-margin-less-a-bound-answers-the-side-the-bound-does-not-show
kind: issue
title: A reading less an upper bound is decided on both sides, though a bound shows only one
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`Margin::less` and `Margin::less_floored`
(`crates/geom-core/src/predicate.rs`) subtract one `f64` bound from a
reading. Where that bound is an upper one, a positive margin is an answer
and a negative one is not: the true quantity may be smaller than its
bound. The decision answers all three signs all the same. It is the fault
that `Margin::at_most` and its siblings no longer have for a bound by
itself.

Each caller outside tests, by reading and not by running:

**The other side is asked too, so the pair is sound.** Each asks the two
ends in turn and, where they disagree, adds a straddle by hand. They are
`Margin::less_between` written out, and would record one verdict there.

- `crates/geom-core/src/solved.rs:169`, `:174` (`decide_reaching`): less
  the reach, then plus it.
- `crates/topo/src/boolean/edge_join.rs:1200`, `:1204` (`past`): the same.
- `crates/topo/src/replace_face.rs:5056` (`within_eps_along`): the same.
- `crates/geom-brep/src/pair_section.rs:5136` (`within_span`): less
  `along`, then plus it, but only to refuse.
- `crates/geom-brep/src/pair_section.rs:5446`, `:5452` (`clear_of`): less
  `along`, then plus it and twice the zero, at two meters.
- `crates/topo/src/props/settle.rs:598`, `:605` (`relation_step`): holds at
  the worst end less the change, fails at the best end plus it.

**Only the side that the bound shows is acted on.** The other sign falls to
a slower reading or an open answer, but it is on the record.

- `crates/topo/src/boolean/face_reading.rs:1022` (`RunBoxApart`): anything
  but positive is "not shown apart".
- `crates/topo/src/boolean/edge_join.rs:1810` (`FarShortOfATurn`): anything
  but positive asks for the gap a turn on.
- `crates/topo/src/props/settle.rs:532`, `:614`, `:617`: off the log, and
  they steer the walk.

**A definite sign is taken from the side that the bound does not show.**

- `crates/topo/src/replace_face.rs:4907` (`bound_within_eps`): `ε − gap`
  with `gap` an upper bound, and a negative margin read as "past ε".
- `crates/topo/src/one_record.rs:726` (`CellOnRecord`): the residual plus
  a certificate's sup bound; a sum past the band is reported as a cell off
  its record.
- `crates/geom-core/src/solved.rs:201` (`decide_lengthened`): the length
  plus a reach. `Zero` holds for every candidate; `Positive` holds for the
  farthest only.

- `crates/geom-brep/src/contact.rs:1410` (`bound_or_identity`), with no
  subtraction: a contact form's bound from above, held in `T` and decided
  through `Margin::of`.

**The subtracted number is a position or a chosen width**, and both sides
are answers.

- `crates/topo/src/boolean/ops/interior_cuts.rs` (`height_against_tube`):
  a height against each end of an extent, both ends asked.
- `crates/geom-brep/src/pair_section.rs:5000` (`SiteFootWindow`) and
  `crates/geom/src/curves/on_carrier.rs:1842` (`farther`): a heuristic's
  choice between sound candidates.

**The scaled doors** (`levered_at`, `bound_levered`, `metered_bound`), by
reading: each caller claims the side that its arm or gap shows. An arm over
a box that decides both ways takes its two ends (`Margin::levered_between`).

## A margin made from `Held` numbers

`Margin::held` and `Margin::held_levered` take one bound of each quantity
too, and answer a definite sign on both sides. The sites, by reading. Each
takes the side that its bound does not show for an answer:

| Function | Shown | Not shown, and taken as |
|---|---|---|
| `dihedral::classify_seam`, arm gate | past the band | a definite rejection at the arm |
| `edge_wedge::WedgeWalk::carry` | past the band | a cut finer (open) until the cap; then `spent`, or a refusal at the span |
| `contact::factor_crosses`, `end_read_factor` | either sign past the band | Zero, as "does not cross" |
| `contact::crossing_sign` | as above | both signs decided against, quoted as a rejection |
| `bound_side::read` | clear of the charge | Zero, as a tie, which refuses as uncertified on a spline face; Negative, as a definite charge refusal |
| `vtxfac::faces_holding_pierce` | clear of the charge | `CurvedSectorSideUnsupported` |
| `sectors::cut_ray` | off the line | Zero or past it, as "along the line": **this one goes on**, and names the ray |

## Done when

No caller takes a definite answer from the side that its bound does not
show, and a caller that has both ends decides once over them.
