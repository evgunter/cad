# Selecting faces, edges and vertices

A later step, as a fillet, needs to say which edges it means. It says so
with **names**. This page is about finding the names you want, and about
getting from a name back to geometry. The vocabulary is `pncad::select`,
and every example here runs as a doctest.

## A selection is a list, not a query

`select` answers for one evaluation, with a list of names
(`Vec<StableName>`), as `all_edges` does. You store the list. A stored
"all edges" would silently grow when an edit upstream added one.

## Two stages: structure, then geometry

**`select` matches the name.** A `Selector` says which operation made
the entity, what part it plays there, and on which side. It reads the
name alone, so it can be used wherever there is a name.

**`select_where` then reads the geometry** of what that found, with a
list of `GeomPred`s that must all hold:

- `CurveKind`, `SurfaceKind` and `AdjacentKinds` read what kind of curve
  or surface it is. They always have an answer.
- `Offset` asks how far the entity's points are from a plane. It
  compares a length, so it can be too close to call, and then it refuses.
- `FaceLean` asks which way a face leans against a pull direction: with
  it, against it (an undercut wall, and the cap at the far end), parallel
  to it (a wall with no draft), or both ways in different parts. It takes
  a set of these. It too can be too close to call.
- `EdgeTurn` asks how the two faces meet at an edge: convex, as at the
  outside of a box, concave, as at the foot of a boss, or smooth, as at a
  fillet's rim or a cylinder's seam. It takes a set of these, so the sharp
  edges are convex or concave. It reads what the kernel decided when it
  accepted the body, so it is never too close to call. It refuses where
  the body has no answer for an edge, naming the first and counting the
  others. That is ordinary beside a spline face: a loft that wraps one
  outline onto another has such seams. A predicate earlier in the list
  that tells those edges from the rest leaves them out unread, where there
  is one. The other seams of that loft have the same role and the same
  kinds of face, so there it takes leaving all of its seams out.

The offset is measured from the plane of a planar face *of the body
itself*, given by name, and a pull is the way such a face faces. So the
rule still holds after the body moves. It is positive on the side the face
faces, so the material behind the face is at negative offsets.

**All of an entity's points count**, so an offset asks one of three things:

- `OffsetIs::At(v)`: every point is at `v`. This finds the face, edge or
  corner that *lies there*. A wall that only passes through is left out.
- `OffsetIs::Min(cmp, v)`: how the least offset compares with `v`. "All of
  it is past `v`" is `Min(Cmp::Greater, v)`.
- `OffsetIs::Max(cmp, v)`: how the greatest compares. "All of it is short
  of `v`" is `Max(Cmp::Less, v)`, and "it reaches past `v`" is
  `Max(Cmp::Greater, v)`.

"Offset above `v`" cannot be written, since it does not say which of the
last two is meant.

To say where a face is, use an offset, and not the origin that
`face_frame` and `edge_frame` answer: that is a point of the plane or the
line that the construction chose, and it need not be on the face.

```
use pncad::prelude::*;
use pncad::document::straight;

let tol = Tol::try_witness()?;
// v4: the profile payload is its PROGRAM.
let square = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
    .expect("finite corners");
let mut doc = Doc::<ProfileProgram>::empty_derived("select-example", tol);
let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    let id = applied.record.minted.expect("a minted id");
    (applied.doc, id)
};
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");

let (next, profile) = insert(
    &doc,
    Node::Profile(ProfileProgram { loops: vec![square.into()], ids: Vec::new(), on: None }),
);
doc = next;
let (next, cube) = insert(&doc, Node::Extrude { profile: profile.into(), distance: len(1.0), slide: straight() });
doc = next;

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
let params = doc.var_env::<f64>();
let edges = Selector::of(NamePat::of_kind(EntityKind::Edge));
let faces = Selector::of(NamePat::of_kind(EntityKind::Face));
let cap = |end| Selector::of(
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)),
);
// The face the position rule is written against: the cube's own
// bottom cap, the plane z = 0 with its outward normal along -z. It is
// a name like any other, so the rule moves WITH the part.
let [floor] = select(&ev, cube, &cap(CapEnd::Start)).expect("a pattern that can match here").try_into().expect("one bottom cap");

// EXACT: every edge of a box is a line. Exact atoms are TOTAL, so
// this can never refuse — and an empty conjunction is plain
// `select`, which is why the two agree name for name.
let straight = select_where(
    &ev, cube, &edges,
    &[GeomPred::CurveKind(CurveKindSet::just(CurveKind::Line))],
    &params,
    tol,
).expect("exact atoms cannot refuse");
assert_eq!(straight, select(&ev, cube, &edges).expect("a pattern that can match here"));
assert_eq!(straight.len(), 12);

// EXACT, and UNORDERED across the edge: no plane/sphere rim here.
assert!(select_where(
    &ev, cube, &edges,
    &[GeomPred::AdjacentKinds(
        SurfaceKindSet::just(SurfaceKind::Plane),
        SurfaceKindSet::just(SurfaceKind::Sphere),
    )],
    &params,
    tol,
).expect("total").is_empty());

// DECIDED: the one face that lies a metre inside the floor's plane,
// found by POSITION — and it is the same face the role path names. The
// walls reach that far too, and do not lie there.
let top = select_where(
    &ev, cube, &faces,
    // The comparand is a query's, not a slot's: a formula, evaluated
    // with no document in scope, so it reads no name.
    &[GeomPred::Offset { from: floor.clone(), is: OffsetIs::At(len(-1.0)) }],
    &params,
    tol,
).expect("no candidate is in-band here");
assert_eq!(
    top,
    select(&ev, cube, &cap(CapEnd::End)).expect("a pattern that can match here"),
);

// Which faces stand on the floor? The floor, and the four walls.
let standing = GeomPred::Offset {
    from: floor.clone(),
    is: OffsetIs::Max(Cmp::Approx, len(0.0)),
};
assert_eq!(select_where(&ev, cube, &faces, &[standing], &params, tol).expect("decided").len(), 5);

// DECIDED: a mould's three questions, of the box pulled out the way its
// top cap faces.
let leaning = |leans: &[Lean]| {
    let leans = LeanSet::of(leans.iter().copied());
    let rule = GeomPred::FaceLean { pull: top[0].clone(), leans };
    select_where(&ev, cube, &faces, &[rule], &params, tol).expect("nothing is in-band here")
};
// Which walls are still to draft?
assert_eq!(leaning(&[Lean::Parallel]).len(), 4);
// Which faces lean back anywhere? Every undercut would, and the cap at the
// far end does. This box has no undercut, so it is the only one.
assert_eq!(leaning(&[Lean::Against, Lean::Both]), vec![floor.clone()]);
// What does the pull release? The top and the four walls.
assert_eq!(leaning(&[Lean::With, Lean::Parallel]).len(), 5);

// KEPT: how the faces meet at an edge. Every edge of a box is convex, so
// nothing on it is smooth or concave.
let turning = |turns: &[EdgeTurn]| {
    let rule = GeomPred::EdgeTurn(EdgeTurnSet::of(turns.iter().copied()));
    select_where(&ev, cube, &edges, &[rule], &params, tol).expect("a box keeps every answer")
};
assert_eq!(turning(&[EdgeTurn::Convex]).len(), 12);
assert!(turning(&[EdgeTurn::Smooth, EdgeTurn::Concave]).is_empty());

// The comparand of an offset must BE a length.
assert!(matches!(
    select_where(
        &ev, cube, &faces,
        &[GeomPred::Offset {
            from: floor,
            is: OffsetIs::At(Formula::literal(1.0, Dimension::Angle).expect("an angle")),
        }],
        &params,
        tol,
    ),
    Err(SelectRefusal::NotALength { .. }),
));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## The whole of it: evaluate, select, store

The rim of an extruded square's top face, with no coordinate written:

```
use pncad::prelude::*;
use pncad::document::straight;

let tol = Tol::try_witness()?;
// A unit box, authored through the document layer (v4: the
// profile payload is its PROGRAM — a chain of Formula-bearing steps).
let square = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
    .expect("finite corners");
let mut doc = Doc::<ProfileProgram>::empty_derived("select-example", tol);
let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    let id = applied.record.minted.expect("a minted id");
    (applied.doc, id)
};
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
let (next, profile) = insert(
    &doc,
    Node::Profile(ProfileProgram { loops: vec![square.into()], ids: Vec::new(), on: None }),
);
doc = next;
let (next, cube) = insert(
    &doc,
    Node::Extrude {
        profile: profile.into(),
        distance: Formula::literal(1.0, Dimension::Length).expect("a length"),
        slide: straight(),
    },
);
doc = next;

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");

// The whole-body materializers: one door per entity kind.
assert_eq!(all_faces(&ev, cube).len(), 6);
assert_eq!(all_edges(&ev, cube).len(), 12);
assert_eq!(all_vertices(&ev, cube).len(), 8);
assert_eq!(all_bodies(&ev, cube).len(), 1);

// "The cap rim of the top face" — one segment pattern.
let top_rim = Selector::of(
    NamePat::of_kind(EntityKind::Edge).seg(SegPat::tag(SegTag::RimEdge).side(CapEnd::End)),
);
let names = select(&ev, cube, &top_rim).expect("a pattern that can match here");
assert_eq!(names.len(), 4);

// What comes back is a frozen, canonical set — ready to STORE.
assert!(names.windows(2).all(|w| w[0] < w[1]));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## The forms a pattern takes

A pattern can be tried on a name written by hand, with
`Selector::matches`:

```
use pncad::prelude::*;

let node = RecipeNodeId::new(0, 7);
let rim = |end| StableName {
    kind: EntityKind::Edge,
    node,
    path: vec![RoleSeg::RimEdge(end, ProfileEdgeRef::Piece { step: StepId::new(0, 3), role: PieceRole::Leg, member: Vec::new() }.into())],
};

// `SegPat::tag` — the variant, arguments free.
let any_rim = NamePat::of_kind(EntityKind::Edge).seg(SegPat::tag(SegTag::RimEdge));
assert!(Selector::of(any_rim.clone()).matches(&rim(CapEnd::End)));
assert!(Selector::of(any_rim).matches(&rim(CapEnd::Start)));

// `.side` — the end/side tag, taken by `From` so the role enum's
// own types spell it.
let top = NamePat::of_kind(EntityKind::Edge).seg(SegPat::tag(SegTag::RimEdge).side(CapEnd::End));
assert!(Selector::of(top.clone()).matches(&rim(CapEnd::End)));
assert!(!Selector::of(top).matches(&rim(CapEnd::Start)));

// `SegPat::group` — everything one op minted.
let swept = NamePat::any().seg(SegPat::group(OpGroup::Extrude));
assert!(Selector::of(swept).matches(&rim(CapEnd::End)));

// `NamePat::node` — restrict to one recipe node; `SegPat::any` and
// `NamePat::any` are the wildcards.
assert!(Selector::of(NamePat::any().node(node).seg(SegPat::any())).matches(&rim(CapEnd::End)));
assert!(!Selector::of(NamePat::any().node(RecipeNodeId::new(0, 8))).matches(&rim(CapEnd::End)));

// A constrained path matches segment for segment.
assert!(!Selector::of(NamePat::any().path([SegPat::any(), SegPat::any()]))
    .matches(&rim(CapEnd::End)));
```

The one thing a pattern may leave out is which piece of a thing a name is.
A loft may build the wall over one drawn side in several pieces, so one side
may answer with several names. `SegTag::LoftWall` alone matches every piece,
and `SegTag::RimEdge` every piece of their rims. Write
`[SegTag::LoftWall, SegTag::SubArc]` for the pieces of the cut arcs alone.
The joint between two pieces is no piece, and is matched by
`[SegTag::LoftWall, SegTag::SubArcJoint]`.

A pattern of a seam between two faces likewise finds each stretch of it. A
name says which stretch it is wherever another edge lies along the same line.

A loft's seam ends where its two walls turn from a convex corner to a concave
one, so a seam that turns is in pieces. `SegTag::LoftSeam` alone matches each of
them, and `[SegTag::LoftSeam, SegTag::Fragment]` the pieces alone. A piece that
a later cut made is matched by the second and not by the first: that one finds
the seams, and the pieces of those that turn, which no cut has reached.

## Alternatives, and names inside names

A selector is a union of patterns: "the box's edges *and* the pip's
rim". A name can hold other names, and those are matched by patterns
too:

- **In order**, where each has its own place, as a `Crossing`'s edge and
  then its face. You may give only the first few.
- **As a set**, where they are alike, as the two sides of a seam, the
  parts of a `Merged`, the lines of an `EdgeCrossing`, a band's chain,
  or the seams that meet at a vertex. Each pattern has to match a
  different one, in any order.

```
use pncad::prelude::*;

let node = RecipeNodeId::new(0, 3);
let face = |path| StableName { kind: EntityKind::Face, node, path };
// A boolean seam edge: the end cap of one operand crossing a
// revolve band of the other.
let seam = StableName {
    kind: EntityKind::Edge,
    node,
    path: vec![RoleSeg::Seam {
        a: face(vec![RoleSeg::Cap(CapEnd::End, RegionRef::Drawn { step: StepId::new(0, 0), member: Vec::new() })]).into(),
        b: face(vec![RoleSeg::Band(ProfileEdgeRef::Piece { step: StepId::new(0, 1), role: PieceRole::Leg, member: Vec::new() }.into())]).into(),
    }],
};

// `.of` — both sides constrained: "every Seam{Cap, Band} edge".
let cap_band = NamePat::of_kind(EntityKind::Edge).seg(SegPat::tag(SegTag::Seam).of([
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(CapEnd::End)),
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Band)),
]));
assert!(Selector::of(cap_band).matches(&seam));

// A seam's sides are a set: the same pattern written band first
// matches too.
let band_cap = NamePat::of_kind(EntityKind::Edge).seg(SegPat::tag(SegTag::Seam).of([
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Band)),
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(CapEnd::End)),
]));
assert!(Selector::of(band_cap).matches(&seam));

// Constraining one side is coarser and still honest: it matches a
// seam where either side fits.
let any_band_seam = NamePat::any().seg(SegPat::tag(SegTag::Seam).of([
    NamePat::any().seg(SegPat::tag(SegTag::Band)),
]));
assert!(Selector::of(any_band_seam).matches(&seam));

// Each pattern takes a side of its own: two caps fit no seam with one.
let two_caps = NamePat::any().seg(SegPat::tag(SegTag::Seam).of([
    NamePat::any().seg(SegPat::tag(SegTag::Cap)),
    NamePat::any().seg(SegPat::tag(SegTag::Cap)),
]));
assert!(!Selector::of(two_caps).matches(&seam));

// `Selector::any_of` / `.or` — the union. An EMPTY selector
// matches nothing.
let union = Selector::any_of([NamePat::of_kind(EntityKind::Vertex)])
    .or(NamePat::of_kind(EntityKind::Edge));
assert!(union.matches(&seam));
assert!(!Selector::default().matches(&seam));
```

## From a name to geometry

`face_frame`, `edge_frame` and `vertex_position` answer where a named
entity is, and `denotation` how many entities a name stands for.

`face_frame` and `edge_frame` answer with a `Pose`, a copy of the frame
that the surface or curve is stored with, and `vertex_position` with a
point. Where a kind has no frame of its own the door refuses, and does
not choose one: a NURBS face gives `NoCanonicalFrame`.

The kernel's internal keys never leave it, since they mean nothing apart
from the one evaluation that made them. That is why `denotation` gives a
count and not a list.

```
use pncad::prelude::*;
use pncad::document::straight;

let tol = Tol::try_witness()?;
// v4: the profile payload is its PROGRAM — a chain
// of Formula-bearing steps.
let square = LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])
    .expect("finite corners");
let mut doc = Doc::<ProfileProgram>::empty_derived("select-example", tol);
let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    let id = applied.record.minted.expect("a minted id");
    (applied.doc, id)
};
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
let (next, profile) = insert(
    &doc,
    Node::Profile(ProfileProgram { loops: vec![square.into()], ids: Vec::new(), on: None }),
);
doc = next;
let (next, cube) = insert(
    &doc,
    Node::Extrude {
        profile: profile.into(),
        distance: Formula::literal(1.0, Dimension::Length).expect("a length"),
        slide: straight(),
    },
);
doc = next;

let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");

// Select the end cap by NAME, then ask where it is.
let top = Selector::of(
    NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(CapEnd::End)),
);
let names = select(&ev, cube, &top).expect("a pattern that can match here");
assert_eq!(names.len(), 1);

// The name resolves uniquely...
assert_eq!(denotation(&ev, cube, &names[0]), Ok(Denotation::Unique));
// ...and the plane it names is z = 1. No arena key was held, and
// no coordinate was transcribed to learn it.
let pose = face_frame(&ev, cube, &names[0]).expect("an analytic cap");
assert_eq!(pose.origin.z, 1.0);
assert_eq!(pose.axis.z, 1.0);

// Vertices answer with their stored position.
let corners = all_vertices(&ev, cube);
let zs: Vec<f64> = corners
    .iter()
    .map(|n| vertex_position(&ev, cube, n).expect("a live vertex").z)
    .collect();
assert_eq!(zs.iter().filter(|z| **z == 1.0).count(), 4);

// Edges answer with their carrier's frame. Every edge of a box
// is a line: a direction, and honestly NO reference
// perpendicular — `u_ref` is `None` rather than invented.
let edge = &all_edges(&ev, cube)[0];
let line = edge_frame(&ev, cube, edge).expect("a certified carrier");
assert!(line.u_ref.is_none() && line.v_ref().is_none());

// A face door handed an EDGE name refuses by type, not by panic.
assert!(matches!(
    face_frame(&ev, cube, edge),
    Err(InterrogateError::WrongKind { .. })
));
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Faces that touch are glued

Where two bodies meet face to face, the boolean decides whether the
faces are one surface, and glues them if so. It lists what it decided in
`NodeValue::coincidences`, each cell named as its own operand names it.
A pair too close to call refuses (`docs/guide/fail-loud.md`, section 3).

```
use pncad::prelude::*;
use pncad::document::{Bodies, BodyRead, BooleanValue, Coord, Operand, Placed, TargetAxis, straight};

let tol = Tol::try_witness()?;
let mut insert = |doc: &Doc<ProfileProgram>, node| {
    let applied = apply(doc, &DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, tol).expect("the edit applies");
    (applied.doc, applied.record.minted.expect("a minted id"))
};
let len = |v: f64| Formula::literal(v, Dimension::Length).expect("a length");
// v4: the profile payload is its PROGRAM, drawn in its own plane.
let footprint = |x0: f64, y0: f64, x1: f64, y1: f64| ProfileProgram {
    loops: vec![
        LoopProgram::polygon([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
            .expect("finite corners")
            .into(),
    ],
    ids: Vec::new(),
    on: None,
};

// A unit box, and a smaller box RESTING on its top cap. Each is a
// construction in its own coordinates; the block joins the box's space
// by a placement into it, a metre up that space's z, so the resting
// relation is visible in the tree before anything is evaluated.
let doc = Doc::<ProfileProgram>::empty_derived("select-example", tol);
let (doc, pf1) = insert(&doc, Node::Profile(footprint(0.0, 0.0, 1.0, 1.0)));
let (doc, base) = insert(&doc, Node::Extrude { profile: pf1.into(), distance: len(1.0), slide: straight() });
let (doc, pf2) = insert(&doc, Node::Profile(footprint(0.25, 0.25, 0.75, 0.75)));
let (doc, block) = insert(&doc, Node::Extrude { profile: pf2.into(), distance: len(0.5), slide: straight() });
// The one bundle constructor: the slide its author writes, and the
// constant zero on every freedom left unnamed.
let placed = Placed::unmated(vec![(Coord::slide(TargetAxis::Z), len(1.0))]);
// The copy is placed into the box's space, its bundle written whole.
let in_base = Operand::Var(doc.node_space(base).expect("a construction is in its own space"));
let (doc, resting) = insert(
    &doc,
    Node::place(BodyRead::plain(Operand::from(block)), in_base, placed.bundle()),
);

// The union glues the rest its margin decides, and records it.
let (doc, uni) = insert(
    &doc,
    Node::Union { members: Bodies::spelled(vec![base.into(), resting.into()]) },
);
let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol).expect("nothing stopped the run");
let value = ev.value(uni).expect("the union evaluates");
let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
    panic!("expected a body");
};
let body = (*body.holding().finished(tol).expect("an f64 value holds a finished body")).clone();
assert_eq!(mass_properties(&body, tol, Settle::Resolution(Length::from_meters(1e-6)).within(Budget::readings(4096.0))).expect("mass").met().expect("mass").volume, 1.125);
assert_eq!(
    value.coincidences.len(),
    5,
    "the one resting pair of faces, and the block's four corners on the cap"
);
# Ok::<(), Box<dyn std::error::Error>>(())
```
