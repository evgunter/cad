# geom-brep: curved geometry and offsets

This crate says what an edge's geometry is, and proves it. It stands
between the curves and surfaces themselves (`crates/geom`) and the body
that is made of them (`crates/topo`).

- **An edge is a description**, such as "the curve where these two
  surfaces meet, near this point". A curve that stands in for it is a
  cache. It can only be made by certifying it against the description
  (DESIGN.md D2, D4).
- **Where an exact closed form exists, it is used** (D3).
- **A search only proposes.** Marching, fitting and Newton's method find
  candidates, and nothing they do is trusted. Every claim that something
  is the only one, or that all have been found, rests on an enclosure of
  a whole region.
- **Every decision is a named predicate with a margin** (`Decide`, Q1):
  definite, zero within the band, or a typed refusal in between.

This page gives the rules and their reasons. How each is met today is in
the header of the module that meets it.

## Where in the code

| Decisions | Lives in |
|---|---|
| C1 locus ladder | `crates/geom/src/curves.rs` (`Curve3`); `src/intersect.rs` (`Rung`), `src/intersect/conic_arc.rs` |
| C2 certificate | `src/edge_nurbs.rs` (an edge at rest), `src/ssi/{certify,one_arc,enclose,four,crossing}.rs`, `src/intersect/section_bounds.rs`, `src/within_band.rs`, `src/carrier_image.rs`, `src/row_contact.rs`, `crates/geom-core/src/descent.rs` (when halving stops) |
| C3 surface–surface intersection | `src/ssi.rs`, `src/ssi/` |
| C4 pcurves | `src/pcurve_cache.rs`, `src/pcurve.rs`; stored, made and walked in `crates/topo/src/pcurves.rs` |
| C5 surface pairs | `src/intersect.rs` (`route`), `src/pair_section.rs` |
| C5 curve pairs | `src/curve_pair.rs` (`method`, `meet`), `src/curve_pair/`; two spans in one plane, `src/curve_pair/plane.rs` (`InOnePlane`) |
| C5 curve against face | `src/curve_face.rs` (`route`, `boundary`, `pose`, `cross`), `src/curve_face/`; `crates/topo/src/boolean/{face_reading,stretch_reading}.rs`, `crates/topo/src/spline_region.rs` |
| C6 structure and values | `crates/geom-core/src/spline/`, `crates/geom/src/curves/fit.rs` |
| Whether two faces have one carrier | `src/carrier_eq.rs`, `src/plane_eq.rs`; asked of two faces by `crates/topo/src/carrier_pair.rs` |
| C7 tangency | `src/tangent.rs`, `contact.rs`, `edge_wedge.rs`, `enters.rs`, `conic_bend.rs`, `locus.rs`; the closed-form curves two walls share, `shared_curves.rs` (`curve_kinds`), read in `locus.rs`, `pair_section/coaxial.rs`, `section_circle.rs`, `shared_ruling.rs`, `coaxial_cones.rs`; a spline wall on a plane at one point, `wall_touch.rs`; marks in `crates/topo/src/validate.rs` (`ContactMark`) |
| C8 fillets | `src/growth.rs`, `src/growth/` (whether an edge grows into a blend); `src/distance_form.rs` (the supports' distances, which the growth and the fit read); `crates/sweep/src/blend/` (see `crates/sweep/README.md`) |
| C9 certification arithmetic | `crates/geom-core/src/interval/certification.rs`, `interval.rs`, `spline/hull.rs`, `spline/compose/`; who may use it is in `scripts/gates/certification-doors.sh` |
| C10 BVH | `crates/bvh` |
| C11 NURBS substrate | `crates/geom/src/{curves,surfaces}/nurbs.rs`, `curves/fit.rs`, `*/projection.rs`; lofts in `crates/sweep/src/{loft,skin}.rs` |
| C12 consumers | `crates/topo/src/splitting/`, `boolean/`, `merge_faces.rs`; `src/props/quad/`; `crates/geom-core/src/linalg/{svd,lsq}.rs`; `src/chart_singularity.rs` |
| O1 analytic offset mint | `src/offset.rs` |
| O2 approximating surface | `crates/geom/src/surfaces/approx.rs` (`Surface::Approx`) |
| O3 meters and fit | `src/offset_meters.rs`, `offset_fit.rs`, `patch_bound.rs`; a blend's in `blend_fit.rs`, `blend_fit/` |
| O4 shell | `crates/topo/src/shell.rs`, `voids.rs`, `replace_face.rs`, `offset_together.rs`, `offset_axial.rs` |
| O5 validator posture | `crates/topo/src/validate.rs` (`OffsetFitLane::recertify`) |

A path with no crate is in this one.

## Curved geometry (CURVED-DESIGN C1–C12)

### The locus ladder and its certificate

**C1 — An edge's description says which curve it is, and its carrier is
a curve held within ε of it.** The *carrier* of an edge is the 3-D curve
cached for it. There are three rungs:

1. A line or a circle.
2. An ellipse, or a `Spiric`: the section of a torus by a plane parallel
   to its axis. A plane that holds the axis cuts circles, and the circle
   is the form used.
3. Every other curve. The carrier is then a spline from any source: a
   curve that the kernel fitted, or one that a file stated.

- **The rung is the pair's**, from C5's table. What a carrier has to
  prove (C2) depends on the pair and on the description, and never on
  the carrier's own kind or on who made it.
- **A curve has a kind of its own where the kind is worth what it costs.**
  The cost is a method of its own, for good, in everything that reads
  curves. What it gives in return is weighed as a whole. Today that is
  mostly two things: it keeps data that someone states or asks for (a
  radius that is dimensioned, an axis that is mated), which a spline
  within ε would lose, and it is faster. Another gain counts in the same
  way.
- **A gain in speed is measured**, against a spline whose readers have no
  known defect, since a slow reader that is repaired speeds up every
  spline and not one class.
- **A kind covers the whole class of curves that share its formula**, so
  that its cost is paid once. *Not yet*: `Spiric` covers one pose of its
  class, and whether the class is worth a kind has not been measured
  ([row](../../work/sect/one-kind-for-the-square-root-curves-is-timed-beside-the-fit.md)).
- **The kinds are closed, and every other curve is a spline.** It is
  exact where a spline can be: some planes cut a cone in a parabola or a
  hyperbola, and each is stored as a rational quadratic arc.
- **A fitted curve is as small as its certificate allows.** Its spans
  come from the curve's shape and ε, and never from the steps of the
  search that found it.
- **There are no polylines.** Lines, circles and ellipses become NURBS
  only for export or meshing.

**C2 — A carrier is certified against its description, in up to three
limbs.** An edge says which curve of the pair it is in one of two ways
(D2), and each calls for its own proof.

*Named by structure.* The curve is known in advance, such as the side of
a swept wall. It was picked by construction, so nothing about finding it
needs proof. What is certified is that it lies on each surface within ε,
by its image there, at every parameter of the edge. Whether the two walls
cross or touch along it is no part of that (DESIGN `[edges]`). C7 reads
that about the edge, and does not compare the walls' own copies of it
with each other. A row that reaches a cone's apex refuses, and a circle
on a spindle torus has no row yet
(`work/spiricarm/a-spindle-chart-has-no-pcurve-lane.md`), so it is still
asked how its walls meet. *Not yet*: a row between two spline walls is
still read over its whole length, and refuses where they are not decided
to cross or to touch, since check 4 passes an edge beside a spline wall on
its stations alone
(`work/restfront/a-row-between-two-spline-walls-is-still-asked-how-they-meet.md`).

A spline wall's row that is within ε of the partner, on whichever side of
it, can be the edge. The edge's curve has to run along the row within ε.
All through its tube the wall has to leave the row with a slope of one
sign, except at an end where the two surfaces touch, which is read as a
node (C5). Any curve there in which the stored surfaces exactly meet is
then joined to the row through wall that is itself within ε of the
partner. That strip is a coincidence ([tolerance.epsilon]), so the curve
is no second branch. The strip has to end within the wall whose slope was
read, and where the tube is too shallow to hold it, the wall beside it is
read deeper. The strip's width is not compared with ε. A search may still find such a
curve. Where it can tell the curve from the row it returns the curve,
and both are within ε of the two surfaces. Where it cannot, it
escalates. *Not yet*: which of the two it returns can turn on a
difference below ε
(`work/sectarms/a-search-beside-a-zero-row-picks-its-curve-by-a-sub-eps-sign.md`).

*Named by a witness.* The curve is the branch through a given point, so
the proof has to show that there is one branch there, and that this is
it:

1. **It lies on both surfaces, at sample points.** This finds a miss
   quickly and reports it as a measured distance.
2. **It lies on both surfaces between the samples.** The curve is put
   into the surface's equation, or, on a spline, compared with its image
   there. The whole result is bounded in certification arithmetic (C9).
3. **It is the only branch near.** In a tube round the carrier, an
   enclosure of the surfaces' crossing angle excludes zero, and the
   section is shown to enter and leave each box of the tube once. So the
   tube holds one arc, and it runs the carrier's whole length. Where the
   carrier runs within ε of a side of a spline wall, that side is the one
   piece, by the rule for a row above. *Not yet*: the part of a tube past a
   closed wall's seam, beside an edge that does not cross it there, is not
   read
   (`work/sectarms/limb-3-does-not-read-its-tube-across-a-seam-beside-the-image.md`).

Limbs 1 and 2 are owed by every carrier, whatever made it. Limb 3 proves
two things: how steeply the surfaces cross along the edge, and how far
off the next branch is. Where a pair's closed form already gives both,
no tube is needed (`intersect::tube_bounds`).

- **An edge is placed by its distance from the surfaces, and not from
  the curve where they exactly meet.** It lies within ε of both, and it
  stands for the one piece of their intersection in its tube, where
  pieces that a coincident strip joins count as one. Where the stored
  surfaces exactly meet beside it, that curve lies within about
  2ε over the sine of their angle. Where they touch there is no such
  bound, since a change below ε in the surfaces can move that curve much
  farther than ε, or remove it. The figure describes the pair and says
  nothing against the edge, so it is stated and nothing refuses on it.
  So the distance certifies an edge and does not say where it is: its
  selector does ("Edge descriptions").
- **Only a measured value shows a miss.** The bound of limb 2 is an
  upper bound. When it will not come down far enough, that says nothing
  about the input. So it refuses as a limit of the kernel, and never as
  a miss or as an ambiguous input ([tolerance.recourse]). Over a box of
  parameters it is *undecided*, and the caller divides the box (E6). For
  the same reason an enclosure that holds zero proves no bound, and is
  never read as a margin of zero.
- **A line against a plane is asked at its two ends, and nowhere else.**
  At each member its height over the plane is affine, so no point between
  the ends stands further off than the further end. *Within*, *off* and
  every refusal are read there, in certification arithmetic at every
  scalar. An end past the band decides alone. Where the ends decide
  nothing, the refusal is final, one that no smaller box cures, only where
  neither end can be past the band on a smaller box. Over a box the further end may
  change from member to member. So a line that is *off* only at a point
  between its ends may be refused over the whole box, and be answered over
  a part of it.
- **A refusal is typed, and nothing is retried.** The certificate halves
  its spans until one rule stops it (`descent`), and the refusal says
  what stopped it.
- **The proof at rest is the proof that was first made.** A validator
  that certifies an edge again runs the same functions on the stored
  carrier, over the span first proved, and gets the same answer. So
  nothing that only a search knew may be needed.
- **A proof over a span is a proof over each piece of it** (O5). Limb 2
  holds at every point. For limb 3, the surfaces meet in one arc in the
  boxes of the tube that cover the piece, and it is part of the one arc
  proved for the whole.
- **Whether a carrier can be certified belongs to the scalar's type.**
  Making an edge works at any scalar that decides. Certifying it is a
  separate function, which a scalar without that arithmetic cannot call.
  A dual number therefore carries no certificate. It is read against the
  `f64` evaluation of the same input, which does (DL1, DL3, DL5.3).
- **A check's name is given once**, by `CertCheck`'s own `Display`, as a
  phrase that a person would write. It says what kind of quantity was
  measured, since not every check measures a distance. An exhaustive
  match holds the names, so a new check cannot go without one.

**A spline wall's image of a curve is one function**
(`carrier_image::carrier_image`) of the curve, the wall and the band. It
has one answer beside any partner, in the search and at rest, and that
is what lets the proof be repeated. So it takes no starting point from
its caller, and no stored hint.

- It starts at a point fixed by the curve, or by the span where the
  curve has no domain of its own. It finds the wall there, and follows
  the wall from each foot to the next. So it stays on the sheet of a
  folded wall that it started on.
- A side of the wall's net is known in advance. Its image is that side's
  own line, and nothing is followed.
- It refuses where the curve leaves the wall, and where its starting
  point has two places on the wall. *Not yet*: a second place farther
  along the curve is not looked for
  (`work/sectarms/a-wall-image-reads-its-branch-as-unique-only-at-its-entry.md`).
- The feet that place it are a search, and leave the record where its
  certificate holds (`docs/predicate-dimension-audit.md`, F100).
- **What chose the image's lap is on the record.** A certificate that reads an
  image on a spline wall first asks whether the wall closes, of both channels,
  at every member of a box and wherever the image lies. For each closed
  channel it says which end of it the image stands at, since an edge along a
  seam has two images, a lap apart (`chart_cover::laps::NetClosure`). A spline
  pair reads each wall once for incidence and once for its tube. *Not yet*:
  which of the two images is built turns on a rounding, and a reader of one
  point of the wall asks whether it closes only where the point leaves the
  knot rectangle
  (`work/leafrecord/an-edge-on-a-spline-walls-side-is-named-in-the-domain-only-where-an-enclosure-leaves-it.md`).
- A curve that crosses a closed wall's seam is followed in the chart's
  cover, where one lap further is another point. The image breaks at the
  crossing, with its foot on the seam's line, and the certificate charges
  the gap between the wall's two rows there. Where the rows part past the
  band, the wall is not closed, and its side is a side. *Not yet*: a gap
  in the band is to escalate, since the wall may be closed, and is read as
  no closure
  (`work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`).
- The tube of such an edge is read lap by lap. *Not yet*: the part of a
  tube past a seam beside the edge is not read
  (`work/sectarms/limb-3-does-not-read-its-tube-across-a-seam-beside-the-image.md`).
- *Not yet*: an image that runs out of its allowed refinement is to end
  as a limit reached, and not as a fault of the edge (Ev, PR 8918)
  (`work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`).

### Surface–surface intersection

**C3 — March, then certify.** No step of a march can prove that no other
branch is near, since it sees only where it is. So none is asked to. A
march gives a candidate curve, C2 certifies it, and a separate
accounting of the whole domain shows that none was missed.

- **The unknowns are those that the surfaces leave.** A surface with an
  equation in metres (all but NURBS) enters by it, and a NURBS surface
  by its chart. So two analytic surfaces are traced in space, one beside
  a spline in the spline's chart, and two splines in both charts at
  once.
- **What is searched is always bounded**, and never by a face's outline.
  A spline's own rectangle bounds it. Two analytic surfaces are searched
  in a ball that holds their whole section where the pose gives one, cut
  by the region that the pair's faces can share in the operation: every
  point where a face on one carrier can meet a face on the other, taken
  over all of those faces together. So two faces on one carrier get one
  answer, and a point that none of the pair's faces reaches, such as the
  apex of a frustum's cone, is not read. *Today's means*: the region is
  the hull of where the covers of each of the pair's face pairs meet,
  padded by the band, and it is held as a cover. A cone reads it as a
  window along its axis from its apex, two cylinders read it by its
  window along each axis, a plane and a cylinder of either kind by its
  window along the wall's axis, and a pose levered over a ball reads the
  cover's ball. *Not yet*: one kind is still read over one ball for
  the whole operation: the cone pairs (a cone against a cylinder of
  either kind or another cone), which decide their apex where no face
  holds it
  (`work/sectcone/the-cone-pairs-decide-their-apex-where-no-face-holds-it.md`);
  inside the Boolean a held plane × cone pair is still read again at
  other reaches: the plane wall lane's chord, the vertex fan at a cone's
  apex and the pierce germ there, each through `chord_join` at the cone
  face's own reach
  (`work/sectcone/the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach.md`),
  the sectors
  (`work/sectcone/the-sectors-read-a-plane-cone-pair-at-their-own-window.md`)
  and the interior-loop guard
  (`work/sectcone/the-guard-reads-plane-cone-on-its-own-classifier.md`).
- **A branch is closed, or ends on that boundary, or ends at a node**
  (C5). Where a spline takes part, its boundary is solved first. Those
  crossings, and nodes, are the only ends that a branch can have. Two
  analytic surfaces whose ball holds their section have no boundary to
  meet, and a branch that the region cuts ends where it crosses the
  region's ball, wherever the march's steps happened to land. The ball
  that cuts a section is not what its pose is levered at: a caller that
  reads the section near one edge, whose own ball the edge touches, may
  list it over a wider one (`section_domain`), and the levers stay the
  edge's.
- **Where the section runs along a side of the wall**, no crossing is
  picked. The side is reported as a region in which the section is known
  to lie, and the accounting takes it as such. Between two splines this
  is so only for a shared row or corner that the caller names, and any
  other refuses. What the section does beside a named row is proved, and
  not assumed: the walls cross there at an angle, or they leave the row to
  opposite sides of a plane, so that each solution is on it to ε. The
  second holds where the walls run on smoothly into one another
  (`src/ssi/apart.rs`). A section that is tangent to a side refuses, and
  names the side.
- **In a channel the wall closes in, its two sides are one line of the
  wall.** A section along that seam is listed once, and reaches both
  sides, and the two sides of the other channel, where its ends lie. A
  wall that is not decided closed keeps two lines.
- **A section that crosses such a seam does not end there.** The seam is
  the chart's edge and not the wall's, so where one arc ends on the
  channel's one side and another starts on its other, the two ends are one
  point of the section, and the listing says so (`SectionJoint`). They are
  joined only where that is decided: they stand at one point within the
  band, no other arc ends there, they leave it in opposite directions, and
  they cross the seam at an angle that the band does not hold. Anywhere
  else the point is listed with why its ends are not joined
  (`Unjoined`), and a Boolean that needs it refuses by that name. A
  direction is read from the two surfaces' normals, since a fitted curve is
  held to its place at its ends and not to its tangent. Two arcs that are
  joined may meet inside a box round their joint, and nowhere else. The
  Boolean puts a vertex at a joint inside both its faces, so an edge that
  runs smoothly over a seam is left in two there
  (`work/sectarms/an-edge-that-runs-smoothly-across-a-closed-walls-seam-is-left-in-two.md`).
  *Not yet* where both surfaces are splines: that section lists no joint,
  and its arcs end at the seam
  (`work/sectarms/a-section-of-two-spline-walls-lists-no-joint-at-a-seam.md`).
- **More spans go only where the fit or the certificate asked for
  them.** The fitted curve holds none of the march's samples, and a span
  of it that misses them is halved. When limb 1 or 2 refuses, it names
  the spans it refused, and those are halved, with new samples where a
  span has too few. Limb 3 reads its tube as one claim and names no
  span, so where it is undecided every span with samples to spare is
  halved. If halving does not help, the certificate's refusal stands,
  with what each round of limbs 1 and 2 refused. The boxes that a branch
  is read in are as wide as its spans are long, so a later reader that
  refuses for their width has the branch halved in the same way.
- **Finding every branch is part of the operation**, which returns all
  of them or refuses. Where the pose gives the number of components, the
  march has to match them one to one. Otherwise the whole domain is
  divided until each cell is shown to be empty, or to lie in the tube of
  a branch already found. A cell that is neither at the smallest size
  refuses.
- **Two splines are shown apart in their own frames**, along each wall's
  normal and tangent near the cell as well as along the world's axes, so
  that whether they are turns less on how the pair is placed
  (`src/ssi/own_frames.rs`). *Not yet*: a pair that is clear along a
  world's axis and along no direction of either chart can refuse once it
  is turned
  (`work/sectarms/two-flat-strips-clear-along-no-chart-direction-refuse-once-turned.md`).
  An arc's certificate is read along the world's axes, so a turned pair
  can take several times the cells, and one that crosses at a low angle
  can refuse
  (`work/sectarms/a-low-angle-pairs-arc-certifies-as-drawn-and-escalates-once-turned.md`).
- **Near a tangency** the angle between the surfaces is too small to
  measure over the room there is, and the search refuses toward C7. The
  room at a point is the smaller of the operation's size and the
  surfaces' radius of curvature there.
- **A spline is read against an equation in the equation's own frame**,
  its axis or a plane's normal one of the axes, so that an answer does
  not turn on how the pair lies to the world's axes. *Not yet*: against a
  plane this is so of the spline's slope across it alone
  (`work/sectarms/a-chart-constant-across-a-plane-loses-its-refusals-name-in-the-planes-frame.md`).

`Section` (two splines) and `ImplicitSection` (a spline and an equation)
offer two questions. `all()` finds everything. `branch_at(seed)` gives
the branch through the point that the seed settles on. It does not
promise that this is the branch nearest the seed, since Newton's method
gives no such promise. So a caller has to check the branch it gets, as
an offset does against the edge's moved ends.

### Pcurves

**C4 — Each half-edge stores the image of its edge in its face's chart,
certified in metres.** A *pcurve* is an edge drawn in the `(u, v)`
coordinates of a face. What is certified is a distance in space: over
the whole edge, the surface at the pcurve's point is within ε of the
edge's point. No tolerance is ever stated in `(u, v)`, because a chart
stretches.

**The 3-D curve is the edge, and the pcurve follows it.** It uses the
edge's own parameter. Which way round the face it runs is derived.

*Where it is stored.* Each half-edge on a curved face has a row, and a
finished body with one missing is refused by tier 3. The one exemption
is a scalar that cannot certify a fitted image, such as a dual. A plane
needs none, since its image is exact arithmetic on demand. An operation
may drop rows while it works, and makes them all again before it
returns. A curve that no route can image refuses where the body is made.

*Which form.*

- **Where the image has a closed form, that form is stored**, and is
  proved by comparing coefficients. The proof covers every parameter at
  once, so there is nothing between samples to miss.
- **Otherwise, on an analytic surface**, it stores the curve sent
  through the chart's own inverse (`Projected`), cut into pieces that
  each stay in one sector of the angle. An elliptic cylinder's is the
  round cylinder's that its section stretches to, where the angle, the
  sides and the incidence are the wall's own; no length on the wall is
  longer than its image, so the bounds read there hold. A spline's miss
  comes back to the wall part by part; a conic's and a line's is kept at
  the image's length, which is over the wall's own by the ratio of the
  semi-axes at the most. **On a spline surface** it
  stores the image of C2, with a bound between its samples.
- **The closed form is a faster lane and not a different answer** (D3).
  It is taken only where the curve is shown to have it, such as a line
  that is a ruling of a cylinder. A curve that is merely close takes the
  general lane. A curve that is off the surface is a contradiction in
  the input, whatever its kind. *Not yet*: a line within the band of a
  sphere or a torus
  (`work/pcert/a-line-within-the-band-of-a-sphere-or-torus-has-no-general-image.md`),
  and any curve on a spindle torus
  (`work/spiricarm/a-spindle-chart-has-no-pcurve-lane.md`), have no
  general lane, and a curve on a spheroid has an image only where it is a
  conic
  (`work/ovoid/a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face.md`).

*Angles.* An angle comes back to where it started, so a value read off
the geometry does not say which turn it is on.

- **A chart coordinate never wraps.** It lives in the chart's cover,
  where one turn further is another point.
- **The number of turns is decided once and stored.** Where one
  half-edge follows another round a loop, the row stores the whole
  number of periods between them (the *joint element*). It is found by
  comparing half periods, and never by rounding a value. A sphere also
  has a second name for each point, across the pole, and the element
  says which is meant.
- **At a pole or an apex** all angles are one point. The element there
  is the turn on the face's side, and an end that cannot be decided
  refuses.
- **An edge that ends on a pole or an apex has its limit angle there.**
  The angle near that end is read off the edge's distance from the axis
  with the factor that vanishes at the end divided out, which gives the
  same direction and is not zero there. The error bound pays for what the
  division drops. *Today's means*: a circle or an ellipse that ends on a
  sphere's pole, and a spline that ends on a sphere's pole or a cone's
  apex, where the edge's producer has decided that it does
  (`SingularEnds`). *Not yet*: a spline whose end there is not the end of
  its own knots
  (`work/sectcone/an-apex-end-inside-a-nets-domain-takes-no-reduced-radial.md`),
  a spline of one knot span at `Interval`
  (`work/sectarms/a-one-span-net-from-a-spheres-pole-certifies-at-f64-and-refuses-at-interval.md`),
  and the volume of a face with a circle through its pole beside a spline
  edge
  (`work/sectarms/a-conic-through-a-spheres-pole-beside-a-spline-arc-has-no-azimuth-rate-in-the-volume.md`).
- **The loop's coordinates are sums of those elements**, so nothing
  stored depends on which half-edge a loop starts from. A seam needs
  this: both of its halves are on one surface, with one image and two
  different elements.
- **A polygon in the chart is built only for a loop that closes there**,
  which its elements say when added up, and only where each was decided
  with room to spare.

*What an edge between two faces is.* The keys alone decide it. Both
sides on one surface record: the edge is a curve of that chart
(`EdgeDescription::Chart`). Two records: it is their intersection. Two
records are never one surface at rest, because whatever decided that
they coincide put the faces on one record ([coincidence.door]).
`docs/PCURVE-UNIFY-DESIGN.md` has the rest.

### Dispatch

**C5 — What a pair of kinds does is one table, with no fallback at run
time.** Each table is an exhaustive match, so a new kind does not
compile until every pair has an answer. "Try the closed form, and march
if it fails" is not among the answers, because then a failure would
silently choose the method. A pair that is not built refuses, and says
what is missing.

**The pose is decided once, before any curve is made.** How two surfaces
stand (apart, coincident, tangent, crossing) is one decision, and every
reader reads that one. It is a margin in metres: closed form where there
is one, otherwise a certified sweep. In the band it does what the use of
the answer asks ([verdicts.consumers]). Where the answer decides which
cells there are, it escalates. Where it decides only which formula stands
for a curve, it is a lane choice, and keeps the general form: the exact
curve, which is right whichever way the reading goes. *Not yet*: a plane
close to a cone's apex refuses in the band
(`work/honeone/a-plane-near-a-cones-apex-refuses-where-only-the-formula-is-open.md`).

#### Two surfaces

*Which rung.* `intersect::route` is the table. It gives each pair of
kinds its rung, and the pose then says whether a closed form serves.

- **Rungs 1 and 2**: a plane with a plane, sphere, spheroid, cylinder,
  elliptic cylinder or cone, or with a torus, where the plane holds the axis, is square to it, or is
  parallel to it and nearer than the inner equator; two spheres; the
  coaxial pairs that cut circles; and two cylinders that are parallel,
  or equal with axes that meet.
- **Rung 3**: every other pose of the analytic kinds, and a spline with
  anything. Two cylinders whose axes cross, round or elliptic, are read by
  how wide each is along the common perpendicular: seen along it each is a
  strip, and the strips say whether the walls are clear, cross in one loop
  or cross in two (`CylinderCylinderPose`). On parallel axes, one of them
  elliptic, they meet in the rulings through the common points of their
  sections, which the certified walk of the one section on the other wall counts
  (`CcStance::Abreast`). An elliptic cylinder and a sphere
  or a torus are marched whole over the ball that holds the bounded one, with
  no tangency decided ahead: a pair that touches is left to the march, which
  refuses what it cannot account for (`EllipticMarchedPose`). A cone's
  rulings are swept against an elliptic cylinder as against a round one, each
  read on the round image that the wall shrinks to, where no length is longer
  (`ConeRuledPose`).
- *Not built*: a spindle torus with anything
  (`work/spiricarm/a-spindle-sheet-has-no-section-with-anything.md`);
  a spheroid with a curved surface
  (`work/ovoid/a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face.md`);
  an elliptic cylinder with a spline
  (`work/lathe/an-elliptic-cylinder-has-no-section-with-a-curved-surface.md`),
  or with a cylinder of its own width across axes that meet
  (`work/lathe/an-elliptic-wall-of-its-partners-width-has-no-bisector.md`);
  and two cones through one apex, and a cone whose apex touches a torus
  that it is not coaxial with
  (`work/sectcone/three-cone-poses-have-no-section.md`). Two cones of one
  aperture on parallel axes meet in one plane's conic, which the section
  value reads elsewhere and its door lists for the Boolean
  (`ClosedDoor::on_the_value`); *Not yet*: a parabola or a hyperbola
  there carries nothing, as plane × cone's does
  (`work/sectcone/two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing.md`),
  and each cone's seam, parallel to a generator of the other, pierces it
  unsettled
  (`work/sectcone/a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled.md`).
  Import asks for one line or circle that a swept bar's cones share, and
  not for their section, so it reads `src/shared_curves.rs` there.

`Surface::Approx` (O2) is met through its fit. Its distance from what it
approximates is the face's claim (O3, O5), and is not added to the
edge's. So such an edge lies within `2ε/sin θ` of the curve described,
for a crossing angle `θ`. That figure is stated and not enforced (C2).

*When two surfaces are tangent.* A sphere, a cylinder and a torus are
the points at a fixed distance from a point, a line or a circle, their
*spine*. Two of them touch exactly where the distance between their
spines is at a critical value that equals the sum or the difference of
those fixed distances. So tangency is one question about spines, and a
cone enters it as its own spine at distance zero. Beside a spline, it is
where the partner's residual over the wall has a critical point with the
value zero. *Not yet*: two splines have no such decision, and only the
certificate finds that they touch
(`work/sectarms/two-tangent-splines-are-found-only-by-the-certificate.md`).
*The section value* (`pair_section`) is what the boolean reads. It lists
the components (closed loops, open arcs and touches) and the nodes where
arcs meet.

- **It is classified first and carried after.** Classifying decides the
  pose, and counts the components where a closed form can. Between
  analytic surfaces it marches nothing. Beside a spline it may have to
  read the whole section. Carrying makes the curves, and has to match
  that count.
- **A place on the section is read by the point's foot on the carried
  curve**, and not by the nearest witness. A foot that cannot be decided
  escalates.
- **A branch beside a spline is carried with the region that it can lie
  in**, against an equation or another spline alike: the tube that its
  certificate proved, less every part where the two surfaces stand
  farther apart than the band. A point is read on a branch only in its
  region, and two branches whose regions cannot be told apart are not
  carried (`src/pair_section/cells.rs`).
- **What the boolean's *interior-loop guard* asks is about the two
  faces**: whether a closed loop of the section can lie inside both. So
  a graze or a tangency of the two surfaces that is not on both faces is
  no reason to refuse. Today's means are a reading of the two faces and
  one of the whole section, with its refusals, and either one clears the
  pair. Their order is for cost alone: with a spline face the two faces
  are asked first, and of two implicit faces the section is read first,
  and the faces are asked before it is marched and where it refuses.
  *Not yet*: such a graze still refuses where the reading of the faces
  does not see an end of a face, or cannot settle the pair
  ([the ends](../../work/sectarms/the-two-faces-reading-leaves-some-ends-of-a-face-unread.md),
  [two donuts](../../work/secttorus/two-donuts-in-general-pose-stop-at-the-interior-loop-guard.md)).
  - A component that reaches the edge of a spline's rectangle is not
    inside the face, where each side that it reaches is an edge of the
    face.
  - Two spline walls are read with what their faces share handed in from
    the topology: each side of either that the other holds over the whole
    of it, whatever part of it their edges cover, since the reading is over
    the two whole charts; along any other side, each edge that runs along a
    side of both, or the stretch of it that does; and each corner, of both,
    whether or not a cut left a face a vertex there, or of one where it
    stands on a side of the other. A corner with no vertex is handed in
    only where it is proved one point of both walls, and one that the
    reading cannot read is as one not handed in. These are facts of
    the walls, so they are gathered over every pair of faces on the two,
    and the guard and the join read the one section. What is handed in is
    still listed in it.
    *Not yet*: a corner on a side whose edge has a spline carrier is not
    handed in
    ([the row](../../work/sectarms/a-corner-on-a-side-with-a-spline-carrier-is-not-handed-to-the-guard.md)),
    and a corner within the band's zero of one of the other's, and not at
    it, can refuse
    ([half a zero off](../../work/sectarms/a-wide-boss-half-a-zero-off-a-corner-refuses-where-a-narrow-one-builds.md)).
  - What is set aside beside a shared edge leaves no strip of the side
    unread. A shared edge that ends within the band's zero of the side's
    own end is taken to run to it, and what the walls may stand apart
    over the strip is charged with the strip's length. It is needed
    because an edge's image ends where its map's value does, which can be a
    rounding short of the side's end. Today's means is the charge in
    `ssi/pair.rs`, `side_ends`.
  - The part of a spline wall that is past the end of the other face can
    hold no such loop, and is set aside. A part that is past the end
    only to within the band is set aside too, but only at an end where
    the other face has an edge, and only if a loop there could not run
    on farther inside that face.
  - Whatever the section does wholly within the band of that end is on
    its edge: a loop, a touch, or a stretch along it. The guard says
    nothing of it, and the reading of the edge against the wall answers
    for it.
  - Surfaces that coincide are clear only where all of the wall is set
    aside.
  - A cylinder, cone, sphere or torus face is read as a wall too, over
    the rectangle of its surface's chart that holds it, against the other
    face's ends. Two such faces are read with nothing set aside at an
    end, only past one, so no loop is left to an edge's reading. A side
    of the rectangle that is a seam, a pole or an apex is no edge of the
    face, and a loop may cross it.

*Nodes.* A **node** is a point where the section crosses itself. There
one surface's residual, read along the other surface, has a critical
point with the value zero, and its second derivatives have both signs.
Two smooth curves then cross. If they have one sign, the point is an
isolated touch. If they vanish in some direction it refuses, except that
a plane along a cone's side meets it in that line.

- The node carries the two directions and which surface is on top in
  each sector. Each arc is its own component, with its own curve, and
  names the direction in which it leaves.
- The tube of limb 3 cannot reach a node, since the angle there is zero.
  So the arc is carried up to a small box round the node, and that box
  is proved to hold the one node and no other tangency. How big the box
  is, and how it is found, is today's means (`ssi/{node,crossing}.rs`):
  between two analytic surfaces, the zero of the pair's tangency system
  that the Krawczyk operator proves alone in the box, read for a cone or a
  torus against a cone, a cylinder, a sphere or a torus. *Not yet*: no
  section of a torus is marched to such a node, so one that crosses itself
  refuses at the pose
  (`work/ssi/no-march-ends-at-a-toruss-crossing-tangency.md`).
- A cone's apex on another surface is a node or a touch by the same
  rule, read from the cone's own form. *Not yet*: a crossing tangency of
  a cone and a sphere refuses
  (`work/sectcone/a-cone-sphere-tangency-beside-a-crossing-refuses-at-the-pose.md`),
  and so does a spline wall that crosses itself at a cone's apex
  (`work/sectarms/a-spline-wall-crossing-a-cone-at-its-apex-lists-no-node.md`).

- **A spline wall's pole on a plane is on it by structure.** A whole side
  of the chart is that one point, so the height over the plane is zero all
  along the side, and no search tells the section from it. Its place is
  decided once, at the point: in band refuses. The section is then the
  lines of the chart that lie in the plane, each an arc that ends at the
  pole's own point, with a proof read off the net
  (`pair_section/spline_implicit/pole_lines.rs`); with none it is the pole
  alone, a touch. Two such arcs of one wall meet at the pole and are not
  joined there: each crossing at the pole takes the one that leaves the
  way it does (`CarriedSection::left`). The proof is of the plane as it was
  stated: an edge on the plane stated otherwise (another origin, the normal
  the other way) has the line proved again there, with what it stands off
  charged (`LocusCertificate::restated`). *Not yet*: a section from a
  pole that is no line of the chart
  (`work/splice/a-plane-that-leans-through-a-spline-walls-pole-refuses-to-split.md`),
  and a Boolean's reading of one
  (`work/splice/a-boolean-with-a-plane-through-a-spline-walls-pole-refuses.md`).
- **The wall's normal at a pole is the limit of its normals there**, where
  that is one direction all along the side (`collapsed_normal.rs`). A cone's
  apex and a fold have none, and refuse.

#### Two curves

`curve_pair::meet` takes two *spans*, each a curve and an interval of
it, and answers where they meet.

- **A meeting is where a span is certainly on the other**: a point, for
  a crossing or a touch, or a longer run. A **stretch** is where it is
  not certainly off the other.
- **A stretch with one meeting is that meeting.** With none or several
  it escalates, since between two meetings in one stretch the curves are
  never clearly apart, and they might as well be one run.
  A meeting names what its stretch took in beside its own point: a span's
  far end, or a place where the curves cross or come nearest
  (`Meetings::took_in`). So a reader that excuses a meeting, as the vertex
  that two edges share, sees where it would excuse a fold or a crossing.
  What cannot be told from the meeting is the meeting: a place within the
  band of its point, a touch, and a crossing of two curves that pass each
  other by no more than they are stored to.
  *Not yet*: it does not say how far its stretch runs, so a sliver between
  two edges beside their vertex is excused
  ([row](../../work/ovoid/a-meeting-does-not-say-how-far-its-stretch-runs.md));
  and at a fine tolerance a shallow corner's own crossing is stored past the
  band of it, and is named or refused
  ([row](../../work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md));
  and over a box a sound corner near a tangent, but no smooth joint of a line and a
  conic, refuses where its root comes out wider than the band
  ([row](../../work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md)).
- **Over a box, where two spans share an end is what their holder says of it**, and the
  reader takes it: each carrier's own end within so many of the band's zeros of the one
  point, at every member. The numbers say it only to the width of the box. An edge's
  certificate says it of its vertices (`Span::joined`), a cut of one curve is one point of
  it (`Span::ending_at_cut`), and a sketch's segment passes on what its own checks showed
  (`SketchSpan::landing_within`; `crates/profile/src/seg.rs`, `Landed`). Nothing behind
  those doors reads it again, so a figure that is too small is a pair wrongly found clear,
  and whoever states one decides it first. A span read off a surface's chart carries none
  of it (`SketchSpan::charted`), and is read from the numbers.
- **Two edges on one curve are one run, whatever nets they are stored
  on**, decided once by a bound that holds all along the run and by no
  search. The run's ends are the edges' own ends, each with its foot on the
  other edge. The two parts between them are brought to one degree and one
  set of knots, and no point of one is further from the other than the
  farthest pair of their control points, with what their weights differ by.
  *Not yet*: that bound pairs the parts parameter by parameter, so it shows
  a run only where the two parameters keep step, and a straight spline that
  runs unevenly along a line refuses
  ([row](../../work/nearcopy/two-edges-on-one-curve-whose-parameters-do-not-keep-step-refuse.md)).
- **A touch is an arc and not a point.** Two curves that touch stay
  within the band for a while. The answer gives a point and the arc.
  Whether the curves cross there, and on which side of each the other
  runs, is decided once, with the meeting. A question that the arc could
  straddle is answered by that, and never by the directions at the point.
  The curves stand clear at the arc's ends, so those say whether a point
  is within it. An edge can stop anywhere in the arc, and the touch is
  then the two curves' and no meeting of the edges. So a reader at an
  edge's end asks the two carriers, past the ends of the edges. Where no
  reading decides whether they cross, the meeting says so. *Not yet*:
  only the census and the overlap ask it at an edge's end. The cut's fate,
  the slit, the split's cones and the link read the directions there
  ([row](../../work/lever/a-corner-in-a-touchs-arc-is-read-by-tangents-outside-the-census.md)).
- **The ends come first**, each read against the other span.
- **The table is given points and no topology.** Two edges that share a
  vertex are found to meet there because their ends do. A caller that
  knows the vertex names it as each edge's end (`Span::joined`), because
  the two ends can each be ε from the vertex and so 2ε from each other.
  A caller that knows that an end of each is one vertex says that
  (`InOnePlane::sharing`), and no distance is read there, because a
  vertex that is a box is as far from itself as the box is wide.
- **Whether two spans are apart is a narrower question**
  (`curve_pair::apart_past_ends`): every point of one definitely past the
  band from every point of the other, but beside an end that they share.
  It looks for no meeting, so it answers for two long curves close beside
  each other where the search for their meetings gives out. It reads the
  spans' control nets, and walks along them only beside a shared end and
  on a spiric, which has no net. "Not shown" is no answer, and never says
  that they touch. In one plane, a refusal that found no meeting but the
  shared vertices is put to the same question by another reading
  (`InOnePlane::meet`, `parted_past_ends`), since two carriers can be in the
  band of each other where neither span is. That one walks beside no shared
  end: two legs part at their corner by a line through it, or are refused.
- **Two spans are proved apart from where each can lie, before a reading
  of their whole curves escalates.** Two circles may come within the
  band of touching at a place that neither arc holds, and that says
  nothing about the arcs. The proof is a lower bound on the distance
  between the spans, and it counts only where it is certainly past the
  band. Today the pose of a conic with a line or a conic reads it
  (`EdgePairPose::SpanClear`), from each span's cover: how far it stands
  from the other's curve, and how far the two part along a direction.
  *Not yet*: a cover reads no distance from an ellipse
  (`work/ovoid/a-cover-reads-no-distance-about-an-ellipse.md`), and two
  spans that share an end, as consecutive edges do, still escalate on a
  near touch that neither holds
  (`work/cpair/two-spans-that-share-an-end-escalate-on-a-near-touch-neither-holds.md`).

**Two curves on one surface are a different question.** Their distance
in space is zero wherever they cross on the surface, so measuring it
would read only rounding. There, one curve is met with a surface that
holds the other and crosses the carrier all along it
(`curve_pair::on_surface`). That surface is the other's *plane* where
the plane is square to the carrier along it, as a meridian's, a ruling's
and a cylinder's parallel's are, and else one that is: a cone's
parallel, a sphere's small circle, and a torus's parallel beside a
spline take a sphere. A curve that stands a little off the carrier
crosses a square surface where its foot crosses the other, and may cross
a leaning plane far from there. Where the plane is nearly square (within
one in 8, today) it stands for the sphere, which grows without bound
there, and what it leaves is kept in the meeting's reach. A fixed table
says which curve is met with which one's surface, and a pair with no
such choice is fixed all the same and escalates in the band. In a plane
surface no such plane exists, so its curves are met by formulas of the
plane (`curve_pair::InOnePlane`; *not yet* a spline or a spiric,
`work/cpair/two-curves-in-one-plane-have-no-arm-for-a-spline-or-a-spiric.md`).
So that a curve is really on its surface, a curve on a surface is
built from chart coordinates on a surface record, and a pair on two
records refuses.

#### A curve and a face

A span meets a face in the same words: stretches, meetings, escalations.
It is decided from the strongest evidence first, and each step reads
only what the last one left open:

1. **The topology.** A span that is found to run the whole of one of the
   face's body's own edges is that edge. It meets the body's faces only
   where the edge does, so their insides are not read. This rests on the
   boolean's premise that its operands are valid.
2. **The span's ends.**
3. **The face's boundary**, edge by edge, through the table for two
   curves. A run along one is a coincidence ([coincidence]).
4. **The face's inside.** The span is met with the whole surface, and
   each meeting is then placed in or out of the face.

The fourth has one question and one answer, for every reader:

- **`pose` says how the span stands to the surface**: in it, apart from
  it, touching it, through a point where the surface has no tangent
  plane, or meeting it at separate points. In the band it escalates. No
  reader decides this for itself.
- **A span that is certainly on the surface from end to end lies in it**,
  whatever its curve does beyond the span. That is one meeting, the whole
  span, and a root inside it is not another. The span is split where it
  meets the face's boundary, and each piece is in the face or out of it.
- **`cross` places the meetings.** Where it cannot decide, it returns
  what it found, and the *windows* of the span that it could not settle,
  each with its reason. So a problem in one place does not hide an
  answer in another. A window refuses the reading unless it is certified
  to lie outside the face.
- **How a span was cut is no fact about it** (`[verdicts.consumers]`), so
  an answer leaves nothing on the record of the cuts that found it. A
  window holds what was left undecided on the way to it, and an answer
  that rests on the window puts that on the record. A refusal does. So
  does a side read past the window, since a member of the box may turn
  inside it, unless the window shows that the curve keeps to that side
  there. An answer from short of the window does not. *Not
  yet* in the ring composite's walk
  (`work/leafrecord/a-ring-composites-walk-leaves-its-cuts-on-the-record.md`).
- **The end rule: an end owns what is joined to it.** A root that is
  linked to one end of the span by a run that is certainly on the
  surface all along is that end's meeting, however far off it was found.
  Otherwise one touch near a vertex would be counted twice. On a closed
  curve, a root in the gap that the span leaves can be linked to both
  ends through the gap, and then it is the meeting of each.
- **An end in the band's gap owns no meeting.** An end the band reads in
  its gap, neither on the other object nor decided off it, owns no
  meeting: it is owed a meeting that holds it or lies within the band's
  escalation width of it, and otherwise escalates on its own reading,
  and the refusal names the end (`CrossWhy::End`). A
  run with a point in the gap, an end included, or whose certificate did
  not finish, joins neither way, and a root whose place turns on such a
  run escalates over it, naming the end where the reading it quotes is
  the end's own point (`RootGap::End`).
- **A root is solved or proposed.** A closed form gives a root that
  later work may differentiate. A search gives a proposal: a candidate,
  and the bracket that it is proved to lie in. Where it stands on its
  span is decided for every point of that bracket, or refused. It is
  stored through one door, which each scalar passes in its own way
  (DL5.2, DL5.3).
- **A crossing's side of a face's boundary is asked of the span.** Where
  the span is certified to stay on the surface from the crossing to a
  point where it meets the boundary, the two are one meeting, and it
  stands at that point (DL5.2). Where the span leaves the surface in
  between, the boundary point belongs to another crossing. Where the
  span is shown to meet no part of the boundary so, the crossing's own
  point says which side it is on. Where neither is shown, or two such
  points are decided apart, the reading refuses. This holds of a root
  that the end rule gives to an end as of any other, so the boundary is
  read before the end rule: where the span meets a member of the face's
  boundary on the stretch by which such an end is on the surface, apart
  from the end, it meets that member there and is split there, and each
  piece is read as a span of its own. Where on that stretch the root
  stands changes nothing. Today `Stored::part_about` gives the part of
  the span to read, `Stored::until` decides what lies in between, and
  `stored_beside` gives the point's parameter the tangent of the
  equation that it solves.
- **A surface with no signed distance is given none.** A point is on a
  spline by a certified foot, and off it by a lower bound on its
  distance. An elliptic cylinder's is the root of a quartic, which is not
  solved for: a few moves bring a wall point to the foot (`foot`), from as
  deep as half the radius that the section bends at at its sharpest, which is
  the reach that a reader is handed. Farther off, it answers no distance but a
  length under it and one over it, each by its own name (`Nearest::least`,
  `Nearest::most`); and a distance in closed form is refused (`distance`).

*Not yet*:

- a `Spiric` against any face but a plane
  (`work/reachhold/spiric-operand-edges-reopen-with-their-first-producer.md`),
  and any span against a spindle face
  (`work/spiricarm/a-spindle-sheet-has-no-section-with-anything.md`), any but a
  line, a circle and an ellipse against a spheroid face
  (`work/ovoid/a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face.md`),
  and against an elliptic cylinder's face a touch of a circle or an ellipse,
  whose roots are read, and any span of a spline or a spiric
  (`work/lathe/a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots.md`);
- a span on the surface from end to end is read as lying in it for a line
  on a plane and a circle on a torus. For the other pairs it still comes
  back as a crossing or a refusal, and a boundary meeting past the root is
  not read
  (`work/splice/a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface.md`);
- a line's crossing of a spline chart, stored at a dual
  (`StoreRefusal::NotBuilt`;
  `work/germ/a-spline-crossing-at-a-dual-is-not-built.md`);
- a conic's run on a spheroid, whose end is read by its chord alone
  (`work/ovoid/a-conics-run-on-a-spheroid-is-read-by-its-chord-alone.md`);
- a reader that still places a root that a run joins to an end by a rule
  of its own
  (`work/splice/the-junction-window-gives-an-ends-root-to-a-declared-junction-ahead-of-cross.md`).

### Fitted-cache structure

**C6 — A carrier's structure is decided once, for every value it can
stand for.** Over an interval, a carrier stands for a whole family of
curves, one for each point of the parameter box. A certificate about the
family makes sense only if every member has the same shape of data.

- **Structure** is what can be counted: the degree, the numbers of knots
  and control points, the multiplicities and order of the knots, and
  every choice that a fit or a skin makes. It is one answer. At a point
  it is read off the values. Over an interval it is certified to hold
  for every member. Where the members may disagree it refuses, names the
  decision and carries its margin, so that a narrower parameter box can
  settle it. A decision that only chose a faster lane takes the general
  lane.
- **Values** (knot positions, weights, control points) are the scalar's,
  and may be intervals. Each enters as what it is. A constant of the
  form or of an imported file comes in through `from_f64`, and π as
  `T::pi()`. What the model determines is computed in the scalar. A
  *proposal*, such as the fitted image of an edge in a spline wall's
  chart, is `f64` until its certificate admits it, once
  (`crates/geom-core/README.md`, DL5.2).
- **A fit's structure is chosen by the `f64` pipeline**, and its
  certificate evaluates against that structure at any scalar. So the
  interval lane proves what the `f64` lane chose. A refinement made
  inside a certificate chooses nothing. Its weights are no longer exact
  `f64`s, so it is held as homogeneous enclosures `(w·P, w)`, and the
  same is true of any knot algebra that a construction runs in
  intervals.
- **No structure decision breaks at a value that documents sit on.** An
  arc is cut into quarter turns, and a quarter turn is where drawings
  stop. So one piece may reach `(π/2)(1 + 1/16)`, and a sweep of `k·π/2`
  is `k` pieces for every member of its family. The 1/16 is today's
  constant: anything under 1/3 does this for a full turn, it is exact in
  binary, and it keeps a piece's middle control point well conditioned.
- **No predicate that decides topology reads a knot count, a span or a
  fitted coefficient**, except through a named and certified margin,
  because a refit would change it. The table of names depends only on
  the recipe and its verdicts.

### Tangency

**C7 — A tangency is read one order further down than a crossing.**
Where two surfaces cross, their angle locates the curve. How safely it
does so, its *margin*, is that angle. Where they touch, the angle is
zero, so it locates nothing. What locates the curve is that the angle
*grows* on each side of it, at the rate `κ_rel`, the difference of the
two surfaces' curvatures across the curve. So `κ_rel` is the margin.

`EdgeDescription::TangentIntersection` is certified by (`tangent.rs`):

- the two surfaces being within ε of each other along the shared normal;
- the witness being within ε of each surface;
- the normals being parallel, to the angle that ε makes at the lever
  `1/κ_rel`;
- `κ_rel` being clear of zero.

Between the samples, C2's bounds and tube do the same work: the least
sampled `|κ_rel|`, less the most that `κ_rel` can change from one sample
to the next, has to be clear of zero (`tangent_span_bounds`; the bound
for a circle is derived below).

Each surface's curvature across the curve is read in that surface's own
tangent plane, along `n × τ` with `n` its own normal and `τ` the curve's
tangent. Where the surfaces touch the two directions are one. Beside a
touch each reading is still a normal curvature of its surface, so it has
a rate that can be bounded, and the two surfaces' order does not matter.

**Readings of different equations are never added together**, because
each is a defect of its own equation and not a distance to the curve.
Two are added only where both move one reading, as the two surfaces'
distances both move the gap between them.

**A tie at first order is decided at second order, by one reading.** Two
curves or sheets that leave along one tangent part by `(κ₁ − κ₂)·l²/2`.
Every reader decides on that (`parting`), under its own name. The
boolean and the split read a vertex's sectors through the same functions
(`topo::bound_side`, `topo::star`). A decided parting puts an edge on
that side of a face, and one within the zero band means that it lies in
the face. Where no bend can be certified, or the parting is between the
zero band and the band where it escalates, the first order's tie stands.
A poisoned reading refuses.

**How two faces meet along an edge is a fact of the whole edge.** The
*contact class* is a crease of one sign, or a tangency. One reader
decides it, over the whole edge, and every user of the class asks that
reader.

- **Stations can refute a class and never establish one.** Two stations
  decided to opposite sides refute both classes, so the edge refuses
  (`MixedDihedral`) and names the two. A smooth station beside a creased one
  refutes the tangency and not the crease, which may be smooth along a
  part of the edge (below). Two that agree say nothing of the
  stretch between them.
- **A crease is an open condition**, so a bound can carry it. The sine
  of the dihedral is clear of zero at a point, and a bound on how far
  the normals and the tangent can turn carries that across a stretch.
- **Each face is compared with the edge, and never with the other face's
  copy of it.** The edge is one curve by topology ([intrinsic.absolute]),
  and each face holds it within ε, at the edge's own parameter (C2). How
  the faces meet is the angle between the directions in which they leave
  the edge, seen along the edge's own tangent. A copy that strays from
  the edge within ε leaves a gap and no angle, so it is not read as one,
  and whether two stored copies agree decides nothing. Every reading of
  the class reads this angle, a station's too. *Not yet*: a face's copy
  of a spline edge is certified only in the edge's own knots and weights,
  so a face that writes the edge in others has no image to be read along
  (`work/embedsmooth/a-spline-edges-copy-in-other-knots-or-weights-is-refused-by-its-image-certificate.md`).
  *Not yet*: a face whose image of the edge is no iso line of its chart is
  read by its own normal
  (`work/embedsmooth/a-face-whose-image-of-the-edge-is-no-iso-line-is-read-by-its-own-normal.md`).
  *Not yet*: a line or a spline edge whose face stores no certified image
  of it has its class from the stations and the turn bound alone, so a
  smooth join there goes unread
  (`work/embedsmooth/a-face-that-stores-no-image-of-the-edge-has-its-smooth-join-unread.md`).
  *Not yet*: the turn
  bound, the last of the methods below, carries the sign of the stored
  charts' normals between the stations
  (`work/embedsmooth/the-turn-bound-carries-the-stored-charts-normals-not-the-angle-about-the-edge.md`).
- **A tangency is a closed condition**, so no bound on a rate can carry
  it from a point. It is proved only by a bound that holds that angle
  within the band over the whole edge. *Not yet*: along a curve that was
  found numerically there is no method for the bound, and the edge goes
  unread
  (`work/embedsmooth/a-tangency-along-a-found-curve-has-no-method-and-goes-unread.md`).
- **A crease's sign is a claim about distance, not about every point.**
  Along the edge the faces part past the band on the crease's side, and
  nowhere do they lean the other way by more than ε. So the class is read
  from two lengths of the whole edge: the most that the faces part on the
  convex side, and the most on the concave side. One past the band and
  the other within ε is a crease; both within ε is a tangency; both past
  the band is a change of sign; anything else is undecided. A stretch
  where the faces close, or lean against the crease by less than ε,
  contradicts nothing, since the band does not tell the two sides apart
  there ([tolerance.epsilon]). Where on the edge it lies, at an end or
  between them, how long it lasts, and at what order the faces leave it
  are read by nothing. Each length is a fact of the edge and not of the
  pieces it is read in, so a knot, a finer cut, or a member of a box
  bounds it more or less tightly and moves neither.
  *Not yet*: a stretch short of the band between the ends still leaves the
  class unread, and one beside an end is read by its order
  (`work/embedsmooth/a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease.md`).
  *Not yet*: the angle is levered over the faces' whole reach, so a wall
  that bends back within the band can read as a crease
  (`work/restfront/a-curved-wall-whose-first-row-strays-by-less-than-eps-reads-a-crease.md`).
- **An edge's ends are its vertices, and not part of it.** What of the
  edge is decided to lie within ε of an end, measured along the edge from
  that end, is the vertex's: a wall's breakpoint there cuts off nothing
  that is read, and a lean that lasts no farther than that counts neither
  for the crease nor against it.
- **The class does not say that the faces part.** Where they lie flat (the
  outward normals agree) nothing is in doubt: they run on to opposite
  sides. Where they are folded (the normals oppose, one face over the
  other) and close, whether they part is the wedge's question
  (`crates/topo/README.md`, "How the wedge at an edge is read"), and at a
  vertex the tied vertex's ([topology.tiers]), and no crease's sign answers
  either. *Not yet*: check 4 does not read the thickness between folded
  faces, so it takes a folded edge that comes short of the band only where
  that stretch runs from an end and the faces are decided to open steadily
  from it, and refuses any other
  (`work/restfront/check-4-refuses-a-fold-that-thins-into-the-band-between-an-edges-ends.md`).
- **Two sides that are smooth on one stretch and folded on another are not
  one edge.** A tangency says that the faces' tangent planes agree, and not
  which way each face leaves the edge, so a face that turns over inside the
  edge touches its neighbour on both sides of the place. Whether the faces go
  on across the edge or lie folded back is therefore read over the whole
  edge, as the class is, and the stations' reading of it is taken only where
  that agrees. Today's means, beside a row of a spline chart: each chart's
  normal about the edge is bounded off zero on every piece, halving where it is
  not, and then the two
  compared (`contact::sides_along`), and an edge where they turn refuses
  (`MixedStations::Fold`). At an end where a chart comes to a point, the
  order that its normal vanishes to is divided out, and a turn that shows then
  is one only where the normal itself shows it, past the band. *Not yet*: some
  edges end unread, and check 4 lets those stand, folded or not. Today they are
  an edge whose chart is past the reader's degree along it (14 where the edge is
  a line, 7 where it is a spline), one beside a curved analytic face or a face
  whose row it is not, one with a place that the reader cannot match between the
  faces' charts, one whose folds are too narrow or too many for the reader's work
  (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`), and one
  whose wall touches it, or clears it by up to some 100 ε, other than at
  an end, or comes to it at an end to an order past the second or not cleanly
  (`work/sectarms/an-honest-flush-edge-ends-unread-where-its-wall-all-but-touches-zero.md`).
- **A crease changes sign at a vertex, and only where the faces lie
  flat.** The sine of the dihedral is also zero where they fold back on
  each other, and it changes sign without a tangency where one face has
  no normal (a *pinch*). Past a fold the faces pass through each other,
  and a pinch is where flat turns to fold, so both refuse. The three are
  told apart before the edge is cut, since each piece is by itself a crease
  that closes toward its end. Once it is cut, the vertex tells them: tier 3
  reads the faces there in the same way (`crates/topo/README.md`, "How the
  wedge at an edge is read"). One operation cuts, for whichever door gives the edge
  its description. It returns the pieces in order and the vertex between
  them, which is what names them. A crease that goes flat and returns to
  its own side has not changed, and has no vertex there. Today's means:
  the reading is `WedgeWalk::changes`, on a row of a spline chart against
  another row or a plane, and the cut is `topo`'s `part_at_changes`,
  which the loft calls. *Not yet:* any other door, and an edge between
  two analytic faces
  (`work/loftmatch/only-a-lofts-edges-end-where-their-faces-turn.md`).
- **The method is chosen by the geometry**, and never by the class that
  the stations suggest. The methods are today's means: a trigonometric
  polynomial along a line or conic, a polynomial per knot span along a
  spline carrier, a polynomial between breakpoints along a row of spline
  charts (an iso line, or an arc rim in the half-angle of its circle), and
  the turn bound for any crease these do not decide (`contact`,
  `ssi::row_crossing`, `edge_wedge`'s `WedgeWalk`). A spline carrier is a fit,
  on its faces within its tolerance and not by construction, so along one
  only a crease is read and never a tangency. Two planes, and one surface
  on both sides of the edge, are the exceptions: they touch the same
  wherever the fit runs. No form is written along a spiric or a periodic
  spline, and one thing is read there: one smooth sheet on both sides of the
  edge touches itself (`contact_held`'s `one_sheet`). A surface that passes a
  point twice, or has a point with no normal, is no such sheet: a cone, a
  spindle or a spline wall, whose two sides may be two sheets that cross.
  A span is read only once the edge is decided to run along it and each
  spline chart to leave it, past the band; a sine that is exactly zero
  is then conceded as it stands.

**A fitted face's contact is read from what the face describes.** A fit
is within ε of the surface that it stands for, and says nothing exact of
that surface's normal. So a tangency that the described surface has by
construction can never be proved from the fit, and stations on the fit
would answer with its error. Where a fitted face's description makes one
of its edges the contact with a named surface, what that says of the
class is read there: a rolling ball's band touches its supports. A
chamfer's is never read as a touch. That it crosses, and which way it
turns, is proved over the whole edge as for any crease, since a chamfer's
chord can go through its support's tangent plane on the way along, and the
edge there turns from a ridge to a valley. Where that is not proved, the
class is undecided, and a verb that needs the class refuses. *Not yet*:

- a wide chamfer that turns one way is not always proved to
  (`work/canal/a-chamfers-edge-that-turns-one-way-is-not-always-proved.md`);
- tier 3 says nothing of a body with an edge left undecided so
  (`work/canal/a-chamfers-edge-that-turns-from-ridge-to-valley-stands-in-silence.md`).

What a description says is held to these rules:

- It holds while the face across the edge lies on the surface that the
  description names. Everywhere else the edge is read as any other.
- A tangency that is stated and joins the faces smoothly is smooth
  whatever is known of its bend. Where the faces fold back on each other
  the bend tells a slit from a cusp, and one that is not decided leaves
  the class undecided, which tier 3 reports. A bend that reads no number
  decides neither. It is a claim about the whole edge, so where the
  support's own bend changes along it, as inside a cone, that is bounded
  over the edge and never read at a point.
- The edge keeps no record of it.
- An operation that changes the named surface restates the description and
  certifies the fit again, or refuses.

The edge says only which support of which band it runs along
(`BandRow`), and `DescribedContact` is the one test of whether the face
across still lies there: the same stored numbers, whatever holds them
(`geom::Surface::same_values`). So the same plane in another frame, or
with `−0.0` for `0.0`, is another surface to it, and the edge is
measured. The stations still read which way the two materials lie. Every
door that changes a face's surface asks which bands beside the face name
the old one (`Body::bands_on`), whatever the edge between is stored as.
A glue restates those bands on the kept record and refuses where one
does not certify there. The other doors restate none and refuse, naming
the blend (`BandUnrestated`; `BlendSupport` at the offsets and the
draft).
*Not yet*:

- a support that is a spline, a spindle or a stretched quadric refuses at
  the edge's certificate (`UnservedSupport`), since no band is fitted
  against one
  (`work/canal/a-blend-against-a-spline-or-a-spindle-is-not-fitted.md`);
- a scalar that cannot say that two stored numbers are the same (a dual,
  the symbolic one) reads every such edge as any other
  (`work/canal/a-fitted-band-is-derived-only-at-f64.md`).

#### How far `κ_rel` drifts along a circle

`tangent/drift.rs` bounds `|dκ/dt|` for one surface's curvature `κ` across
a circle, and the drift between two samples is the step times the two
surfaces' sum, `κ_rel` being `κ₁ − σκ₂` with one orientation `σ` for the
whole edge. That `σ` does not turn over between samples is the contact
class's to show (a tangency holds the normals parallel all along the
edge). One bound serves every pose of the circle. This is its argument.

**What it supposes.** Over the whole window `h` of the parameter that is
being certified, the circle stands within ε of the surface, ε the band's
zero threshold. That is C2's limb 2 of the circle against that surface,
over the same window in the same parameter. Limb 2 bounds a distance and
reads neither `κ_rel` nor this bound, so nothing here is circular. The
edge certificate and the contact table each decide it themselves for both
surfaces, and answer a tangency only where it holds. The second-order walk
(`WalkSpan`) reads an edge, or a rim, that its two faces already hold within
ε.

**Setup.** The circle has radius `c`, unit axis `m`, and in-plane unit
vectors `û` and `v̂`. Write `e(t) = û cos t + v̂ sin t` and `τ = e′`. The surface is
turned about the unit axis `a` through `o`. From `o` the circle's point is
`w = w₀ + c·e`, at height `z` along `a` and distance `ρ` from it, and its
velocity has size `c`. Split that velocity three ways: `Θ` round the
axis, `Φ` along the profile, and `s′` along the surface's normal, `s` being
the signed distance to the surface. So `c² = Θ² + Φ² + s′²`. The surfaces'
implicit forms have the parallel offsets for level sets, so off the
surface by `s` every curvature below is that of the parallel surface
through the point.

**The rate.** The principal directions are the profile's, with curvature
`κ_φ`, and the parallel's, with `κ_θ`. The direction `n × τ` is square to
the velocity's part in the tangent plane, so Euler's formula gives, with
`V² = Θ² + Φ² = c² − s′²`,

    κ  = (κ_φ Θ² + κ_θ Φ²) / V²
    κ′ = κ_φ′ Θ²/V² + κ_θ′ Φ²/V² + (κ_φ − κ_θ)·(2ΘΦ/V²)·(Θ′Φ − ΘΦ′)/V²

This is exact: how the surface's Hessian changes from point to point is in
`κ_φ′` and `κ_θ′`. Along a parallel `Φ` is zero, along a meridian `Θ` is, so
the last term vanishes at both. No pose is recognised for that: each factor
is bounded from the pose, and is zero there and small beside it.

**The factors.** For a fixed vector `x`, `x·e` and `x·τ` are at most
`amp(x) = √((x·û)² + (x·v̂)²)`. With `w₀⊥` the part of `w₀` square to `a`,
and because `|û⊥|² + |v̂⊥|² = 2 − amp(a)²`:

- `Z = c·amp(a)` bounds `z′ = c a·τ` and `z″ = −c a·e`.
- `P = c·amp(w₀⊥)`. The product `ρρ′ = w⊥·w′⊥` is a first harmonic of size
  at most `P` and a second of at most `Z²/2`, so `|ρρ′| ≤ P + Z²/2` and
  `|(ρρ′)′| ≤ P + Z²`.
- `G = c·amp(a × w₀)`. The product `ρΘ = a·(w × w′)` is a first harmonic
  of size at most `G` and the constant `c² a·m`, so `|ρΘ| ≤ G + c²|a·m|` and
  `|(ρΘ)′| ≤ G`.
- `ρ² ≥ |w₀⊥|² + c² − 2P − Z²`: the mean of `ρ²` is `|w₀⊥|² + c² − Z²/2`
  and its harmonics are at most `2P` and `Z²/2`.

From these, with `|ρ′| ≤ min(c, |ρρ′|/ρ)` and `|Θ| ≤ min(c, |ρΘ|/ρ)`:

- `M = min(c, √(ρ′² + Z²))` bounds the speed `|(ρ′, z′)|` in the plane of
  the profile, whose two parts are `Φ` and `s′`. So `|Φ| ≤ M` and
  `|Φ s′| ≤ M²/2`.
- `|ρ″| ≤ (|(ρρ′)′| + ρ′²)/ρ` and `|Θ′| ≤ (|(ρΘ)′| + |Θρ′|)/ρ`.
- `Φ` is `(ρ′, z′)` along the profile's tangent, which turns at the rate
  `κ_φΦ`. So `|Φ′| ≤ √(ρ″² + Z²) + κ_φ M²/2`.

**The surfaces.** `r′ = r − ε` is the least radius that a torus's tube has
at the circle, `R` its ring radius, and `α` a cone's half-angle.

| | `κ_φ` | `\|κ_φ − κ_θ\|` | `\|κ_φ′\|` | `\|κ_θ′\|` | `ρ` is at least the floor above, and |
|---|---|---|---|---|---|
| cylinder | 0 | `1/ρ` | 0 | `\|ρ′\|/ρ²` | `r − ε` |
| cone | 0 | `cos α/ρ` | 0 | `cos α·\|ρ′\|/ρ²` | that floor less `ε/cos α` |
| torus | `1/r′` | `R/(r′ρ)` | `M/r′²` | `M·max(R/r′, 1)/ρ²` | `R − r − ε` |

- *The torus.* At the angle `φ` round a tube of radius `q`, `ρ = R + q cos φ`
  and `κ_θ = cos φ/ρ`, so `κ_φ − κ_θ = R/(qρ)`. Differentiating, `Φ` moves
  `κ_θ` at `−R sin φ/(qρ²)` and `s′` at `−cos²φ/ρ²`. The two parts are square
  to each other, so together they move it by at most
  `M·√((R/q)² sin²φ + cos⁴φ)/ρ²`.
- *The cone.* The implicit form changes branch on the plane through the
  apex square to the axis. A point within ε of the cone meets that plane
  only at `ρ ≤ ε/cos α`, and the floor taken off keeps the circle clear of
  it.
- *The plane* has no curvature.
- *The sphere* has `κ = 1/|w|` in every direction, so
  `|κ′| ≤ c·amp(w₀)/|w|³`, with `|w|` at least `√(|w₀|² + c² − 2c·amp(w₀))`
  and `r − ε`.

**`V²` from below.** This is the one place, beside the floors, where the
supposition enters. A distance has a unit gradient, and its Hessian is at
most `κ̂ = max(|κ_φ|, |κ_θ|)`, so `|s″| ≤ N = c²κ̂ + c`. The window holds
`[t, t + δ]` or `[t − δ, t]` for any `δ ≤ h/2`, and `|s| ≤ ε` at both ends of
it, so Taylor gives `|s′| ≤ 2ε/δ + Nδ/2`. The better of `δ = h/2` and
`δ = 2√(ε/N)` gives

    |s′| ≤ max(4ε/h, √(εN)) + √(εN),   V² ≥ c² − s′².

**Where a floor reaches zero** the bound is infinite or no number, and the
tube refuses, typed. That is a circle that may meet the axis or an apex (the
whole circle, even where the edge is an arc of it that does not), a torus
whose tube fills its ring to within ε, and an edge so short (about
`4ε`) that standing within ε says nothing of its direction. The edge
certificate never meets the last: it refuses an arc within the band's `10ε`
as no forward span (`CertCheck::ParamSpan`) before it asks for the tangency.

**How tight it is.** Along the meridian of a pipe's bend (`R = 1`,
`r = 0.25`) the true rate reaches 1.13 a radian and the bound is
`R/(R − r)² = 1.78`. Beside a parallel or a meridian it stays that close.
*Not yet*: along a circle that lies on a torus as neither (a Villarceau
circle) it is 44 times the true rate or more, far more on a thin torus,
since it bounds `Θ` and `Φ` apart where they move together
(`work/tang/a-circle-on-a-torus-that-is-no-line-of-curvature-has-a-loose-drift-bound.md`).
No tangency of two elementary surfaces is lost by that. Two different planes,
cylinders, cones, spheres and ring tori that touch along a whole circle
touch along a line of curvature of both. Surfaces that meet at a constant
angle share their lines of curvature (Joachimsthal); every circle on the
first four kinds is one; and two tori that touched along a Villarceau
circle of each would each have its spine at a constant distance from that
circle along their one normal, where the only planar such curve is the one
torus's own.

**At `f64`** the bound is rounded as every margin is, and is no
enclosure. At `Interval` each amplitude, floor and quotient is an
enclosure, so the drift's upper end is a bound.
`tests/off_coaxial_drift_oracle.rs` holds sampled drifts to it at both.

**A tangency has to be stored as one.** Tier 3 marks every edge that is
definitely tangent (`ContactMark`). Where the tangency determines the
curve (`Tangent`), a conventional description of it is refused,
`TangentNotIntrinsic`. This is asked only of the kinds that the
certificate can prove (`tangent_certificate_lane`), and not beside a
spline face. Where the surfaces leave the curve undetermined
(`SmoothUnderdetermined`), nothing better can be asked for: they agree to
a higher order, or, along a blend's band, no bound on how they part is
known. The normal and the curvature are read from each face's chart
at the edge's pcurve point, so a spline face is classed and marked as an
analytic one is.

What a boolean does with curved contact is in `crates/topo/README.md`.

### Fillets

**C8 — A blend asks all its questions before it builds anything.** Its
validity is six named predicates over the inputs, in a fixed order: the
radius against each support's curvature, clearance to other faces, the
spine's regularity, the smoothness of the chain, the agreement of
convexity, and the corners. Because they read inputs and no
construction, a replay over intervals certifies them for a whole box of
parameters. One part of clearance needs the plan's feet, so it runs
after the sixth, and still before the body is changed. The code is
`crates/sweep/src/blend/`, and `crates/sweep/README.md` has the arms,
the ends and the corners.

**Whether an edge grows into a blend is read over the growth, by
enclosures and never by samples** (`src/growth.rs`). It is asked of any two
supports whose distance has a closed form.

- **The growth is a surface over (station, size), covered by cells.** Each
  cell is a box of stations and sizes over which one Krawczyk step proves
  exactly one centre at the size's distance from both supports. Each
  cell's path runs into the part of the next where that centre is the only
  one, a layer of sizes shares a size with the next, and a closed edge's
  last cell runs into its first. So the edge is carried to one path, once
  round. The smallest sizes start at the edge itself, where the centre is
  the edge's own point.
- **A stop is proved, too**, by a singular point of the surface of centres
  equally far from both supports, joined to one that the growth reached.
  The argument is on the module's page. A ball of the size asked for may
  still rest on both supports elsewhere, and that says nothing of this
  edge.
- **An open edge is read between its two ends**, each carried along the
  growth. What lies past them decides nothing.
- **A stop says what is proved** (`Stop`): a size that the edge grows to,
  and one that it does not grow past. It is where the growth stops only
  where the two agree (`Stop::is_first`).
- **A flat's feet have no such branch to follow.** Square to the edge each
  support shows a curve, and the foot is where that curve leaves the circle
  of the setback about the edge. The growth stops where the curve reaches
  no farther, and where the two feet meet.
- **What is neither proved nor refuted says so**, with the size it is
  proved to. *Not yet*: a stop along a whole circle at once
  (`work/canal/a-ball-caught-along-a-whole-circle-is-undecided.md`), and
  two walls far from square to each other
  (`work/canal/a-slanted-holes-growth-is-mostly-undecided.md`).

The answer, `Growth`, can only be made by that proof. It carries the
branch (`sections`) and the region swept (`region`, for a fillet) for
whoever builds or clears the band.

**What a blend does to the body's other features is boolean semantics.**
A convex band's result is `S − R` and a concave one's is `S ∪ F`. The
region `R` or `F` is the material between the band and the faces it
rests on, closed at the band's ends. It is read from those surfaces and
those ends, and never from the features nearby. Every case then follows
as it does for a boolean's tool:

- a feature wholly inside `R` goes with it;
- a protrusion or an island wholly inside `F` is absorbed, and the
  island's voids are filled;
- a hole whose mouth is wholly under `F` is sealed, so that a
  through-hole becomes blind, and a blind hole becomes a void;
- a feature that crosses the band is cut by it.

*Not yet*: most of these
(`work/band/a-concave-fill-and-a-whole-shell-inside-a-bands-region.md`).
The carve takes a feature wholly inside where it joins the body only
through the band's end faces or the strips beside a straight band
(`crates/sweep/README.md`, predicate 2). The rest refuse, typed, as
pairs that a boolean does not serve do, and the advice is to blend
before cutting the feature. The blend is surgery in place and not a
boolean against a body for the region, because that body would have a
cusp along both its long edges.

**A fillet of constant radius is the envelope of equal spheres**, whose
centres run along its *spine*. About a line that is a cylinder, and about
a circle a torus. A cone belongs to a varying radius. About any other
spine it is an approximating surface (O2), which describes the blend: its
supports, the side of each that it rests on, and its radius. The spine is
not stored, since those determine it. *Not yet*: a band whose edge ends
is not carved
(`work/canal/a-fillet-along-a-general-edge-that-ends-is-not-carved.md`). A
fillet's trimlines are stored as `TangentIntersection`, since that is
what they are, and a fitted band's as its row (C7).

### Arithmetic substrate and the BVH

**C9 — Certification uses only arithmetic that rounds correctly.** Those
are `±`, `×`, `÷`, whole powers and `√`. Nothing it needs is
transcendental: a residual is a polynomial in the stored data, de Boor's
algorithm is ring arithmetic, and hull bounds are facts about convexity.
So certification arithmetic itself never relies on a library's sine.

- **A cone stores its opening as its slope `k = tan α`**
  (`geom::ConeSlope`), so its form is `ρ² − k²h²`, and the one irrational
  in reading it in metres is `√(1 + k²)`: `cos α = 1/√(1 + k²)` and
  `sin α = k/√(1 + k²)`. A producer states the ratio it has. An angle
  comes in through one conversion and goes out through one, for a file or
  a person that states or wants one.
- **It runs on `geom_core::Interval`**, the same type as the evaluation
  scalar. It is always compiled, and no build has a copyleft dependency.
- **A bracket that may not certify still has ordinary endpoints.** So the
  read of its ends answers the refusal: `Bounds::ends` gives the ends of
  a value that certifies and nothing otherwise, and the certification
  doors refuse the bracket whatever its endpoints say. The one read that
  does not ask (`unasked_ends`) carries its reason at each use.
- **Certification code cannot reach evaluation's operations by
  mistake.** The doors are the `Certification` trait's, sealed to
  `Interval`. A file that imports it has no `Real` in its production
  code, so a value typed `Interval` there reaches neither the weaker
  test for poison nor a transcendental.
  `scripts/gates/certification-doors.sh` holds this. Code generic over a
  lane's scalar is evaluation, and still can. A value crosses from an
  evaluation lane through one function, `Interval::from_certified`,
  which carries its verdict along.
- Such code reads ends through `Bounds::ends`, and asks for admission
  through `CertifiedEnclosure`.

**C10 — The box tree may only drop pairs that cannot meet.** Then every
result is still decided by an exact predicate, and the tree changes only
the time taken (D9). Its boxes contain their entities by proof: in
closed form for an analytic surface, and from the control net for a
spline. It is built in arena order, with every tie broken and no hashing
(`crates/bvh`). The boolean's edges against faces, the separation of
placed parts, the census at rest, clearance, and picking in the viewport
use it. A sketch's validation drops a pair of segments by their boxes alone,
without the tree (`curve_pair::SpanRegion`), and there a dropped pair can be
one that the reader would have left open: it is clear, and the sketch
validates. *Not yet*: the intersection search (C3;
`work/ssi/the-intersection-search-does-not-use-the-box-tree.md`).

### NURBS scope

**C11 — The NURBS toolkit has what the kernel's own curves need.**

- **Knot vectors are clamped, or periodic.** The one periodic form is a
  closed loop fitted through a section. It has no start, so it is a kind
  of carrier with a period, as a circle is. An edge on it is the loop
  and a span, read through a clamped view of that span. Nothing else
  needs an unclamped knot vector, so there are none.
- **Weights are strictly positive**, checked where a net is made. Every
  hull bound rests on this.
- **Evaluation is de Boor's algorithm in a fixed order**, at any scalar.
- It inserts, refines and removes knots, raises degrees, projects points
  with a certified residual, and fits: interpolation, skinning by
  columns, and the bounded approximation loop.
- **A loft's surface is defined by its sections, and a sweep's by its
  section and its motion.** A NURBS that holds that surface exactly *is*
  the wall and approximates nothing, so it owes no residual. Only what is
  derived from it carries a certificate. A wall whose exact form the
  kernel does not have, or cannot read, is an `Approx` of the surface so
  defined (`crates/sweep/README.md`, "What a loft's wall is" and
  `[sweep.frame]`). A wall that has a kind of its own is
  stored as that kind (DESIGN [surfaces]), which the verb that builds it
  reads off its own inputs, by a margin. *Not yet*: a loft stores every
  wall as a NURBS, a flat one
  (`work/sectarms/a-lofts-flat-wall-is-stored-as-a-spline.md`) and a
  cylinder or a cone
  (`work/sectarms/a-lofts-cylinder-or-cone-wall-is-stored-as-a-spline.md`)
  included.
- By decision there is no surface fitting to scattered data, no
  reduction of degree, and no boolean in the chart beyond trim loops.

### The seams the curved work touched

**C12 — Where curved geometry meets the rest of the kernel.** The
numbers are cited from code.

1. **Booleans and splits** take faces through C5's table. A curved case
   that is not built refuses by its own arm, so building one retires one
   refusal and never all of them.
2. **Sectors** at a vertex are classified to second order (C7).
3. **Splitting an edge** divides its interval and keeps its carrier
   (`EdgeCurve::split_specs`): both pieces hold the one statement of the
   curve (`StatedCurve`). So do the chords cut from one reading of a
   section, whichever way each runs. A plane split chooses once what it cuts
   a wall in, over every face on it that the plane crosses, and each face
   takes its part (`[one-way.region]`). The choice is read from the crossing
   vertex of least key, a fact of the body and the same over a box. It is no
   fact of the shape: inside the band, another vertex can leave open what this
   one decides. The join of two edges asks whether they
   hold one statement. That is no measurement, so a box joins them where its
   witness does (`src/stated_curve.rs` says which doors keep the statement).
   A spline can pass one point twice, so there it also reads that the two
   meet on the curve at one place. Two edges stated apart are walked onto
   each other at every scalar, equal numbers or not.
   *Not yet*: a section is read again by the Boolean for each chord
   (`work/boxfinish/a-boolean-reads-a-plane-pairs-section-once-for-each-chord.md`),
   each arc of an open conic is a spline of its own
   (`work/leafrecord/two-arcs-of-one-open-conic-are-two-splines.md`), and
   some doors move each edge's curve by itself
   (`work/leafrecord/an-offset-and-a-blend-state-one-curve-once-for-each-edge.md`).
   Two edges so made are walked, which a wide box can leave undecided.
   *Not yet*: before the split joins, two readers still read a wall over one
   face's own reach, for a germ at a cone's apex and for the angle that a
   section leaves a vertex at, so near the band they can differ from the
   wall's choice
   (`work/leafrecord/a-split-reads-a-walls-section-over-one-face-for-an-apex-germ-and-a-sections-angle.md`).
   *Not yet*: a plane that runs nearly along the rulings of a cylinder or a
   cone is refused where neither kind of section can be held to the band. Off
   the rulings by more than the band over the wall, it cuts no rulings, and
   the conic that it does cut is held about a centre so far off that its own
   rounding is past the band. The row has the leans
   (`work/nearcopy/a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused.md`).
4. **Contact** between bodies is in `crates/topo/README.md`.
5. **Merging faces** joins runs on one surface by the same ladder, on a
   margined verdict. A curved run that closes its chart's
   whole period refuses.
6. **Meshing** draws a curved face in its chart, from its loops' stored
   pcurves, with a proved chord bound: in closed form on an analytic
   chart, and from the control net on a spline one
   (`crates/mesh/README.md`). A fitted image meshes on a spline chart,
   and refuses on any other.
7. **Mass properties** are proved enclosures ([tolerance.measure]). A
   face whose flux has a closed form is read by it, and the rest by
   certified quadrature, whose rules use C9's operations alone. The
   caller states the question and the budget. Refinement stops when the
   question is answered, when it stops paying, or when the budget is
   spent. It then returns the narrowest enclosure reached and the reason
   it stopped. It is never an uncertified quadrature, and never refuses
   for being wide. *Not yet*: a rational pcurve, which refuses
   `QuadratureUnsupported`.
   A face past its closed chart's seam is integrated over the chart's net
   repeated over the laps that its boundary touches. The seam's row there
   is the hull of the two rows that close, so the gap between them is in
   the enclosure, and so is the rounding of a knot moved a lap on.
   *Not yet*: a wall with unequal weights whose knots do not move a lap
   exactly, or whose seam's two rows differ in weight, which refuses
   `QuadratureUnsupported`
   (`work/quad/a-rational-wall-whose-knots-round-a-lap-on-has-no-volume-across-its-seam.md`).
   *Not yet*: a rational wall whose degrees and spans ask more than about
   ten seconds of work, which refuses `WallCostly`
   (`work/quad/a-rational-wall-past-ten-seconds-of-work-refuses-for-its-cost.md`).
   A boundary over more than sixteen laps refuses too, as no face's.
8. **Linear algebra** is the kernel's own, with a fixed order of
   elimination (`geom-core/src/linalg`), since the result has to repeat
   (D9).
9. **curvo** was read for prior art, and has no intersection of surfaces
   to use (`docs/CURVO-AUDIT.md`; DESIGN Q5).

**Which side of its loop a sphere's face lies on.** A loop on a sphere
bounds two regions, so the loop alone does not say which is the face.
The kernel fixes it by the poles. A pole is a singular point of the
chart, and tier 3 requires a singular point in a face to be a vertex of
it. So a face holds no pole inside, and lies on the side of its loop
without one. From this:

- **The face's sense bit is checked against that side** wherever a pole
  lies off the loop, by the one reading that tier 3 and every later
  reader ask (DESIGN `[topology.operators]`). A contradiction refuses. A pole that is a vertex of the face, at the tip
  of a spur that bounds nothing, counts as held by the face.
- **A face whose loop has a pole on each side is refused** by tier 3,
  since whichever side it took would hold one. A loop whose poles are
  both within the band of it says nothing, and its face is measured by
  its bit alone.
- **A loop through both poles says nothing by itself**, so its side is
  read from its neighbours on the sphere. The faces joined across shared
  edges form a *region*, and a pole inside the region tells the side.
- **A region has to be claimed exactly once.** The members' areas, less
  the area that the region's boundary claims, are a whole number of
  spheres. That number is zero where the region is claimed once, and
  tier 3 refuses any other. It counts every region of two faces or more,
  whatever its own boundary says, and the measurement refuses the same
  regions by itself. A region of circles is counted by its loops' turning,
  and any other, as where a rod is drilled across the seam, by its faces'
  areas, as a torus's is. A gap between the faces whose mean width is in the
  band leaves that count undecided, whichever way the bits are, and the body
  is refused, as the same gap inside one face is. *Not yet* told from its
  turned twin: a sound body with such a gap, as a ball in two lunes with a
  thin slot across their seam
  (`work/scalar/a-slot-in-the-band-across-a-seam-is-refused-since-the-count-cannot-tell-its-bits.md`).
- **A face with holes** reads its side from the sign of its own area.

The reading of a pole within the band, and the arithmetic of the count,
are with the code (`topo/src/props/curved.rs`, `chart_singularity.rs`).

**No loop of a torus's face says its side.** A ring torus is closed both
ways and has no singular point, so whatever its loops, the rest of the
torus is as good a face as the one that they bound, and the sense bit alone
says which it is. The exception is a loop that runs a seam, one edge both
ways at images a whole turn apart: both sides of that edge are inside the
loop, so the rest of the torus does not have it. From this:

- **The face's area and flux are read by its bit**, up to whole tori,
  in the closed form and by quadrature alike.
- **A torus face is not refused for a side that its loops do not say.** One
  whose bit makes it the rest round a loop that runs a seam is refused as
  inside-out: a band, or the torus less a disc, whose seams cut it open.
  *Not yet* reported: a face too thin for its area to say how much of the
  torus it claims, which the count below leaves out
  (`work/scalar/a-torus-face-too-thin-to-have-a-side-has-its-bit-held-by-its-edges-alone.md`).
- **A face that is all of its torus less discs is a face like any other.**
  *Not yet* finished: its bit alone tells it from the patch inside its
  loops, and where that bit is wrong nothing yet sees the face run through
  the rest of its body, so tier 3 refuses such a face of arcs by name, as a
  limit (`ValidationError::TorusFaceOutsideItsLoops`,
  `work/scalar/a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate.md`).
  A band between two rims is not one, on either side of them. Nor is the
  torus less a disc where its loop runs the seams too: it is inside that
  loop, and is read.
- **A region has to be claimed exactly once**, by the sphere's rule: the
  members' areas, less the area that the region's boundary claims, are a
  whole number of tori, and tier 3 and the measurement refuse any number
  but zero. *Not yet* across two regions of one surface that share no edge
  (`work/scalar/two-regions-of-one-surface-that-share-no-edge-are-not-counted-together.md`).
  *Not yet* told: two faces that close the torus across a rim that only touches
  it are claimed once whichever way their bits are, so they are refused, right
  or turned
  (`work/scalar/two-torus-faces-that-close-across-a-touching-rim-are-refused.md`).

The arithmetic of the count is with the code
(`src/props/quad/rotational/region_cover.rs`).

### A face's measure, read at the face `[geom-brep.face-anchored]`

**A face's measure is read from the face alone** (DESIGN
[tolerance.epsilon]). A plane's origin may be stored a kilometre from
the face, and says nothing about it. If the origin entered the sum, its
rounding would be a kilometre's. So:

- a datum that the surface could have stored elsewhere is never read,
  such as where on its axis a cylinder's origin stands;
- one that is part of the surface, such as a sphere's centre or a cone's
  apex, enters only as the shape of the surface at the face;
- a quantity that is far away enters only through a difference, taken
  without rounding at that distance.

What is read is the face's surface record, each edge's carrier over its
span, and each vertex's one stored point.

- **`[geom-brep.face-anchored.anchor]` One anchor.**
  `props::face_anchor` gives the point that a face is measured from,
  from its vertex points alone. The `lever` is the least corner of their
  box, and is read with no arithmetic. So a face on grid points reads
  its vector area exactly. `at` is their mean, kept as the corner and an
  offset, so no reading rounds it as a far coordinate. Neither depends
  on the order of the loops, so a face reads the same however an
  operation wrote it. Every reader of a measure takes this anchor, at
  every scalar. A plane's takes the `lever` alone, since its strip is
  exact and its reading depends on no point.
- **`[geom-brep.face-anchored.closed]` A loop is closed through its
  vertices.** An edge contributes its carrier over its span, and a
  straight segment joins each end of the span to its vertex's stored
  point. The faces that meet at the vertex share those segments, in
  opposite senses. So over a closed shell the vector areas sum to zero
  exactly, and the volume depends on no anchor. A new vertex on an edge
  changes nothing, since the pieces of the carrier join up again.
- **`[geom-brep.face-anchored.shape]` A face's flux is its position and
  its shape.** About a point `c` it is `(a − c)·A⃗ + S(a)`: `a` is the
  anchor, `A⃗` the vector area, and `S(a) = ∫ (x − a)·n dA`. The shape
  `S` is three terms. One is minus the anchor's offset from the
  surface times the face's projected area. One is for curvature:
  zero for a plane, and of one sign over a face. The third is the
  strip's flux about the anchor (`.strip`), zero where the boundary lies
  on the surface. Only the offset depends
  on where the datum stands, so it is computed from the stored data
  without rounding there (`geom_core::exact`). Its rounding is therefore
  never irreducible. A kind that does not yet read it so is a defect
  with a tracker row, and never a pad ([verdicts]). An area, too, is
  read over the face, and never divided by something that vanishes as
  the face flattens. *Not yet*: an oblique cut of a needle cone near
  its apex (`work/nearpoint/a-needles-oblique-cut-reads-its-area-over-the-half-angles-sine.md`), and
  the offset of a spheroid's anchor, which is read of points carried to its
  sphere and rounds at the radius
  (`work/nearpoint/a-small-face-of-a-spheroid-rounds-its-offset-at-the-radius.md`).
  Nor is a spheroid's area read narrowly over a box of radii: what encloses
  it is right and wide
  (`work/nearpoint/a-spheroids-area-over-a-box-is-wide.md`).
- **`[geom-brep.face-anchored.plane]` A plane's term is its boundary's
  flux, read through its record.** Its curvature term is zero. A face
  can stand slightly off its record, as one does that a union glued onto
  another's plane, and its offset and its strip (`.strip`) account for
  that. The interval lane
  encloses the same flux about the same anchor. Check 7 decides on that
  enclosure at a scalar that rounds, and on its own sum at a scalar
  whose sums are already enclosures.
- **`[geom-brep.face-anchored.strip]` A face is its surface out to the
  feet of its boundary, and the strip that joins the two.** A stored
  boundary, read as `.closed` reads it, may stand off the face's surface
  by up to the band. Its *feet* are the surface's nearest points to it,
  and its *strip* is the ruled surface of the segments from each foot to
  its boundary point. A face's flux and vector area are those of the
  surface inside the feet together with the strip; its area is the
  surface's inside the feet alone. So a measure depends on the face's
  records and on nothing else: not on the anchor, on where a vertex
  stands along an edge, or on the form that reads it. Over a closed
  shell the faces and their strips close, and the volume is what they
  enclose, which is the solid the stored surfaces bound to the square of
  the stand-off. Every form of every kind, at every scalar, reads this
  one real, and an enclosure holds it, never a hull of two readings.
  *Current means*: the strip's term is `∮ h·(x − a)·(n × dx)`, with `h`
  the boundary's signed stand-off from the surface, exact for a plane,
  and elsewhere with a remainder of the order of `h²` times the
  boundary's length, which an enclosure bounds as a truncation and not
  as a pad. A form may carry the boundary to the surface other than by
  its feet if it reads the strip of its own carrying and that carrying
  is never more oblique than 45° to the normal: the two then differ only
  at second order. *Not yet*: the cylinder
  (`work/nearpoint/a-cylinder-face-off-its-surface-reads-no-strip.md`), the
  cone (`work/nearpoint/a-cone-face-off-its-surface-reads-its-slant-without-a-strip.md`),
  the torus (`work/nearpoint/a-torus-face-off-its-surface-reads-each-loop-without-a-strip.md`)
  and the sphere, and so a spheroid, whose face is read on its sphere
  (`work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`).
  A spheroid's enclosures hold this real all the same: they are widened
  by the most that the strip can move it (`props/curved/spheroid/carried.rs`).
- **`[geom-brep.face-anchored.datum]` Coincidence moves the datum to the
  face.** Two records of one cylinder can have origins far apart on the
  axis. `extent::anchored_at` slides a datum, along the freedom that its
  kind forgets, to the place nearest a given point. The surface does not
  move. Only a coincidence needs this, since a measure reads no datum at
  a lever.

Two tests guard this: `topo`'s
`sliding_every_record_along_its_symmetry_moves_no_reading`, and
`sweep`'s `one_body_reads_alike_in_both_orders`.

## Offsets and shell (OFFSET-DESIGN O1–O6)

The *offset* of a surface `S` by a distance `d` is `S(u,v) + d·n(u,v)`,
with `n` the unit normal of the chart. A positive `d` is along the
stored normal, whatever the face's `sense` bit says. *Shelling* makes a
solid thin-walled: its boundary is offset inward by the wall's
thickness, and the hollow is left closed, or opened through chosen
faces.

**O1 — An analytic surface's offset is the same kind with other
numbers.** A plane's origin moves by `d`, a cylinder's, a sphere's and a
torus's radius grows by `d`, and a cone's apex slides along its axis by
`−d/sin α` (`offset_surface`).

- **Where nothing of the kind is left, the door refuses before it makes
  anything.** A radius must stay positive (`RadiusFloor`), and a torus a
  ring (`TorusRing`). They are read on the number that would be stored.
  An offset past the point of collapse is refused, never returned as a
  surface that crosses itself.
- **A cone always has an offset**, since none of its numbers
  degenerates. Whether the *face* reaches the moved apex is asked by the
  one who holds the face (`ReplaceFaceRead::ApexWindow`), and so is which way
  "outward" turns the distance on a cone's other nappe
  (`offset_nappe::face_nappe`).
- **A NURBS refuses** `NotClosedUnderOffset`, and goes to O2.

*Not yet*: offsets that are trimmed, or whose distance is solved for
(`work/shell/an-offset-cannot-be-trimmed-or-solved-for-its-distance.md`),
the offset of a spindle torus
(`work/shell/an-outward-ring-offset-past-the-spine-could-mint-a-spindle-sheet.md`),
the offset of a spheroid
(`work/ovoid/a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face.md`),
and the offset of an elliptic cylinder
(`work/lathe/an-elliptic-cylinder-face-has-no-offset-blend-or-distance.md`).

**O2 — A spline's offset is fitted, and says what it approximates.**
Making the normal a unit vector takes a square root, so the offset of a
NURBS is not a NURBS. The kernel does what it does for an edge (C2): it
stores the intent, which is the base and the distance, beside a fit
(`Surface::Approx`, `geom/src/surfaces/approx.rs`).

- **The certificate is on the face's slot** and not in the surface,
  because it is a fact that a body holds about a face. The slot's cases
  are private. So no face can have an approximating surface without a
  certificate that some door derived or carried (`topo`'s
  `SurfaceSlot`).
- **The surface stores no tolerance.** Each run that derives the
  certificate again uses its own ε (D4).
- **The base is a NURBS by type**, since an analytic one has an exact
  offset (O1). It is owned and not a key, because surfaces travel
  without an arena.
- **A question about geometry reads the fit.** Certifying at rest reads
  the description (O5). Anything that asks for the *kind* gets a kind of
  its own, and the closed enum makes every such place answer.

**The band of a blend along a general spine is described the same way**
(`SurfaceDescription::Blend`, C8): by its two supports, the side of each,
one length, whether a ball or a chamfer makes it, and a point of the
spine that says which branch is meant. Its supports are surfaces of any
kind, since the definition names none, and which kinds have a fit is the
fit's to say (O3).

**A screw's wall is stored the same way** (`crates/sweep/README.md`
`[sweep.screw]`): it describes the screw and the curve that it moves.
Its certificate bounds one span of the turn and shows the others
congruent, and what is asked of the wall is read off its flat section
(`geom::surfaces::screw_fit`). A stage that reads one the general way is
reported (`geom::surfaces::screw`). A plane square to the axis meets the
wall in one row of its chart, which is known from the plane's height and
proved from its own control points, with nothing marched. A cylinder about
the axis meets it in a column wherever the section's distance from the axis
passes the radius, and the column is one point of the section moved by the
screw (`src/screw_stand.rs`, `src/ssi/known_line.rs`).

**O3 — The fit is certified as an edge's carrier is, over a surface.**
What is claimed is that at every `(u, v)` the fit is within ε of the
true offset.

- **Two meters come first**, since a fit needs something to approach
  (`offset_meters.rs`). The base's normal must exist everywhere
  (`offset_normal_floor`), which does not depend on `d` and so is not
  measured against it. And `|d|` must be short of the radius of
  curvature on the side that folds (`offset_curvature_headroom`). Both
  are conservative. They may refuse a good patch, and never pass a bad
  one.
- **The fit** interpolates a grid at the base's own parameters, and
  refines where the bound is worst until every cell certifies, or the
  crate's stop rule refuses (`offset_fit.rs`). The refusal names what
  stopped it, and the best bound reached.
- **The certificate** has a sampled residual, which only steers, and a
  proved bound over the whole patch. With it goes a proof that the fit
  is on the right side: one at `−d` would pass a test of distance alone.
- **A rational base needs no special case.** It is fitted and certified
  by the same route.

*Not yet*: thinning the fit's knots afterwards
(`work/encl/an-offset-fit-keeps-every-knot-it-refined-to.md`).

**A blend's band is fitted and certified on the same terms**
(`src/blend_fit.rs`). The fit goes through the band's own sections, and
where the band closes it is made as a periodic spline, so it joins
smoothly by construction. The certificate reads the supports and the
stored fit alone. It finds the spine again, and proves that the fit is
within ε of the band and the band of the fit, that each boundary row is
within ε of the curve where the band meets its support, that the fit goes
once along the band, and that it is the branch described. The argument is
in `src/blend_fit/certificate.rs`. That the blend exists is asked before
anything is fitted (C8), and is not part of this claim.

*Not yet*: a support that is a spline, a spindle or a stretched quadric
(`work/canal/a-blend-against-a-spline-or-a-spindle-is-not-fitted.md`).

**O4 — A shell is a boolean by definition, and is not run as one.**
`shell(B, t) = B − offset_inward(B, t)`. An open shell of zero thickness
cannot be represented (D1), and nothing here needs one. The offset lies
inside the body by construction, so the machinery that finds crossings
never runs.

*Closed* (`topo::shell`). Every face moves inward together, and each
edge and corner is found again where the moved surfaces meet. The result
goes in as a void, through the one door that every cavity is made by.
That door does not work out containment. It is handed the margins by
which each face's offset was short of collapsing.

- **Every boundary thickens**, the outer one inward and each void
  outward. This is one signed distance, since a void's faces also point
  away from the material. So a body with `k` voids becomes `k + 1` thin
  solids, and each of the operand's shells keeps its key.
- **Each solid is shelled as its own.** The faces of two solids are
  never read against each other.

*Opened* (`shell_open`). **An opened shell is the walls of the faces that
are kept, and its author says how a wall ends beside an opened face.** The
geometry does not settle it. No one way of ending a wall gives a level rim,
keeps a leaning wall's full thickness to its end, and changes steadily as an
edge becomes smooth. So the way is part of what the author means
(`[intent.stored]`). The document stores it with the opened faces, and no
door of the kernel has a default for it (`[intrinsic.no-guess]`).

**A wall lies between a kept face and the same face moved in by `t`.**
Between two kept faces it is found as in the closed shell. **Every wall that
reaches an opened face has its own end there, and an end stops no wall but its
own**, whether or not the two faces share an edge. A *mode* says how it ends.
Today there are four:

- **Flat**: its inner side is the moved face, as far as the opened one, which
  has not moved. Every rim lies in the opened face.
- **Square to the opening**: the inner side ends square to the opened face. It
  is the moved face as far as the opened one, or goes straight out, along the
  opened face's normals, from where the moved face lies `t` below the opened
  one, whichever leaves the narrower rim. Every rim lies in the opened face here
  too. The two agree where a wall stands upright, and the rim narrows steadily
  to nothing as a wall comes to run smoothly into the opening, so nothing jumps.
  A wall that leans in over the opening is thinner than `t` over its last `t`.
- **Square to the wall**: straight in from the edge that the two faces share,
  along the kept face's own normals, or where the moved face meets the opened
  one if that comes first. The wall is `t` thick up to its end. The rim is flat
  where the walls stand upright or the mouth widens, and square to its wall
  where the mouth narrows or runs smoothly into it. At 90° the two are one
  surface, so nothing jumps there.
- **Mitred**: on the strip from the edge to where the moved face meets the
  opened one moved in as well. That is the closed shell less the opened faces' share of it, and between
  flat faces each end lies halfway between the two. The walls of two
  separate sets of faces of one body fit together with no gap and no
  overlap.

**A mode that has no such end for a wall refuses, and names one that has.** None borrows another's end. Flat has none where the two faces run
smoothly together, or where the wall does not reach the opened face. Square to
the wall has none where a wall reaches the opened face behind a kept one that is
narrower than itself, as behind a small chamfer or round, since it has no edge
there to end straight in from. Mitred has none where there is no closed hollow.

The result never leaves `B`. An edge between two opened faces bounds no
wall, and is gone from it. Two walls join as their faces do. At a convex
edge each runs on into the other, and both are kept. At a re-entrant one
each is carried on, its end included, until it meets the other. Where two ends
square to their walls stand at different heights, the step between them is part
of a wall's inner side, and so no new kind of face.

**One routine makes a set of faces thick**, with the mode as its argument,
and shell is its caller. Any other operation that thickens faces calls the
same one. The result is as closed as any body. What opens is the shape, and
not the topology.

The mode and the faces are one value (`topo::Opening`), which no opening is
without and no closed shell has.

*Not yet*: every end but the flat one
(`work/shell/a-wall-does-not-end-square-to-the-opening.md`,
`work/shell/a-wall-does-not-end-square-at-an-opening.md`,
`work/shell/a-shell-has-no-mitred-rim.md`). `OpeningMode::Square` is square to
the wall. It and the mitred mode can be written, and refuse by name before any
geometry is read (`ModeNotBuilt`). Square to the opening cannot be written.
Where flat has no one place to end, the refusal says so (`NoFlatEnd`), and
that a square end would have one where that is so. A flat wall that rises from the
opened face's edge ends in that face's surface too, facing down into the
cavity. An opening of several faces that share an edge refuses
(`work/shell/shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue.md`),
and so do one on a curved surface where a hole's outline runs into an outer
boundary
(`work/shell/an-opening-on-a-curved-face-refuses-where-its-rims-outlines-cross.md`),
and a wall that goes all the way round between two flanges, or beside one
(`work/shell/a-flanged-tube-does-not-open-at-its-narrow-wall.md`).
At first the end square to the wall will refuse along an edge that is neither
straight nor a circle, and where two curved walls that lean differently meet at
the rim. The end square to the opening will refuse where the wall uses up a
face, as it does a round narrower than itself
(`work/shell/a-face-that-the-wall-uses-up-refuses-the-whole-shell.md`); along
an edge where the wall changes from leaning in to leaning out, as at a tube cut
on a slant; beside two opened faces that share an edge; and on a curved opened
face along an edge that neither runs along that face nor turns with it.

*What refuses.* A wall past a face's reach (O1), a cavity that turns
inside out, a moved face two of whose edges meet away from a corner
(`MovedEdgesMeet`), or with an edge that meets itself
(`MovedEdgeMeetsItself`), or where whether they do is not decided
(`MovedEdgesUnread`, `MovedEdgeItselfUnread`, `Escalated`),
two parallel planar walls with less than `2t` of material between
them, or a wall no
further than `t` from the opened face it stands opposite
(`WallClearance`), two at an angle that would cross (`OffsetsCross`),
and a cavity that crosses itself (`CavityCrosses`). And beside an opened face,
walls that leave none of the opening (`OpeningFilled`), and two walls of which
one's outside just touches the other's inside, since something there is exactly
`t` away (`OpeningTouched`).

- *Not yet*: whether the cavity crosses itself is asked in the interval
  lanes, and at `f64` only of a body that holds two flat walls closer
  than `2t` with air between them, as a narrow slot's sides are. In any
  other, at `f64`, **two curved walls closer than `2t` make a body that
  crosses itself and passes tier 3**, with a wrong volume. The engine cannot yet
  certify enough valid shells at `f64`
  (`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`).
- A moved face's boundary is read edge against edge: each edge that the
  move wrote, against every other edge of its two faces, in one loop or
  two and on any carrier. Two that meet anywhere but at a corner they
  share refuse, and so do two that are not read to an answer. Every door
  that offsets a solid's faces asks it of the body it made
  (`topo/src/edges_apart.rs`), and so does a draft. Two flat walls are
  then read against each other along the line their planes share, which
  is exact only for a face whose boundary does not cross itself. So an
  edge that the move wrote is read against itself too, as a spline edge
  can cross itself and meet no other: on a face that a plane carries, by
  the reading that tier 3 makes of it (`topo/src/loop_crossing.rs`).
  *Not yet*: on any other face, a flat one on a spline surface among them,
  such an edge is not read, and **the shell and the offset serve it
  crossed** (`work/shell/an-edge-that-crosses-itself-is-served-off-a-plane.md`).

*Crossing curved walls.* The edge between two analytic walls whose section
has no closed form follows the marched section of the moved pair, off the
section value's one carry: the component shown nearest the old edge, read at
three points of it, run as the edge ran about the two surfaces. Points that
name different components, or two equally near, refuse. A corner where another
wall crosses an edge stays at a crossing of its own sense, into that wall or
out of it. A loop's arc between two corners is told by the order of the corners
round the loop, and, where only two are known, by where the walls face as they
did at the old arcs' middles. Two walls whose
rulings share no direction meet in a bounded section, and it is read whole, so
no loop of it is cut (`pair_section::whole_section_ball`). Where that does not
serve, or there is no such bound, the section is read near the edge. It is read
there first where the whole is many times as long as the body, as between two
walls a little out of parallel. That order is one of work alone: a move that
refuses so is made again with every section read whole first, and no refusal
rests on the shorter reading. The arc is held inside the region its section was read over, and
read again over a wider one where it leaves the first. An edge on a loop that was
read only in part, with an end that is not on that part, refuses and says so.
A corner on that pair alone lands on their moved section, and at its node
where the walls are tangent there. The march runs at `f64` alone, and another scalar refuses by
name (`NurbsLaneUnsupported`). *Not yet*: a corner of three curved walls
(`work/shell/a-corner-of-three-curved-walls-does-not-shell.md`).

*Cuts of a round wall.* A seam, or a ruling that parts two faces of one
wall, keeps its own angle on the moved wall: the author's cut is neither
turned nor moved aside. The loops it runs between do not keep theirs, so an
inset can carry a cut past another's corner on a loop, off a loop, or into a
hole. The body is moved as it stands, and a cut comes off only where that
move refuses on it: where a corner of it has no place on the moved walls, or
passes another, the face between them left no width among these; where it runs
into another edge of its face; or where it is off its own wall. The cuts on its
line then come off, those of every line found before them too, the rest of
the wall moves, and all of them are laid again between the loops the moved
wall has. Where taking a cut off leaves a corner between two arcs that do not
join, the cut that passes it comes off in its place. The face has the parts
it had. An edge of the result can be a part of an edge of the operand, or
several of them in one, and the door returns which (`MovedCells`); a move
that took no cut off returns the identity, and every reader reads the map
(`topo/src/cuts.rs`, `topo/src/moved_cells.rs`).
Where the moved wall has other faces (one is used up, or in two, or two are
one), the door returns what the move first refused on, and a cut that the band
cannot tell from a touch refuses as undecided. *Not yet*: a cut that touches a
moved loop and does not cross it, away from a corner, which refuses
(`work/shell/a-cut-that-touches-a-moved-hole-away-from-a-corner-refuses.md`);
a face that is used up, parted or joined to another beside a cut
(`work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md`);
a cone's cut that leaves the edge of a flat beside it, a hyperbola in two arcs
that do not join
(`work/shell/a-cones-seam-that-crosses-a-flats-edge-leaves-a-hyperbola-in-two-that-does-not-join.md`);
and two cuts that pass each other between arcs that a file states on splines
of their own, where neither cut leaves arcs that join
(`work/honejoin/two-arcs-that-a-file-states-on-splines-of-their-own-do-not-join.md`).

*Fitted walls.* The edge between a fit and a plane, a spline or another
fit is their section, on the branch through the old edge's middle (C3).
Where the fit's own boundary moves with its neighbour, the edge is that
row of the new fit. A section that leaves the fit's window refuses. *Not
yet*: a fit beside a curved analytic face (`NeighborPairUnroutable`,
`work/shell/a-spline-wall-beside-a-curved-analytic-wall-does-not-offset.md`),
two fits that are tangent along their edge, and a concave crease between
two fits, which no test measures. `topo/src/offset_together.rs` has the
cases.

**O5 — A certificate is read only for what it proves.** It is a fact
about exact data, its *support*, and it never claims more than was
proved. One that the kernel derived in this process is read where it is
shown to hold of what is asked. Where nothing shows that, a certificate
is derived again, by the routine that first made it
(`OffsetFitLane::recertify`). None is read from outside the process: a
document stores its recipe, and an import derives its own. This is the
rule for faces and for edges alike. A scalar with no fitting lane
refuses `ApproxLaneUnsupported`.

What shows it is an argument about the stored numbers, written where the
code decides it, and never that two supports are near each other. Today's
means are such as these:

- **The same support, bit for bit** (`LocusCertificate::covers`; for how an
  edge's two faces meet, `ContactCertificate::covers`): every number
  stored, a frame's second axis and a loop's openings among them. The sign
  of a zero in a second axis is no difference: it says which way a
  placement was written.
- **A piece of the span** that a curve was proved over: what holds at
  every point of a curve holds at every point of a piece of it. So a
  proof may stand where proving the piece alone would stop at a limit of
  the kernel. What is about the piece's own ends or size is asked of the
  piece.
- **A plane and its reverse, on a spline wall**: the two frames are one
  set of points, and nothing that such a proof holds has a sign of the
  normal.
- **The plane as it is stated, where a search read it a rounding off**:
  the shift is added to the distances, and the tube is read again of the
  stated plane (`LocusCertificate::naming`).

- *Not yet*: an edge between a cone and another analytic surface does not
  read the proof its curve was found with
  (`work/sect/a-marched-sections-edge-on-a-cone-is-proved-again.md`). It
  is proved again.

**O6 — The area of a spline or fitted wall is as tight as a fixed grid
makes it.** The enclosure is sound, and no tolerance drives its width.
This is by decision (Ev): a tighter one is built when a caller needs it
(`work/quad/purchasable-area-tightness-valve.md`).

## Edge descriptions

DESIGN [edges] has the rules: an edge stores what its curve *is*, and
every concrete curve is a cache that is certified against that. This
section is why they hold, and how the crate keeps them. The type is
`EdgeDescription` (`src/description.rs`).

**Why not store the curves themselves?** A surface is a map from `(u,
v)` to space. A face is a region of `(u, v)`, so each of its edges is
also a curve there, the *pcurve*. Trimming, meshing and marching all
need it. An edge between two faces then has three curves, which agree
only roughly. Kernels that treat the three as equals spend their lives
reconciling them. Here one description has the authority, and the three
are derived from it.

**Which curve of the two surfaces is it?** The description's *selector*
says, and it depends on whether the curve is known in advance.

- **Structural**: a closed form, such as a line in two planes, the line
  where a plane meets a cylinder, the circle where two coaxial surfaces
  meet, or a row of a swept wall. It is stated by its image in each
  chart, and no angle is read to choose it. A construction that knows
  the curve states it. An import finds the same closed form from the
  same surfaces, so a native body and its imported copy agree. The row along which a blend's band meets
  its support is one, named by the band and the support's place in its
  description (C7). *Not yet*: an import finds no such row.
- **A witness**: a point on the branch, where the curve has to be found
  numerically. It is admitted only where a margin shows that the
  surfaces determine the curve there. The margin is taken across the
  curve, and never along it.

A curve that belongs to one surface's chart is a `Chart` curve: a seam,
a row, or a split whose two faces are on one surface. One form covers
them all, since nothing but the chart defines any of them.

**Which way does a straight edge run?** From its first vertex to its
second, so a reader takes the chord between them. Over a parameter box the
chord's direction is as wide as the box over the edge's length, though every
member's edge may run the same way, and two edges of one line that end at
different vertices need not read as parallel. Where the edge is the crossing
of two planes, their normals' cross product says which way it runs too, and
it stands still where the planes do. So the chord's direction is read off both, and is as
tight as the tighter of the two (`line_through`; `topo::straight_edge` holds
the planes' side). Neither is chosen over the other, no carrier is built from
it, and at a point scalar the line is the chord alone.

*Not yet*: three readers still take the stored line
(`work/leafrecord/three-readers-take-a-straight-edges-stored-line-beside-its-course.md`).

**The margin of a crossing is the angle** between the normals. Where
they are independent, the implicit function theorem makes the section
one smooth curve there. A branch may end at a *node*, where another
branch crosses it. There the two surfaces touch, or one of them is a
cone at its apex (C5). The margin then holds on the open edge, which is
where it is sampled.

**A tangency is well conditioned, once it is asked the right question.**
Two touching surfaces are within ε of each other over a wide strip, so
their distance places the curve badly. But the angle between their
normals grows in proportion to the distance from the curve, so asking
for equal normals places it well. The rate is `κ_rel` (C7). A contact of
order `k` works the same way, with its margin at order `k + 1`. Vertices
do too: a vertex is where three surfaces meet, or a curve's end, near a
witness.

**The witness is the carrier's middle point**, exactly, and
certification checks it (`WitnessMidpoint`). If any point of the curve
would do, a witness could be on the branch and still stand for the wrong
arc of a closed curve. Every operation computes it in the order that
certification does. What freedom is left, a whole turn on a circle,
cannot be seen in the geometry.

**At rest, a witness has to certify what it reads** (the
*prefer-intrinsic* rule). A curve where the surfaces definitely cross is
an `Intersection` (else `TransverseNotIntrinsic`). One where they
definitely touch, and the touch determines it, is a
`TangentIntersection` (else `TangentNotIntrinsic`), unless it states a row
that both charts share, which is known in advance. This says nothing of
an edge on one surface, nor of one in the band. Beside a spline face the
angle is read (C7), but no selector is asked for, and the edge keeps the
description that its builder gave it.

## Parameterization conventions

The `geom` crate's docs are the authority (`curves`, `surfaces`). In
short:

- **A curve is the whole curve**, and an edge is a span of it. The
  construction states the span, from the quantity that defines it: a
  length, an angle, a distance. The vertices then check it. The curve at
  each end of the span has to be the vertex there, and the span has to
  run forward, be more than nothing, and be at most one period. Only
  where two computed points are all there is does their distance define
  the span.
- **Every surface of revolution measures its angle in one frame.** The
  axis is `+a₃`, angle zero is at `u_ref`, and `v_ref = axis × u_ref`.
  So in a revolved body `u = 0` is the half-plane of the profile. A
  sphere's `v` is latitude. A cone's is the length along its side, and
  its apex is a true singularity, with no normal, and is never sampled.
- **A normal is `∂u × ∂v`** and does not mean outward. The topology has
  the side.
- **A seam belongs to a face and not to a surface.** It is a *wrap
  edge*: both its sides bound one face, whose chart closes across it. It
  stands where the construction cut the wall, at a vertex of the
  profile, and is read from the edge's curve through the chart.
- **A wall has the cuts that its author made, and the kernel adds
  none.** A circle drawn as one piece sweeps to one wall with one wrap
  edge. A circle drawn as `k` arcs sweeps to `k` walls, all on one
  surface.
