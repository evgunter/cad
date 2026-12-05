---
id: a-shared-rows-held-channel-is-decided-at-the-band-where-the-lifts-held-line-is-structure
kind: issue
title: description::harmonic_row reads a held channel by deciding a, b and l against the band, a third reading of a coordinate line beside Pcurve::held_line's structural one
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Found by EMBED's unit
`the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole`
(branch `embed/joint-lift`), whose sweep for readings of a coordinate
line found this one outside the lift. Read, not measured.

## Finding

Since that unit there is one structural reading of a coordinate line:
`geom_brep::Pcurve::held_line` (`crates/geom-brep/src/pcurve_cache.rs`)
holds a harmonic image's channel where it is an angle of no windings
or a free channel whose `a`, `b` and `l` are each a certified exact
zero (`geom_core::is_certified_exact_zero`). The lift's corners and runs
(`topo::pcurves::Lift`) and the embedding certificate's lines
(`topo::clearance::iso_of`) read it.

`geom_brep::description::harmonic_row` (`crates/geom-brep/src/description.rs`)
reads the same question a third way: it decides each free coefficient
against the caller's band (`row_channel_harmonic` for `a` and `b`,
`row_channel_slope` for `l` over the edge's span), deliberately, since
PR 6514 (`work/select/an-analytic-line-row-reads-no-row-at-interval-where-its-slope-straddles-zero.md`):
a plane's image of a line it holds is computed, and its slope is a
rounding off zero at `f64` in a generic pose and an enclosure of zero
at `Interval`. It is the contact reading's premise (`row_contact`).

## Can the two disagree on a stored row?

- **On a curved chart, no, as far as read.** Every door that mints a
  constant channel there writes it as structure (`Channel::fixed_angle`,
  `Channel::constant`, the cone ruling's literal zeros, and
  `cylinder_rim_axial`, which zeroes a rim's axial terms once decided
  zero at the band), so the coefficients are exact zeros and the band
  reading decides them zero too.
- **On a plane chart, yes.** `Pcurve::free_harmonic` keeps computed
  coefficients, so a line along a frame axis in a generic pose is
  `Held` to `harmonic_row` and no line to `held_line`. Plane faces store
  no pcurve rows (`topo::pcurves` module docs, "Planar faces store
  nothing"), so no lift reads one today; a shared row's description on a
  plane is where the two meet.

## What a fix needs

Say which reading a description's row is, and whether the band
reading is a second definition of the same fact or a different fact
(a row held to within the band, which a certificate then verifies).
If the latter, name it so (it is not `held_line`'s question); if the
former, read it through `held_line` with the plane's images minted
with structural zeros.
