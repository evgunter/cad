---
id: a-margin-less-a-bound-answers-the-side-the-bound-does-not-show
kind: issue
title: A reading less an upper bound is decided on both sides, though a bound shows only one
status: open
opened: 2026-12-24
priority: P1
cost: M
---

`Margin::less` (`crates/geom-core/src/predicate.rs`) subtracts one `f64`
bound from a reading. Where that bound is an upper one, a positive margin
is an answer and a negative one is not: the true quantity may be smaller
than its bound. The decision answers all three signs all the same.

Each caller outside tests that is left, by reading and not by running:

**The other side is asked too, so the pair is sound.**

- `replace_face::within_eps_along` and `props::settle::relation_step`: a
  gap is within ε where its farther end reads `Zero` or `Positive`, and past
  it where its nearer end reads `Negative`. That is no one sign over two
  ends: `Margin::less_between` would leave undecided a gap whose ends read
  `Zero` and `Positive`, which is within ε at both.
- `pair_section`'s `within_span`: less `along`, then plus it, but only to
  refuse. `clear_of`: less `along`, then plus it and twice the zero, at two
  meters, so it is no one quantity's two ends.

**Only the side that the bound shows is acted on.** The other sign falls to
a slower reading or an open answer, but it is on the record.

- `boolean::face_reading` (`RunBoxApart`): anything but positive is "not
  shown apart".
- `boolean::edge_join::short_of_a_turn` (`FarShortOfATurn`): anything but
  positive asks for the gap a turn on.
- `props::settle`: the probes that steer the walk, off the log.

**A definite sign is taken from a bound held in `T`**:

- `geom_brep::contact::bound_or_identity`: a contact form's bound from
  above.
- `topo::one_record`, `CellOnRecord` of two splines: how far a cell can be
  from the kept record by the triangle inequality, a sum in `T` in one
  reading and with a certificate's `limb_sup` added by `Margin::less` in the
  other. Past the band either is `ClassReading::Definite`.
- `topo::one_record`, `OverRegion`: how far two descriptions part at most
  over a face (`region_bound`, `geom_brep::one_net::surfaces_part`). Past
  the band it is `ClassReading::Definite`, "stands definitely off".

**The subtracted number is a position or a chosen width**, and both sides
are answers.

- `boolean/ops/interior_cuts.rs` (`height_against_tube`): a height against
  each end of an extent, both ends asked.
- `pair_section` (`SiteFootWindow`) and `geom::curves::on_carrier`
  (`farther`): a heuristic's choice between sound candidates.

**No bound, though this row once said so**: `replace_face`'s gap at a spline
carrier's near end is the plane's offset measured at that end, on a lane that
runs at `f64` alone. Past ε it is an answer, and a marched section relies on
it: its end contributes no root there. Made undecided it would refuse bodies
that pass.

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
