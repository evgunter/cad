---
id: one-conic-and-one-curve-overlap-read-one-curve-in-two-tolerances
kind: issue
title: Two edges read as one curve are decided twice: exact one_conic on lifted Rims in the embedding question, band-decided Interior.overlap over a body in the census
status: open
opened: 2026-12-06
priority: P3
cost: M
---


## Finding

Two predicates decide whether two edges run on one curve, and they decide it in different tolerance vocabularies. Making them one spelling is a semantic choice to weigh, not plumbing. It was found by PR 8191's review (both reviewers), which kept `one_conic` for its curve tied side.

- **`one_conic`** (`crates/topo/src/injective.rs:9535`, three-valued as `one_conic_read`, `:9547`) works on two lifted `Rim`s. It is true only where their stored conics are one, or their lifts are one plane, one centre, one radius and, for an ellipse, the same semi-axes. Each comparison goes through `one_value`, so a component held wider than a point is never one conic. It is exact: it can only refuse more. Its callers:
  - `on_its_tie` (`injective.rs:1679`), the curve tied side's edge on its tie's conic;
  - `continues` (`injective.rs:9653`), a past curve's run past its vertex;
  - `lies_back` (`injective.rs:9736`), through `one_conic_read`.
- **`one_curve_overlap`** (`crates/topo/src/census/curved.rs:588`) works on a meeting of two placed curves over a body. It is true where `interiors_meeting`, through `geom_brep::curve_pair::meet`, placed an `Interior` with `overlap: true`. That is a band-decided pose. Its callers:
  - `curved_overlap` (`crates/topo/src/census.rs:5660`), used by `curved_overlaps` (`census.rs:5681`) and so by the boolean's `no_unjoined_coincidence` (`crates/topo/src/boolean/ops.rs:1044`);
  - the row at `census/curved.rs:1512`.

## The fork

- **Exact on lifts** (keep `one_conic` as the one spelling): sound and decidable without a body. It refuses an interval body whose conic data is wider than a point, which costs the census completeness wherever a carrier is held as a bracket.
- **Band-decided pose** (`one_curve_overlap`'s): reads interval bodies, but decides "one curve" at the band. A same-conic guard read at the band admits a lookalike within the band (a tangent conic one band off). The embedding question's soundness would then rest on the band, where today it rests on equality.
- A third option is to keep both and name which question each answers. Today nothing states which is right for which use.

## What a fix needs

A ruling on which tolerance "one curve" is read in, for the embedding question and for the census. Then one spelling, or two with the reason each is distinct written at both sites.
