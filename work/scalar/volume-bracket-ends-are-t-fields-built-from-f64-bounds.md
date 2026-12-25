---
id: volume-bracket-ends-are-t-fields-built-from-f64-bounds
kind: issue
title: MassProperties' volume bracket ends and quadrature midpoints are T fields built from f64 bounds
status: closed
opened: 2026-11-20
priority: P2
cost: M
closed: 2026-12-25
pr: 10920
---

Found building `a-bound-to-decide-against-never-becomes-a-t`, whose scope names these fields as `f64` fields (DL5.2, `crates/geom-core/README.md`).

## What

- `topo::props::MassProperties::enclosure` (`crates/topo/src/props.rs`) builds `VolumeEnclosure { volume_lo: volume - pad, volume_hi: volume + pad, .. }` with `pad = T::from_computed(self.volume_pad)`.
- `deciding_walk` (same file) builds a `VolumeEnclosure` from the interval re-derivation's ends, `T::from_computed(volume.lo())`, `volume.hi()`, `area.hi()`.
- The quadrature sum's midpoints enter `T` at the face flux accumulation (`c.flux + T::from_computed(mid)`, and `flux`/`area` from `fc`/`ac`).

## Why it was not moved in that unit

The unit says the fields become `f64`. Two things stand in the way, read in the code:

- `volume` is a measured `T` (a stackup's dual measures it, and its tangent is real), so `volume ± pad` as an `f64` needs a bracket read of `MassProperties::volume`, which `MassProperties<T: Real>` does not have (`Bounds` is the gated right).
- The ends are operands, not only decided: `SignReading::ends`, the `+V` check's lever (`volume_lo` and `surface_area` meet in an `over_lever` quotient), and the width reads (`volume_hi - volume_lo`). An allowance on a margin (`Margin::less`) cannot be divided by a surface area.

## The question it needs

Either the enclosure keeps `volume: T` and its pad as `f64` and every reader decides through `Margin::of(volume).less(±pad)` (the quotient read then needs its own door), or the bracket read on the volume is granted where the enclosure is built. The second is a `Bounds` scope question, so it is the scope rule's (`certification-interiors-are-closed-to-a-dual-by-a-marker-bound`).

## Weighed, 2026-12-24

A volume is the closed-form faces' sum at `T` beside the quadrature faces'
enclosure, an `Interval` or none. No midpoint enters `T`. The sign is one
decision, the sum against both ends of the enclosure, and a report's ends are
`Option<Ends>`: none where the enclosure is refused. PRs 10110 and 10159 removed
what stood in the way above: no reader needs the ends at `T`.

## Built, 2026-12-25

PR 10920 builds it as weighed. `MassProperties` holds `closed`, the closed-form
faces' sum at `T`, beside `quadrature`, the other faces' enclosure or none, and
four `f64` numbers to report. No bound or midpoint enters `T`. The sign is one
decision over both ends (`Margin::less_between`), a claim charges the
enclosure's end to its margin's allowance, and a report's ends are
`Option<Ends>`. A reader wanting two ends asks `volume_bracket`.

The two kinds of face are summed apart, each outward, where main added
midpoints and half-widths apart. So the enclosure is a few ulps of the faces'
flux terms wider or narrower than it was: of 169 folds measured at `Interval`,
131 were narrower, 21 equal and 17 wider, by at most `1.3e-15` m³. No body lost
a sign. One would only where its volume is about `1e-16` of its own flux terms.

## Closed by PR 10920 (2026-12-25)

As "Built" above says. The sign's decision is PR 10933's
`Margin::less_between`: where the ends of an `f64` volume straddle zero, the
escalation says that there is no box to split.
