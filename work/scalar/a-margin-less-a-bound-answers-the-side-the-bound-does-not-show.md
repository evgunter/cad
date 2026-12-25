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

## A computed floor answers one side, 2026-12-25

The same fault stood in check 4's floors and levers, which are readings
less a bound held in `Held<T>`: `Positivity::positive_held` refused one
below zero as a definite miss. `Margin::lower_bound` decides them now
(`crates/geom-core/src/predicate/held.rs`): positive, or undecided. The
Lipschitz floors (`Reach`) are so for a net, a circle and a line, whose
bounds are formed at `T` (`Held::bound_read`), and the apex parts' floor
(`ApexFloor`) and a net's levers are.

**Left in `projected.rs`:** the sectors and levers of a closed form
(`piece_sector`, `closed_form_meters`),
floors over a piece's box at `T` that are entered as readings. One not
positive is `SectorRefused`, told at rest as an image that "runs into its
chart's singular set", which is more than such a floor shows, and at a mint
as `LaneGap::Pose`. Leaving it undecided moves what a mint answers, so it
needs its own look and is not taken here.

The lists above are left too, on plain margins. None of the three sites
that take a definite sign from the wrong side is a one-line move:

- `CellOnRecord`: the gap it adds the bound to is itself "at most"
  (`spline_gap`), so two ends of the limb alone would still show a miss
  that is not there. The whole sum is an upper bound, and its refusal names
  a cell and a reading (`ClassReading::Definite`) that has to become an
  open one.
- `bound_within_eps`: its negative sign picks
  `ReplaceFaceError::ReanchorPastCarrierEnd` over an escalation.
- `decide_lengthened`: its `Positive` is `CarrierRead::Gap`'s "off the
  carrier", and one door for the exact candidate and the reached one.

## Done when

No caller takes a definite answer from the side that its bound does not
show, and a caller that has both ends decides once over them.
