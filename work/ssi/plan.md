# SSI — the plan

The board lists every row. This page says which go together, and in what
order.

## The P1 slate

| unit | rows | what it does |
|---|---|---|
| **The walk's cost** | `the-one-arc-walk-costs-a-cone-bites-section-twice-what-it-did`, `a-carried-ball-sections-narrow-rung-is-walked-as-one-arc-after-its-tube`, `a-limb-3-covers-halving-rows-are-built-for-every-span-before-any-is-halved` | Measured again on SECT's `sect/fitted-spans` (PR 11224), which cuts the spans that every walk pays for by about fifteen. What is still worth curing is built on top of it. |
| **The edge reads its row** | `plane-nurbs-certificate-bound-does-not-refine-with-eps`, then `a-certified-tube-and-the-idealized-step-are-sized-by-a-levers-length` | On a spline chart limbs 1 and 2 are read off the pcurve row's certificate, and proved once (Ev, PR 8918). Then the tube and the step are sized by the geometry and not by a lever, at the same calls. |
| **The region bounds the search** | `ssi-r3-slab-is-not-geometry`, `ssi-r3-a-state-landing-in-band-outside-the-slab-escalates-the-open-end`, `chart-lane-domains-carry-a-half-extent-only-checked-and-keyed`, `cylinder-sphere-ssi-is-a-test-vehicle-beside-the-ruling-sweep` | No door takes a box from its caller. A pair is searched in its pose's own ball cut by the operation's region (C3), and an end is decided at the boundary crossing and not where a step landed. |

The first two units both edit `ssi/certify.rs`, in functions of their own.

## The easy rows

One lane takes them, in two PRs: those about what is **read**, then those
about what a refusal **says**.

## The tail, by question

- **What a chart length is in metres**:
  `ssi-a-chart-rung-can-be-narrower-than-eps-in-metres`,
  `the-march-domain-diagonal-mixes-state-units-on-the-chart-lane`,
  `ssi-limb-three-chart-sine-reads-the-chart-perpendicular`,
  `ssi-boundary-strip-sine-divides-by-the-whole-walls-speed`.
- **What density the certificate asks for**: the ladder
  (`limb3-ladder-stops-on-a-certified-second-arc`), the refinement
  rounds, the residual test, the ellipse pcurve's schedule.
- **Poses near a tangency**:
  `ssi-the-chart-lane-has-no-near-tangent-pose-decision` is a design row
  and comes first, since the graze rows read differently once it is
  decided.
- **Where the carrier is**: `d4-placement-carrier-to-locus-within-eps`
  is hard and stands alone.
- **The rounding floor of limb 2**
  (`limb-2-frame-drift-is-a-third-of-its-floor-and-hides-sub-floor-frame-reading-at-eps-1e-12`)
  holds all three floor measurements.

## Review

The repo-wide tiers (`memories/orchestration-model.md`). The log names
each unit's tier and its reason at dispatch.
