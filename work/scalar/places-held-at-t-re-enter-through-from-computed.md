---
id: places-held-at-t-re-enter-through-from-computed
kind: issue
title: Places a search or a walk evaluates at are held as T and re-entered through from_computed
status: closed
opened: 2026-11-23
closed: 2026-12-25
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

**2026-12-24 (`scalar/a-place-enters-as-a-place`).** Gone:

- **Found, handed to the evaluator as an `f64`**: Newton's iterates on a
  curve and a surface (`project_from_seed`, `iterate_at`, through the span
  windows' steps in `geom/src/places.rs`); `Wall::point`; the point an
  image is cut at in `certify_branch`; `edge_nurbs`' chart feet
  (`NurbsSurface::ders_at`; `measured_foot` is gone).
- **Moved to the value channel**: `dihedral_side`, whose normals, arm and
  sine are read at `T::Value`; a `FaceSide` and a margin leave it.
- **Chosen, entered as places**: a row piece's ends (`certify.rs`
  `row_cut`) and an undefined angle's parameter (`at_a_point`).
- **`Round::lowest_on`** is no re-entry: the least's parameter is a
  closed form and stays in `T` with its tangent.

What is left is no place, because its reader takes the tangent of what
was evaluated there:

- `link.rs` `Link::lowest_on`: a candidate is held still so that each
  piece's offset there carries the piece's own derivative, which
  `grafted` puts on the least. `editor_core`'s gap measure reads that
  tangent. It wants the least's tangent formed without a stilled number.

**2026-12-25 (`scalar/a-search-hands-out-what-it-found`).** Two more are
gone, and `Link::lowest_on` is the one left:

- **`pair_held`** runs on the value channel, and hands its pair out there
  too (`curve_pair/tangent.rs` `closest_pair`). `tangent::meeting` and
  `curve_face::stored_beside` give what is kept the tangent of the equation
  it solves, through `StoresFoot::found`. The sentence above that a body
  stores its tangentless iterate has not been so since PR 10129.
- **`witness`**: a run's ends are the window a foot is searched in, and
  enter as places (`run_window`). The foot found there leaves as a value,
  and `CarriedComponent::polished` makes the parameter, with the tangent of
  the foot's equation. No dual marches a component, so the row for it
  builds one by hand.

**2026-12-25 (`scalar/the-lowest-point-on-a-link-holds-its-root-still`).**
The last is gone, and the row closes. `Link::lowest_on` reads each
candidate where its root stands, and hands each out through
`StoresFoot::found` with its envelope tangent, formed inside the door's
step, where the root and a tie's `λ` are held fixed; the least is their
`T::min`, which hulls a tie at an enclosure.

- **At `f64`, `Interval` and `Sym` no tangent is read for**, so the
  decisions that picked one are not asked: up to 47 fewer a call and 11 in
  the mean, over 2,240 segments beside 112 cones at `f64`. No value and no
  refusal moved there.
- **At `Sym` the least is an expression of its root** and holds no unknown.
  Over a box, readings moved for the better (the review of PR 10940, 100
  segments): two that refused `Undecided` read, one enclosure is tighter,
  and a drive over the gap of two crossing ridges certifies a leaf that it
  did not.
- **What the door's rows do not reach** went elsewhere: a sensitivity at
  contact with the wrong sign, on main before this too, is a dated note on
  `an-f64-dual-tangent-carries-left-and-right-slopes`.
