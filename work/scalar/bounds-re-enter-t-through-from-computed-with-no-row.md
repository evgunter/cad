---
id: bounds-re-enter-t-through-from-computed-with-no-row
kind: issue
title: Bounds re-entered as T that no bound row names: a cell's half width, a span's half width, a sum's rounding factor, a window's ends
status: closed
opened: 2026-11-23
priority: P2
cost: E
parent: from-computed-claims-a-zero-tangent-at-a-dual
closed: 2026-12-24
pr: 10797
---


Found by `a-solved-value-the-body-stores-is-admitted-by-its-check` (PR 7651), whose gate `scripts/gates/from-computed-sites.sh` lists every `from_computed` caller; each site below is listed `owed` to this row in `scripts/gates/from-computed-sites.tsv` with its function, and its entry goes when the site does. The rule is `crates/geom-core/README.md` DL5.2.

A bound (DL5.2's first row) decides at `f64` or is an `f64` allowance of the margin; it never becomes a `T`. These do, and no open bound row names them (the others are on `projected-hull-bounds-are-operands-of-t-arithmetic`, `lever-arms-read-as-f64-bounds-still-enter-lever-t`, `volume-bracket-ends-are-t-fields-built-from-f64-bounds` and `a-bound-a-sym-identity-is-proved-over-has-no-allowance-spelling`).

- `geom_core::predicate` `Allowance::apply`: the allowance's `f64` bound formed in `T` (`let lift = T::from_computed`) for the reading at `Sym` and the `MarginTerms` decision. It is the allowance mechanism `a-bound-to-decide-against-never-becomes-a-t` built; whether the allowance is decided without forming the bound in `T`, or this is a permanent caller with a class of its own, is the question.
- `geom_brep::pair_section::ruling` `form_ceiling`: a cell's half width as a `T` lever of the ceiling.
- `topo::link` `crossing`: the band's zero as a `T` operand (`rd.band.zero()`).

Cost: E for the last two; `Allowance::apply` is a design question first.

## Two that enter through `from_f64`, 2026-11-24

Found by `from-f64-is-split-by-where-the-number-comes-from`; each is listed `owed` to this row in `scripts/gates/from-f64-sites.tsv`.

- `geom_brep::pcurve_cache::closed_bound::centre` (`h`): a span's half-width, rounded outward at `f64` and entered as a `T`.
- `geom_brep::chart_singularity::sum_walk`: `2·(m + 8)·u`, a sum's rounding factor, entered as a `T` and multiplied by the magnitude to pad the winding's margin.

## `topo::link` `crossing` is done, 2026-12-04

The band's zero enters `crossing` as `rd.band.zero_width().at::<T>()`, the door a band enters a scalar by (`geom_core::BandWidth`), and its entry is off `scripts/gates/from-computed-sites.tsv`. The value is the same at `f64`, at an enclosure and at a dual; at `Sym` it is a literal where `from_computed` made an unknown. Still owed here: `Allowance::apply`, `form_ceiling`, and the two `from_f64` sites above.

## A site added by `embedchart/grid-on-line` (2026-12-05)

`crates/topo/src/cover.rs` `PeriodicChartWindow::finish` (`lo`, `hi`):
a whole-turn channel's window ends, entered through `T::from_f64`.
They are the turn from the middle of the widest gap between the face's
stored lines, an `f64` chosen so no line sits at the window's end. A
window a turn wide holds every angle whatever its start, so it bounds
the face at every valuation; listed `owed` here, since the gate has no
class for such a bound.

## Sites of a screw's wall (2026-12-24)

A screw's wall is read off one span of its fit, in enclosures, and what
that proves over the whole wall is an `f64` bound:

- `geom_brep::pcurve_cache` `approx_stretch_bounds` and
  `chart_stretch_inf`: the most and the least that the wall's partials
  and its area element are (`WallStretch`), as the chart's stretch.
- `geom_brep::screw_contact` `proved`: the most that the sine between two
  walls is along a strut (`StrutCrossing::sine_sup`), as a touch's sine.

## `Allowance::apply` is answered, 2026-12-23

It keeps forming the bound in `T`, inside the decision and dropped there,
so no caller holds one and DL5.2's bound row holds as written. It enters
through `Real::from_bound` and no longer `from_computed`: a node of its own
(`SymOp::Bound`), which the identity test takes as an unknown and a read
over the box takes at its number (`a-closed-foots-zero-reach-enters-its-gap-as-an-unknown`). Deciding
without the `T` would need every scalar's decision to take the bound
beside the reading, and the read door to enclose a reading apart from its
bound; nothing gained by that was found. `from_bound` takes a `HeldBound`,
which only `Allowance::apply` mints, so its type confines it and it needs
no entry in the gate.

Still owed here: `form_ceiling`, the two `from_f64` sites, and
`PeriodicChartWindow::finish`.

## The last four are done (2026-12-24, `scalar/the-easy-owed-re-entries`)

- `closed_bound::centre`'s half-width is the wider half of the span's own
  `T` ends about the middle, so it is a length of the span and no bound: at
  `f64` it moves by an ulp (it was rounded outward), and an enclosure holds
  it.
- `chart_singularity::sum_walk`'s factor is `Real::integer(2·(m + 8))` times
  the literal unit roundoff. Same value.
- `cover.rs` `TurnWindow::whole`'s ends (listed above as
  `PeriodicChartWindow::finish`) are places by its own argument, a start
  chosen freely: they enter by `Real::from_place`, and `whole` is on the
  gate's list of place steps. Same value.
- `form_ceiling`'s half-width is half the distance between the cell's two
  ends, which are places (`Cell::half_width`, on the same list). Same value
  at `f64`; an enclosure rounds the subtraction outward, where the `f64`
  width was rounded to nearest.

Nothing is left here.

## Closed by PR 10797 (2026-12-24)

Nothing is left here. (SCALAR orchestrator)
