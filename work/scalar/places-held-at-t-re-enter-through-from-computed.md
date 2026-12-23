---
id: places-held-at-t-re-enter-through-from-computed
kind: issue
title: Places a search or a walk evaluates at are held as T and re-entered through from_computed
status: open
opened: 2026-11-23
priority: P2
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
---


Found by `a-solved-value-the-body-stores-is-admitted-by-its-check` (PR 7651), whose gate `scripts/gates/from-computed-sites.sh` lists every `from_computed` caller; each site below is listed `owed` to this row in `scripts/gates/from-computed-sites.tsv` with its function, and its entry goes when the site does. The rule is `crates/geom-core/README.md` DL5.2.

A place (DL5.2's second row) is handed to the evaluator as an `f64` and never held as a `T`. These hold it as a `T` to read at, and decide on what they read. None stores it but `pair_held`, whose iterate the curve-pair walk hands on as a meeting's parameter and a body stores as a split parameter: a crossing of a face's trim and an edge against a spline face take the tangent back from the equation it solves (`curve_face::stored_beside`), and the readers on `other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval` do not.

- `geom` `surfaces/projection.rs` and `curves/projection.rs` `project_from_seed`: Newton's iterate and the stagnation foot, the foot `project` returns (6).
- `topo::face_normal::spline_outward_normal_at` and `geom_brep::dihedral_side::foot_normal`: a foot `chart_point_normal` reads a normal at (4).
- `geom_brep::certify` `run_checks`: a row piece's ends, where its image is bracketed (2).
- `geom_brep::pair_section` `witness`: a tube run's window a foot is searched in (2); `polished`'s Newton iterates (2 of its 3 calls; the third, the kept value, is on `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`).
- `geom_brep::curve_pair::polish::pair_held`: a Gauss–Newton iterate re-centred at an enclosure scalar (2). Bounded `Decide`, so a `Dual<Interval>` takes a zero tangent there.
- `topo::link` `Link::lowest_on` and `Round::lowest_on`: a closed-form root at `T` read down to its point and re-entered (2). Reached by a dual; the comment's envelope argument is what makes a zero tangent right for the least, and the place belongs on the value channel.
- `geom_brep::edge_nurbs::measured_foot`: a chart foot the plane x NURBS image's normal sine is read at, and its nodes; it stores nothing (2). Moved here from `stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door`, whose design fork sorted it a place. Bounded `Real`.

Cost: M. Each moves to a place-taking evaluator (`geom/src/places.rs`) or reads on the value channel, as `a-place-is-an-f64-argument-answered-on-the-value-channel` did for its sites.

**2026-12-20 (`boxfinish/place-node`, PR 9653).** A place the code
chose now has a method of its own, `Real::from_place`: at `Sym` a node
that the read door takes at its number. A value found by iteration
stays `from_computed`, an unknown to every read (DL5.2's re-worded
row, E12). Each site's destination by that rule, from its marker:

- **found, stays opaque:** `curve_pair/polish.rs` `pair_held` (a
  Gauss-Newton iterate); `dihedral_side.rs` `foot_normal` (a foot);
  `edge_nurbs.rs` `measured_foot` (a chart foot);
  `geom/src/curves/projection.rs` and `surfaces/projection.rs`
  `project_from_seed` and `iterate_at` (Newton iterates); `link.rs`
  `Link::lowest_on` / `Round::lowest_on` (a closed-form root read down
  to its point: the model's quantity, so no place).
- **chosen, `from_place` once held off `T`:** `certify.rs` `run_checks`
  (a row piece's ends, a bracketing place); `pair_section.rs`
  `witness` (a tube run's window ends); `on_carrier.rs` `at_a_point`
  (an undefined angle's chosen parameter, the bracket's middle).
  Each still needs its reader checked against the condition a place's
  reader answers for: the decision's sign must not depend on which
  place was chosen.
