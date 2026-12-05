---
id: a-sector-bound-is-a-departure-record-not-a-scaled-vector
kind: unit
title: A sector bound is a departure record (a unit direction, a reach at both bounds, what stands behind it), a corner's arm a named type, and every sector predicate decides through one both-bounds door
status: closed
opened: 2026-11-30
priority: P1
cost: H
branch: oneround/sector-departure
parent: unsourced-levers-await-a-source
refs: [the-sector-machinerys-defects-found-while-weighing-what-a-bound-holds]
closed: 2026-12-05
pr: 7942
---


The first unit built on PR 7634 (three sentences in `crates/geom-core/README.md`, "Float rounding"; Ev, 2026-11-24: "this state seems like an improvement, though i'm still not sure if it is fully sound. it can go ahead and we'll see if the reviewers find any issues"). It builds on that PR's branch, so the text merges with code that makes it true. Letter H; a dual review, a concurrent pair.

**The design** (two designers, eleven rounds; `work/oneround/log.md`, 2026-11-23 from 20:54Z and 2026-11-24 from 00:27Z; the PR's body):

- **One departure record, in `topo`, built by one door from the body.** A unit direction; a reach from the vertex as `LeverBounds`, read once off the edge's cover (a line's chord and a circular arc's exact; an ellipse, spiric or spline from below and from above); what stands behind it (a line's far vertex; a curved edge's bend and, for a circle or an ellipse, its arc; a divider's face section and its corner's arm). It replaces the four forms of "how an edge leaves a vertex" (`star::walk::Bound` with `BoundSupport`, `fate::Leaving`, `validate::Departure`, the link's scaled vectors are a later unit's).
- **A corner's arm is a named type, built only from the corner's two bounds:** the lesser of their reaches at each bound (`LeverBounds::min`). A Zero decided at it is a neighbourhood Zero and nothing more. `SectorShape.arm`, `FullTurn.arm`, `ApexShape.arm`, the stored `star::Sector.arm` and `metering_arm` go.
- **Predicates take unit directions and an arm** (`geom_brep::sector_shape`, `chart_normal_beside`) **and decide through one both-bounds door, with no single-bound opt-outs:** read once where the lever is exact, at both bounds otherwise, deciding only where they agree. At a slit's tip an agreed Zero is kept apart from a straddle. The door lives beside `LeverBounds`.
- **Points.** Every point placed is a vertex, a point of an edge, or a named construction sized by a length of geometry. The conic-against-plane witness sits at an arc length the bend record bounds off the curve, and `conic_bend_side` loses `extent`; a tie's witness is a point of the edge; the split's `p + along` becomes a point of the shared edge.

**Not this unit:** the link's gathered cone and fan; the other records (`PlannedRun.order`, editor-core's carrier reach, `Leg::arm`, `SectionOval::extent`, `Margin::over_lever`'s calls); the removal of `Lever::length` for named reads; the whole-face verdict types (`a-whole-face-verdict-is-minted-only-from-the-face`, built beside this one).

**Acceptance.** The four forms the unit covers are one record with one door; no sector predicate takes a scaled vector or a bare `LeverBounds`; no site reads one bound. Measured against the base per decision, on the f64 and `Interval` lanes at ε 1e-9 and 1e-12: the old lever beside the new bounds per carrier kind at `star::departure`, `fate::leaving` and `validate::side`, with both signs at every sector decision; straddles by predicate and carrier kind. Every verdict that moves is reported with its direction; **a class of valid bodies that newly refuses goes to Ev on the PR before it lands** (PR 7140). The defects row's items the design removes are closed with a row each that is red on the old code.

**Closes with it:** `sector-bounds-pack-a-direction-and-its-lever-into-one-vector` (filed on PR 7628's branch) for the sites this unit covers.

## Closed

Landed in `oneround/ev-sector-bound` (PR 7634's branch) with PR 7942, 2026-12-05 (H; a concurrent pair, both NOT-MERGEABLE-AS-IS on the first head; two fix passes, the pair's delta read, a confirming read, and one look at the head merged with main and the turn lever: APPROVE). The record is `topo::star::Departure`, the corner's arm a named type, and the sector predicates decide through one both-bounds door with no opt-outs. Dispatched before 2026-12-04, so no second-reviewer row is owed. What it leaves is part B, `the-bound-side-reading-takes-the-departure-record`, and the pairs of doors on `two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`. Reports: `analysis/oneround/sector-departure/` on `oneround/sector-departure-review-r1` and `-r2` (the last at `c25eecd299`).
