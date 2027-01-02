# Reading the sides at a touch

`crates/topo/README.md` says when a touch is read for its sides (C2,
tier 3′). This page proves the readings. A *link* is every face of a
solid through a point `p`, each as its sector of directions. The
question is whether those sheets bound one material.

Throughout, `l` is the *arm*, the length that a sign is read over in
metres. `z` is the band's zero, and `K·z` its escalation.

## A planar face at the point

A planar face is read by its *piece*: the part of it that `p` sees, a fan
through every vertex of the face and out to its boundary (`face_piece`).
Its points are the face's own, so a crossing read at them is confirmed
where the faces are.

A piece says more than a touch needs, and can leave a clear touch in band.
Building it places every other edge of the face about `p`: a point a band
or two off the centre of a square sees two opposite corners along one line,
as nearly as it can tell. And its rays run no farther than a corner near
`p`, over which little reads clear.

Where the pieces leave a touch in band, it is read again with every planar
face as its *whole sector* (`cleared_fan`): all of the face about `p`, or
what lies between the edges that hold `p`. `Faces::in_turn` is that order,
for one solid and for two. Within the distance to its nearest other edge the
sector is the face itself. That distance is its *radius*, and the least of
the link's radii is its ball.

An edge that holds `p` is read both ways for its whole length, however near
one of its ends `p` is, since a ray of a few ε reads nothing. So a sector's
rays run past the radius, where the face may have stopped, and its two
verdicts stand on different grounds:

- **A crossing is one only inside the ball**, where it is read again with
  every point drawn in, past the band. Past the ball the faces may have
  ended, so the only overlap sure to be there is the one inside it, and that
  can be within the band. Where two sheets run on across one ray, that ray
  lies on both planes at any distance, so what is read in the ball is that
  one sheet passes from one side of the other's plane to the other
  (`rest::passes_in_ball`).
- **A rest needs no such reading, because the rays never stop short of the
  ball.** Everything read is a plane or a ray through `p`, so a sign read far
  out is the sign near by, and what reads as zero far out is nearer to zero
  near by. It does not go the other way: rays drawn in to a face's own ends
  would call a wall that leans into another by a few ε at its far corner a
  rest (`a_wall_rest_off_by_a_band_width_never_rests`).

What the faces do beyond the ball is no part of this touch: it is another
touch, or a pierce, with its own site. An edge that does not hold `p` and is
not clear of it by more than the band leaves the face no such radius, and the
touch keeps the cause that the pieces gave.

Two crossed edges of two solids that these readings leave in band are read over
their whole faces: a face's plane with one solid's faces behind it and the
other's in front, to within the zero band, parts them
(`census::parted_by_a_wall`). It says that two solids rest, and never that they
cross.

**An edge's wedge is not always its solid's material at a point.** Along the
edge it is. At one point the solid can touch itself, and the wedge of one edge
then holds the empty side of its other cells: a tunnel whose ridge touches a
groove's floor line from below has a ridge whose wedge is all but the tunnel,
the groove too. So where two crossed edges of two solids do not rest, both
solids are read again from every cell that holds the point
(`census::cells_at::from_every_cell`): its edges and vertices, and the faces
that have it inside. A cell in band of the point leaves the touch undecided.

An edge that touches a face inside both is read from those two alone. That is
enough while every wall of the two solids at the point is flat, or the face
itself bulges and the other walls are flat. Then the edge's wedge holds its
solid's material as far from the edge as some share of the distance from the
point. The face parts from the edge more slowly than that, with its own material
just under it. So a wedge with a direction to the face's inner side shares
material with it beside the point, whatever hollow comes up to the point. A
curved wall can bend away between the edge and the face, or let the face itself
bend away from it, and the two solids then rest though their two cells cross.
*Not yet*: with the touch on record, a rod or a ball that rests in a round trough
over a hollow's ridge is said to cross the ridge, and a bar in the hollow to
cross the trough
(`work/censusread/a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing.md`).

*Not yet*: where an edge some tens of ε long, or a ledge as narrow, takes part
in any other touch, or in a crossing that no face's plane parts, its rays are
read against faces a metre out, and a sound touch can be left undecided
(`work/censusread/a-touch-by-an-edge-tens-of-eps-long-is-read-a-metre-out-and-left-undecided.md`).

## A face's arcs (`arc`)

A face's boundary passes `p` once or more: at one vertex or at several,
or along an edge that holds `p` inside it. Each pass leaves `p` along one
ray, with the face on its left about the outward normal, and comes back
along another. The face's directions at `p` are *arcs* between those rays.

> From each leaving ray an arc runs counterclockwise about the outward
> normal to the first ray by which any pass comes back, at whichever
> vertex.

`arc::first_back` reads that end, for the faces of a link of real points
(`face_piece`) and for a face held inside two edges (`ends_at_other`). A
tangent cone's face that passes `p` at a corner and again elsewhere is its
arcs too (`census::ends_of_passes`). What
a corner spans between its own two edges is more than the face where
another pass comes between them.

**A ray that comes back along the leaving one is not ordered by its angle.**
Two sides of one edge, and a slit's two edges round its tip, end the arc a
full turn on. A cusp ends it there or at its start, by its bends (below).

*Not yet*: two line edges on one segment are always read as a slit's, a
full turn on. What orders them is the material about their line
(`work/pointlink/two-line-edges-on-one-segment-are-always-read-as-a-slits.md`).

**All of a face's arcs** (`arc::arcs`): one from each leaving ray. Each ray
back ends exactly one, or the site refuses: two arcs that end at one ray
would cover the directions before it twice. A face that holds `p` inside it
has no arc and holds every direction. At a cone's apex the rays are rulings,
taken by their parts square to the axis and turned about it.

## How two arcs meet (`arc::line_on`)

The tangent planes of two faces meet in a line. Where its two rays stand on
an arc follows from the arc's two real ends, by the side of the other plane
that each lies on (`arc::ends_by`):

| The two ends | On the arc |
|---|---|
| On opposite sides | One ray, whatever the arc's width |
| On one side | Neither ray under half a turn, both over it |
| One in the plane | That end's own ray, and the other where the sweep goes past it |
| Both in the plane | Both rays, as its ends; or, where the two ends are one ray, that ray, and the other inside a whole turn |

The width is asked only where the ends do not say. So an arc in band of half
a turn reads wherever its ends lie on opposite sides. The faces meet along a
ray that stands on both arcs.

*Why it holds.* A direction that turns through the plane goes from its
positive side to its negative one along one ray, `m × n`, and back along the
other, half a turn on. So an arc from the positive side to the negative one
passes the first ray once more than the second, and with a width of at most
one turn that is once and never.

**First order only.** Two tangent planes that are one to the band have no
line, and the caller reads that before it asks. An apex has no tangent plane,
and the table does not read it.

**The Boolean's pair search** (`boolean::pinch`) holds each pair of an
operand's vertices to the arcs of a face that passes the point at both: it
keeps a crossing where its ray is on an arc, and a coincidence where the two
faces' arcs overlap, at the vertex that the arc ends at. A kept edge cuts the
dropped face only where it runs inside an arc of it.

*Not yet*:

- a corner that spans more than its face is held to its arcs at first order
  alone, and a plane face not at all against a cone's apex
  (`boolean::pinch`);
- a crossing that runs from an edge at one vertex to an edge at the other is
  refused, `RunBetweenVertices`
  ([row](../../../../work/pointlink/a-run-between-two-vertices-at-one-point-is-refused.md));
- an edge's class beside such a face is read by the whole corner
  (`vtxfac::cone_classes`,
  [row](../../../../work/pointlink/an-edge-beside-a-face-that-no-boolean-divided-is-classed-by-whole-corners.md));
- the check cuts its sectors at every ray of the link, and reads two of the
  pieces at a time (`rest::crosses`).

## First order: the tangent cone (`rest::first_order`)

Blow the point up: `q ↦ p + (q − p)/t`. As `t → 0` the faces tend to
their tangent sectors, bounds and all. So the cone of those sectors
answers for the faces at every small enough scale, if its answer
survives a small change of the planes and rays.

- A strict sign survives.
- A zero is taken only where the faces themselves keep the coincidence:
  a shared edge, two line edges on one line, two circle edges on one
  circle, a line on a cylinder's ruling, or a line edge in a planar
  face's plane.
- A ray on another sector's plane, but outside that sector, is safe,
  since that sheet does not reach it.
- Every other zero is a *tie*, and goes to the second order. Two whole
  tangent planes on one plane refuse.

What is left is a cone whose sectors meet pairwise in a shared ray,
cross along a line inside one or both, lie side by side on one plane, or
meet only at `p`. All of these survive the change.

**A line on a ruling** is read three ways (`rest::on_carrier`), all in the
band: the ray on the wall's tangent plane, the ray against the axis in that
plane, and the edge's vertex along the ray on the wall. The first two hold
the ray, over the face's reach. The vertex holds the edge itself, over its
own length: a vertex near `p` says almost nothing, and one off the wall says
that the line is no ruling. An edge that holds `p` inside it runs both ways,
each ray to its own vertex.

**One material.** Each region between the sheets has a winding number.
The link bounds one material exactly where the numbers take two values,
`n` and `n + 1`, the material being the higher. A third value is a
crossing.

**Two circle edges on one ray** are one circle if their curvature
vectors also agree. A point, a tangent and a curvature vector fix a
circle, so two such arcs differ along the arm only by what those zeros
leave. This holds for no other conic (`rest::kept_bound`).

**Two planar sectors on one plane over a common area** are not a tie.
The solid touches itself over an area, and the link refuses `Degenerate`
(`rest::slit`).

## A spline edge's direction (`star::ground`)

A line edge is its chord, and a conic's tangent is its shape's. A
spline's end slope is neither. Tier 3 certifies that the spline lies
within `ε` of its two faces, and a spline that leaves at an extra slope
`s` and is back on its curve a length `h` on strays `4/27·s·h` at most.
So any slope up to `2.7·ε/h` off is certified with it: over a stretch of
0.6 nm at `ε = 1e-9`, a slope of 4.5.

So the direction is read off the faces. The edge is where they meet, and
its direction is the line that their tangent planes share.

**Whether the faces cross at an angle is decided first.** `n₁ × n₂` vanishes
where the two planes are one, and the bound below divides by its length. So the
planes are read apart at the edge's own extent, against the band. Two that read
as one are read one order down ("Two faces tangent at the point"), and two that
are not decided either way give no direction.

**The error.** Let `n₁`, `n₂` be the two unit normals at the vertex `p`,
`c = n₁ × n₂` with `|c| = sin θ`, and `r = r₁ + r₂` the measured distances
of `p` off the two faces. Let `κ` be the sum of the most that the two
normals turn per metre in a ball `B` about `p`. Where `κB ≤ sin θ/4`, the
map `x ↦ (d₁(x), d₂(x), c·x/|c|)`, `dᵢ` being the distance off face `i`, is
one to one on the ball, since its derivative stays within half of its
least stretch, `sin θ/√2`. So:

- the faces meet in the ball along one strand at most, and it passes
  within `ρ = 2√2·r/sin θ` of `p`;
- the strand's direction there is within `2κρ/sin θ` of `c/|c|`, as each
  normal has turned by at most its part of `κρ`;
- so it is within `κρ` of the plane that each face has at `p` (its `lean`).

That is `κ·r/sin² θ` up to a constant, and not `κ·r/sin θ`: a point off two
faces that meet at a small angle stands far from their edge.

**A spline face** has no implicit form, so its three numbers are read off its
chart `S` (`ground::Sheet::on_chart`):

- *its normal*, at the edge's own image `P(t)` on the chart, which names the
  sheet that the edge is on. Tier 3 holds `S(P(t))` within `ε` of the edge at one
  parameter;
- *how far `p` stands off it*, measured as `|S(P(t)) − p|`, which is no less
  than its distance;
- *`κ`*, off the chart's certified arm (`geom_brep::ValueLanes::chart_arm`): a
  length `a` such that the bounds on the curvature of all of the chart's cells
  within `a` of `p` are at most `1/a`. So the normals of the sheet and of its
  parallels turn by at most `1/(a − B)` per metre within a ball `B < a`, as an
  analytic face's do with its least radius.

The normal is read up to `rᵢ` off the foot of `p`, and the bound holds that too,
since the strand passes nearer than `ρ`. The stretch `D` below is at least `4ρ`
and `B = 2D`, so `κB ≤ sin θ/4` leaves `κρ ≤ sin θ/32`. Within `ρ` of `p` the
map's derivative then moves by at most `√2/32` of its least stretch
`sin θ/√2`, and Newton's step from `p`, at most `√2·r/sin θ = ρ/2` long, ends
within `(ρ/2)/(1 − √2/32) < 0.53ρ` of the strand's point. And
`rᵢ ≤ r = ρ·sin θ/(2√2) < 0.36ρ`. So from where the normal is read to the strand
is less than `ρ`, over which `κρ` was charged. Where the chart ends at the edge,
as a loft's wall does, the sheet is continued past it with no more curvature. A
chart whose cells bound no curvature at `p` (a pole, or a crease along the cell
that holds `p`) gives no direction. *Not yet* the direction read on the edge's
own side of a crease
([row](../../../../work/censusread/a-spline-edge-at-a-corner-on-a-crease-has-no-direction.md)).
The arm is read over the chart's whole reach, or as much of it as no crease lies
within.

Where a chart closes and the edge's image runs past its seam, the image is named
in the net's domain (`geom_brep::named_in_domain`), here and for a row below: the
net's extension is no part of the face.

**An edge that is a row of its faces' nets** (`ground::row_way`,
`ground::one_row`). Where the edge's image on a chart is a row of it, one
parameter held and the other at a steady rate, the face ends at that row. The
row is a curve of the chart's own net, and no fit to it: its slope is the
chart's derivative along it, which is the face's as its place is. The image is
what tier 3 certifies on the edge's own parameter, so the row's point at `t` is
the edge's. The spline that the edge stores is not asked for its slope here
either.

- *A row of both*, as where two walls of a loft or of a sweep meet
  (`geom_brep::SharedRow`, whether the walls cross or touch along it): each face
  ends at its own row, so the direction is the rows', and its error is what the
  two part by, measured. The certificate of a shared row holds each row to the
  edge's spline within `ε` and says nothing of their slopes, so two that part by
  more than the band's zero over the edge's extent are not read as one, and the
  faces are read as above.
- *A row of one*, where the two tangent planes read as one: the other face runs
  on in that plane from where this one ends, so the edge is the row, off by what
  the row leaves the two planes by. Where the planes cross, the line that they
  share is read.
- *A row that turns a corner at the point*, at a value where the chart along it
  is only continuous, has two slopes there and says neither.
- *A row at the seam* of a chart that closes along it has the slope of each end
  of the net on the side that the edge lies on. An edge that ends at the seam has
  one of the two. One that passes it has both, and what they part by is charged as
  what two rows part by is: a chart may close in its place alone, as a tube of a
  teardrop's section does, and there the row turns a corner and says no way.

No arm of the chart is asked for where two rows say the direction, so such an
edge has one at a pole or on a crease that the row runs along too.

**Which way.** The spline is asked only for a place. Let `q` be its point a
stretch on, `D` a bound on its length from `p` to `q`, and `B = 2D`. The
points of the strand nearest `p` and `q` stand apart along `c` as `p` and `q`
do, to within `ρ(p) + ρ(q)`, and the strand turns by less than a right
angle between them. So a decided sign of `(q − p)·c` is the way that the
edge runs. The stretch is halved until the ball satisfies the bound. An
edge that is no longer than its ends stand off its faces satisfies it
nowhere, and is not read.

**One home, and every reader reads it.** The two faces are the surfaces that
the edge is described as the meeting of, so a copy of the edge in a body half
cut reads as the edge does. At a vertex the direction and its error are the
departure's (`star::Departure`), which tier 3′, the corners of the Boolean and
the splitter, and the fate cut all take. The error is a drift of the edge's
reach (`EdgeReach::drifting`), so a corner's arm charges it to every sign it
decides, a Zero too, and a bound's side of a face charges it alike
(`BoundSupport::drift`). A reader with a sign of its own beside the inside of an
edge takes `ground::course`, which gives a direction only where its error moves
no such sign past the band's zero. So no side that these decide turns on what
the error leaves open. A direction that is not decided refuses,
`EdgeDirectionUnread` in the Boolean and the splitter, but at a corner of theirs
whose edge is too short (below). *Not charged*: the order
of germs round a vertex, and which side of a bound's wall is the bound's left,
which take the direction alone.

**An edge too short for its two faces to tell its direction**
(`Unsaid::Short`). Over its extent `L` two planes `θ` apart part by `L·sin θ`,
which is read against the band. So an edge up to about `Kε/sin θ` long has no
direction, `K` the band's ratio: ten bands long between two faces at a right
angle, where a corner's arm refuses a line too, and a thousand between two at
0.01 rad, where it does not. Nor has one that is no longer than its ends stand
off its faces. What each reader does there:

- *Tier 3′* leaves the touch open (`CurvedUnread::EdgeDirection`): a slope that
  nothing bounds passes no body.
- *A corner's sectors and the fate cut*, in the Boolean and the splitter, take
  the spline's own slope, as if it had no error (`Departure::of_a_cut`). *Not
  yet* a direction with a bound
  ([row](../../../../work/splitdoor/a-corner-at-a-short-spline-edge-between-nearly-level-faces-refuses.md)).
  They do so for this cause alone: one that is not decided for another refuses.
- *A reader beside the inside of an edge*, and a closed seam's, refuses it or
  leaves it undecided.
- *A corner at a crease of a spline face* takes its direction as unknown. It
  reads a normal where the two sides of the crease agree, and refuses `Crease`
  where they do not.
- *The corners that `validate::side` reads* keep the spline's slope, here and
  wherever else its faces do not decide. *Not yet*
  a refusal
  ([row](../../../../work/restfront/a-pinch-corner-at-a-short-spline-edge-is-read-by-its-fitted-slope.md)).

**Where the faces are of a kind that cannot say**
(`ground::edge_direction`), the edge's own tangent stands, at a corner, at a
point inside the edge and in the wedge of material at it alike, with no error.
There are three such kinds, of the edges that are not rows of both faces: both
sides lie on one surface; the edge is described as one along which the two are
tangent, or as one that they do not determine (`TangentIntersection`,
`OnPair`); and one has no tangent plane at `p`, a cone's apex. *Not yet* an
error for the three
([row](../../../../work/censusread/three-kinds-of-edge-keep-a-splines-fitted-slope-with-no-error.md)).
Where the faces are of a kind that can say and the reading does not decide, the
edge has no direction (`CurvedUnread::EdgeDirection`).

**Two faces tangent at the point** (`ground::along_tangency`). Over the common
plane, of normal `m`, the second face stands past the first by
`g(x) = r + τ·x + Δ(x, x)/2 + O(x³)`: `r` what `p` stands off the two, `τ` the
sine between their planes, `Δ` the difference of their second fundamental
forms. The edge is where `g` is zero. Where `Δ` takes both signs, that is two
curves which cross at `p`, along the two lines on which `Δ` is zero, and the
edge is a half of one of them. So its direction is one of the four half-lines.
`Δ` has to be decided to take both signs: `λ`, the smaller of its two extremes
over the unit directions, makes a gap `λL²/2` over the edge's extent `L` that is
read against the band, less what the planes part by. Where it is not, the edge
has no direction. The edge is then too short for its faces to tell one, or the
faces are tangent all along it (a wall and its tangent plane), and it is neither
described as such an edge nor a row of one, which are read above.

- *The error.* Turning a unit `u` with `Δ(u, u) = 0` by `δ` in the plane moves
  `Δ(u, u)` by `2Λδ`, `Λ = |Δ(u, u⊥)| = √(λ₁|λ₂|)`. So a stretch `L` out the
  edge stands at `δ = (r/L² + τ/L)/Λ` from `u`, and the bound is twice that.
  It is not one angle. Within `√(r/Λ)` of the point the two curves may join
  the other way round, and there no direction is the edge's. That is a scale
  at which every gap is `r`, inside the band. The third order is not bounded,
  as nowhere on this page.
- *The error lies in the plane.* `u` and the edge's true direction both lie in
  it. So the error moves no reading against that plane.
- *Which of the four.* The spline is again asked only for a place. All along
  the way from `p` to its point `q`, `|g|` is within what the spline may stand
  off its two faces. So where `λ|q − p|²/2` is twice that, what `p` stands off,
  what the planes part by and a bound on the cubic term (`(κ₁² + κ₂²)·D³/2`,
  each `κ` over the ball) together, `q` is within the arm of the figure
  `|Δ(x, x)| ≤ λ|x|²/2` about one half-line, and the four arms are apart. The
  stretch is the shortest of the halved ones at which this holds and `q` is
  within an arm, so that the arm is the one the edge leaves by, and not one that
  it bends to. All of them are tried: one between two arms, or too long for the
  cubic term, ends nothing. The half-line is then the zero of `Δ` next to `q − p`.
- *Beside a spline face* the cubic term has no bound: the chart's cells bound
  its curvature and not how fast that changes. So `Δ` is not asked, and an edge
  at which a spline face has one tangent plane with the other, and which is a row
  of neither, has no direction there.

### An edge lies on its faces

An edge that bounds a face is on it because it is that face's edge. No reading
of its direction says more about it, and none may say less. So the ray itself
holds this (`Dir`, `EdgeWay`), and the first order, the pairing of sheets and
the comparison of windings all read the ray:

- **It is held to its face's plane.** A bound with an error is projected onto
  the plane of the sector that it bounds (`Dir::held_to`). It moves by no more
  than its error, since the true direction is within `lean` of that plane. What
  is left of the error is a disc in that plane and a ball of radius `lean`.
- **It names its edge, and the way it leaves the point.** Two rays that name
  one are one ray: they turn by nothing, and neither is off the other. Each
  is off the truth by the same error, so the error is not charged between them.
- **It is on a sector that it bounds.** Its side of that sector's plane is zero.

**Why this passes nothing that crosses.** Each of the three is a zero, which
says that a sheet holds its own bound. It is taken between a sheet and its
own edge only, never between two sheets, and every body that the kernel
certifies has it: the certificate puts the edge within `ε` of its two faces.
Two sheets that share an edge may still cross, and what tells that is read as
before:

- *on two planes*, they cross along the planes' line. The other bound of each
  is read against the other's plane, and the windings between them are
  counted, with the shared ray in neither
  (`tangent_rows::two_sheets_that_share_an_edge_and_cross_never_rest`);
- *on one plane*, they are a pair, and cross only where the gap between them
  changes sign over the wedge. That is `b₁`'s to say ("Lenses and lunes"). It
  has to be decided past what both ends' errors could move it by.

**What the error does to a reading.** Each reading of a direction is a
distance at an arm `l`, and the error moves it by at most `e·l`
(`Reading::drift`): `e` is the whole error between two rays, and against a plane
at an angle `ψ` to the ray's own it is `sin ψ` of the disc, with the ball. A ray
drawn from others carries theirs, weighted as they are. The planes have an error
too: the one a face has at `p` stands up to `κρ` off the one it has on the edge,
the `lean` of its two bounds. A ray read against a sector's plane is charged for
it (`Dir::tilt`), and so is the gap between two sheets. An edge between two
faces tangent at `p` gives no such bound. A sign is taken only where it holds with the distance
moved by that, and so is a zero, since the coincidence it claims is
the true edge's. A reading that the error could change is undecided. So a
verdict given is one that the true direction gives too.

**Two edges on one spline** are read by the wedge of material at each
(`census::turned_band`). An error in the edge's direction barely moves that
reading. A sheet is `n × t`, so an error `δ` in `t`, square to it, moves the
sheet along `t`, to first order, and the angle between two sheets about the
edge is that between their faces. Say `t` is off by `δ₁` and `δ₂` in the two
edges, both under `e ≤ 1`. Each of the triple products that the reading is made
of moves by sums of products of two of the four parts of `δ₁`, `δ₂` along the
sheet and along its normal, and by the unit lengths of the two sheets, which are
off by `e²` at most. That is under `8e²` in all, `8e²·l` over the run `l` that the
angle is weighed over, and the band is drawn in by it from both ends. A sign and a zero read in what is left
hold in the band of the true directions.
*Not yet* what the two faces' planes turn by between the point read and the
edge, `κρ·l`, which is of the first order
([row](../../../../work/censusread/a-wedge-at-an-edge-point-off-its-faces-reads-their-planes-there.md)).
The band that stands does not cover it at a small `θ`.

A spline has no bend to give, whichever direction it is read by, so no reading
at the second order takes one: its certificate says how far it strays and not
how it curves. A cusp, a horn
and a sheet that ends at a spline along the ray refuse. A pair of sheets needs
only the direction, as below.

### The sheets of a run

Where two edges run together beside a spline face, the wedges are read at points
of the run, and `census::run_sheets` proves that no sheet of the one edge meets a
sheet of the other between them. It asks for no error of the direction above. It
reads the sheets about an *axis*, and what it needs of one is this.

**Any axis reads the order of the wedges, if it is one that both edges cross.**
The plane square to `x` cuts a face of normal `m` in the line along `m × x`, and
the face lies on the side of it that its half-edge says, wherever the edge goes
`x`'s way. So it cuts the two wedges in two plane angles, and they share no inside
where the four rays keep one order. The order changes only where two rays lie one on
the other, where `(m × n)·x = 0` and the two point one way.

**A sign is not enough.** The plane that is nearly along the run cuts the faces a
long way off the place that it is read at, by the tangent of the angle between
`x` and the square of the run. Say that the normals lean by `a` and `b` along the
run, as two rows of two nets within ε of one curve do. About the run's direction
`e` the turn is `(m × n)·e`, and about `x` it has
`((b·m − a·n) × e)·x` added. So an axis at an angle `φ` to the run can miss a
crossing of `(|a| + |b|)·tan φ`, and one that swings nearly across the run misses
any, with no change of sign. The product of an edge's own two normals swings so
where the two pass through one plane: what is left of it there is what they lean by. An
axis that is held near the run has `tan φ` bounded, and misses no more than the two
edges' own directions differ by.

**How near** (`Edge::axis`). The axis `x` is the chord of a stretch of one edge,
and the carrier's slopes over the stretch are all within `sin⁻¹ ⅛ = 7.2°` of it. A
line's or a conic's slope is the edge's. A spline's is certified nowhere, and
what is certified is its place. So its stretch is at least `16ε` long between its
ends. Take any part of the stretch that is as long. The carrier's chord over it is
within 7.2° of `x`, and any curve within `2ε` of the carrier (the other edge, a
face's own end) has its own chord there within `sin⁻¹ ¼ = 14.5°` of that. So
`φ ≤ 21.7°` and `tan φ < 0.4`, over every stretch that ε can tell. A shorter piece
is read about the stretch that it was halved from. An edge that turns by more within `16ε`, or whose parameter stops, has
no axis there, and is shown apart from nothing.

**Two pieces that meet agree.** Next to each other they may have two axes, `x` and
`x′`, and a crossing at the place where they meet must not be read `+` about the one
before it and `−` about the other after it. Both stand within 7.2° of the one slope that the
carrier has at that place, so within 14.4° of each other, and so does
every direction on the way from the one to the other.

- *A turn* is read where `|(m × n)·x| > ¼·|m × n|·|x|`: the product is within 75.5° of
  `±x`, and so within 89.9° of `±x′`. It has one sign about both.
- *A facing* is read off `m·n`, where each normal is at least 60° from `x`. It is
  then more than 45° from every axis `y` on the way. Two rays that lie along
  each other about a unit `y` have `m = λn + μy`, `λ > 0`. With `p`, `q` the cosines
  of `m`, `n` with `y`, that gives `m·n = √((1 − p²)(1 − q²)) + pq` for unit normals,
  which is positive as `p² + q² < 1`. So two whose `m·n` is negative do not lie
  along each other about any of them.

At a knot where a chart or a carrier has two slopes, an enclosure up to the
knot from the left holds the right's too, so the two pieces share one there as well.

The axis is of one of the two edges all along the run. The two edges may
differ in direction over less than `16ε`, and nothing says that an axis of the one
agrees with an axis of the other there.

## Second order: the cut along a ray (`second_order`)

A tie is along some ray `u`. Cut the faces square to `u` at a distance
`s`, and scale the cut by `2/s²`. As `s → 0`:

- an edge that leaves along `u` with curvature vector `κ` meets the cut
  at the point `κ`;
- a face whose tangent plane holds `u` becomes a straight line through
  its edges' points;
- every other face leaves the picture.

So the germ about `u` is a plane figure of points and lines.

**What the first order leaves is charged.** A sign is read as the bend's
term in metres, `Δκ·l²/2`, less the first order's residue `δ·l`. If
`|Δκ|·l²/2 − δ·l > K·z` and `δ·l ≤ z`, the residue outweighs the bend
only below `s₀ = 2δ/|Δκ| < l/K`. There each term is at most `δ·s₀ ≤
z/K`, inside the band. So the residue reverses the sign at no scale that
the band can see. The sign is of the curvature at `p`, and nothing here
bounds the third order.

**A cusp corner** is a corner whose two edges leave along one ray. Let
`κ₀` be the curvature vector of the edge that leaves the corner, and
`κ₁` that of the edge that comes back in, with the face on the left. The
face is a *horn*, the segment between the two edges' points, where `(κ₁
− κ₀)·(m × u) > 0`, `m` being the face's outward normal. Otherwise it is
the whole turn less a horn.

**A face held inside two edges** at the point (a pinch) ends, left of one,
at the first edge back that it meets (`ends_at_other`). Where the two edges
are tangent it is the horn between them, read as a cusp corner's is.

**A ring of horns** is a polygon in the cut. The other sectors by
themselves have to bound one material. The polygon must be convex, with
its faces' normals all out of it (a *thorn* of material) or all into it
(a *needle* of void).

- *At rest*: the other sectors read the ray decidedly outside their
  material for a thorn, and inside for a needle. The windings inside and
  beside the polygon then differ by one.
- *A crossing*: the thorn's ray is decidedly inside the material, or the
  needle's outside. Each sector stands at least `s·sin δ` from the ray,
  and the polygon spans only `O(s²)`. So the polygon lies in one region,
  and its inside winds a third value. A thorn with no other sector
  rests, and a needle alone refuses.

**Sheets along the ray** become half-lines and lines. Where no two meet
but at a point that they share, they bound the material as edges do.

## Lenses and lunes: two sheets over one wedge (`second_order::lenses`)

Two sectors, not both planes, can cover one wedge `W` from `u₀` to `u₁`
with opposed normals. To first order they are one sheet. To second order
each is a graph `h(u)·s²/2` over the wedge, along the first sector's
outward normal, and `q = h₂ − h₁` is their gap. Along `W`

`q((1 − t)u₀ + t·u₁) = b₀(1 − t)² + 2b₁t(1 − t) + b₂t²`

with `b₀ = q(u₀)`, `b₂ = q(u₁)` and `b₁` the polar value. Each end of
`W` closes in one of three ways:

- a **pinch**: both sectors are bounded there by one edge, or by two
  lines on one line. Both faces hold that curve, so by Meusnier's
  theorem `q` is zero along it, and its `b` has to read zero. Where the two
  are one spline edge between faces tangent at `p`, its direction was read as
  where `q` is zero, so `b` says nothing more and is not asked for;
- a **cap**: they are bounded by the two edges of one horn. Its normal
  has to face into `W` for a void, and out of it for a sliver of
  material;
- a **mouth**: one sector runs on past the end. It is cut there along
  the other's edge. That is sound whichever rays its fan was drawn with,
  since a sector's plane is one sheet through every direction inside it.
  The two ends of `W` may be mouths of one sector each.

**A seam cuts no sheet** (`second_order::joined`). Where an edge splits
one sheet of a pair and the other reaches it, running over it or ending
there by an edge of its own (an arc that only leaves along it), its two
sides are read as one sector, its fan cut afresh from its two ends. The two
sides have to be decided at most a whole turn together. Two that wind
further lie on each other, and stay two. This infers nothing: the two faces
name one surface
by its key, with one sense, so near the edge they are one sheet that a
chart or an author cut there, with one tangent plane and one bend. A
spline is left cut, since one is cut where it creases. So is a seam that
another sheet ends on too, by the same edge or a line on its line: that is
where the two sheets meet, as at a crescent's cusp line.

A pair pinched at both ends is a **lens**, and any other is a **lune**.
A cap's or a mouth's `b` has to be decided, all with one sign `σ`. `b₁`
is read as the gap that it makes along the unit middle, `b₁/(1 + cos φ)`
for a wedge of angle `φ`, and has to read `σ` too. Then `σ·q` falls
below zero by at most `z`, and only beside a pinch. So the sheets do not
cross over `W`: positive is a void between them, and negative a sliver.
The ends alone are not enough, since a form can be positive at both ends
and negative between.

**Where an end is known within an error `e`**, `b₀` or `b₂` stands within
`K(2e + e²)` of the true one and `b₁` within `K(e₀ + e₁ + e₀e₁)`, `K` bounding
`|Δ|` by the two sheets' smallest radii. Each is charged that at the arm, over
`l²/2`, with what the error could part the two planes by. So the sign that is
taken is the true edges' too. A lens whose `b₁` the errors could change is
undecided.

**`b₁` beside a pinch must not be zero.** If it were, the sheets would
part there only at the third order, and could cross along a second
curve, as a torus and a cylinder can. Two cases allow a zero:

- a lune with no pinch, whose form is then `b₀(1 − t)² + b₂t²`, of one
  sign;
- one whose every pinch is two lines on developable faces (planes,
  cylinders, cones). The tangent plane of such a face is the same all
  along the line, so the two faces are tangent along all of it, and part
  by `t²` times a function with `b₂`'s sign at `p`.

**In the link** (`rest::lensed`), the other sectors and the horns are
read first, without `W`. They must bound one material. No other sector
may cross `W`, and no horn's ray may lie on it. Then the lens lies in
one region. A void has to lie in material and a sliver outside it, so
that each moves the winding toward the other value. A lens of the wrong
kind refuses. With nothing else in the link, all lenses have to be of
one kind.
*Not yet*: a horn's ray on the `W` of a void is reported as a crossing,
and not refused
(`work/censusread/a-thorn-inside-a-voids-gap-is-called-a-crossing.md`).

**A mouth on each sheet** (`second_order::overlap`). Each of the two
sheets runs on past the other's edge, so neither holds the other, and `W`
is an end of each fan. Both are cut, each at the other's edge, and both
leave a remainder. The two remainders and `W` do not overlap, so the
reading in the link stands as it is for one mouth. It rests on two things:

- **over `W`** the two sheets do not cross. `b₀` and `b₂` are decided,
  with one sign, and `b₁` is not of the other;
- **at each mouth** nothing passes from one side of the lune to the other.
  Two guards hold this, and either is enough alone. The *first order* reads
  every sheet along the mouth's ray before any pair is looked for
  (`rest::first_order`, through `second_order::parts`), and refuses a face
  that starts there and meets the running sheet. The second is the *kind of
  the lune* against its region, as follows.
  The edge there ends one sheet, `j`, and starts a third face, which leaves
  either away from the running sheet `i` or through it. Take the lune for a
  void. The third face bounds the material behind `j`, and in the remainder
  it meets `i`'s remainder at that edge. If it leaves away from `i`, the
  material on its side reaches round to `W`, which then lies in material, as
  a void has to. If it leaves through `i`, that material ends at it before
  `W`, and `W` lies outside material: the wrong region for a void, which
  refuses. A sliver is the same with material and space exchanged.

So a face that crosses the running sheet at the mouth never rests. The rows
for a mouth go red only where both guards are gone. Two fans
that share two such wedges, one at each end, are read one wedge at a time:
the second is found in the remainder of the first.

**A sheet on a planar face along a line**
(`second_order::along_a_line`). A ridge of a cylinder that is tangent to
its floor ends like this. The planar face holds the point inside, so it
runs on past both ends of `W`. One end is a line edge of the sheet,
which the plane holds, so `q` is zero along it. The other is a mouth.
The sheet is developable, so its form is `κ(u·g)²`, `g` square to the
ruling: one sign over `W`. The remainder is the plane less `W`. No other
sector may hold the line's ray inside it. A sector bounded by the line
leaves at an angle `δ`, so it stands `t·tan δ` over a point `t` from the
line, where the lune is only of order `t²` thick, and stays out of it.
If it leaves through the plane, the lune's kind refuses it.

*Not read*, and refused: a cap whose ray another sheet reaches; a sheet
on a *curved* face's whole tangent plane; a sheet of which neither end, or
both, is a line; and a wedge past a right angle over which the gap is even,
whose `b₁` is negative though the gap is not. `W` is also found only from an edge of a
running sheet, under half a turn, and, where one sheet holds it whole, only
as one corner of the other. So whether a touch is read still depends on
where its edges stand: a wall with its seam off the ruling the two are
tangent along, or with none, and a sheet that the other runs past on both
sides, refuse
(`work/censusread/a-pair-is-found-only-from-an-edge-of-the-running-sheet.md`).

Where a pair does not read, a crossing decided elsewhere in the link is
still reported (`rest::one_material_tangent`): two sheets that cross off
the link's rays at first order cross whatever the pair is.

## A cone's apex (`rest::at_apex`)

A cone has no tangent plane at its apex, and needs none. It is its own
tangent cone, so near the point the face *is* its rulings, at every
scale that its corner reaches.

- **The nappe has to be whole**: one corner that goes all the way round,
  or two that share both edges and make one full turn. Every ruling has
  to be decidedly on the one nappe. The census reads bodies that may be
  bad, so this is read and not assumed.
- **Which nappe is where the face's corners stand**
  (`offset_nappe::face_nappe_reading`), and never the way an edge leaves
  the apex. An edge on a line says it as well, since it is a ruling. No other
  edge does: its certificate bounds where it lies, and it may leave toward
  the other half and be back on its ruling within ε. So the axis is the
  cone's, turned to that nappe, the ruling the readings below use is drawn
  off the cone, and only a line is asked which way it leaves. The least and
  the greatest of the corners' heights above the apex are asked: where they
  are on both sides of it, both at it, or in band of it with neither
  settling it, the apex refuses.
- **The nappe bounds a convex solid cone `C`**. With axis `a`,
  half-angle `α` and `c = p + a·l·cos α`, its rulings at the arm are a
  circle of radius `ρ = l·sin α`. Their heights off a plane of normal
  `m` through `p` are exactly `m·(c − p) ± ρ|m × a|`. So a plane is read
  at `c`, with `ρ|m × a|` charged. A decided sign means that `C` meets
  that plane only at `p`.
- **`C` then lies in one region of the rest**, which has to be one
  material. The axis has to be outside it for a thorn, and inside for a
  needle. With no other sector, a thorn rests and a needle refuses. Decidedly
  the other way is a crossing, as for a horn, and so is a whole plane
  with rulings on both sides of it.

**Several nappes** are read two by two (`rest::rulings_against`). A
point at angle `ψ` from the axis of `Cᵢ` is `l·sin(αᵢ − ψ)` inside it.
Over `Cⱼ`'s rulings `ψ` runs from `|θ − αⱼ|` to `θ + αⱼ`, `θ` being the
angle between the axes.

- The nearest ruling decidedly outside puts every *ruling* of `Cⱼ`
  outside `Cᵢ`. The cones are apart if this holds both ways round. If
  instead `Cᵢ` reads inside `Cⱼ`, they are nested.
- The farthest decidedly inside, and ahead of the plane square to `aᵢ`
  through `p`, puts all of `Cⱼ` inside.
- The nearest inside, and the farthest outside or behind that plane, is
  a crossing. Anything else is in the band.

The windings follow from the nesting. A nappe just inside a thorn has to
be a needle, and the other way round.

*Not read*, and refused: a nappe that is not whole, a horn beside a
nappe, and a plane that cuts a nappe where the sector itself may miss
it. *Not yet* read, and refused: a nappe in two corners with an edge between
them that is on no line, since whether the two are apart would be read off
its slope
(`work/embedgate/a-nappe-in-two-corners-with-a-spline-between-them-is-refused.md`).

## The chord reading: a curved face as its chord (`FaceSector::chord`)

A cylinder face, round or elliptic, or a cone face lies along a line edge, and that edge lies in a
planar face `F`. Cut at `p`, the middle of the piece of edge being read,
square to the axis. The face is an arc of radius `ρ` from `p` to a real
point `q` of it, a distance `ℓ` away. Reading the side at `p` by the
tangent would be wrong, since the arc may bend back across `F`. So it is
read at `q`, as the half-plane through the edge and `q`.

*Why that is sound.* A circle meets `F`'s line at most once more. So
where the tangent and `q` read one side, the whole arc is on it. Where
the tangent reads zero, `|τ|·ℓ ≤ z` for its slope `τ`, and an arc that
starts the wrong way dips by at most `ρτ²/(2β)`, with `β` the slope of
the radius. `q` is decided at `K·z`, which gives `β ≥ 2ρKz/ℓ²`, and so a
dip of at most `z/(4K)`: inside the band. No other sheet of the edge may
be between the arc and its chord (`chords_clear`).

*An elliptic cylinder* is cut in an ellipse, which is convex, and no more
of the circle is needed. Between `p` and `q` the arc is on one side of its
tangent at `p`. So where the tangent reads zero, `|τ|·ℓ ≤ z`, the arc dips
by at most `z`, inside the band. `ρ` is there the section's sharpest radius
of curvature, and the arc covers half of it at the section's speed at `p`. That speed
grows by an eighth at most along the arc, which so turns by nine sixteenths of
a radian at most and does not come back, and `q` is a point of the wall about `ℓ` away
(`geom_brep::round_section`).

A cylinder is the same all along its ruling. A cone's sections scale
about its apex, which `F` holds. So the reading holds where the apex is
off the edge, and the dip then at most doubles, to `z/(2K)`.

*Each verdict has a reach of its own* (`ChordReach`), and a reading says
nothing but the verdict of its reach. `F` may be a face that ends short of
`q`, of the same solid or of another.

- *At rest* (`RestReach`), `ℓ` is half the lesser of the arc's own
  clearance and `ρ`. The argument above puts the arc on the empty side of
  `F`'s whole *plane*, to within the band, so where `F` ends does not
  matter. A `q` nearer than that is no rest: the arc may come back through
  `F` past it.
- *A crossing* (`CrossingReach`) needs `q` over `F` itself, so `ℓ` is also
  at most half the radius about `p` that `F` fills. The arc falls away as
  the square of the distance, and its chord as the distance, so a chord
  drawn in to `F`'s end stands far deeper there than the arc does. A post
  `2r` wide under the crown of a wide bore would read as in the bore's
  wall, where the two overlap by `r²/2ρ`, inside the band.

*A crossing needs `q` behind `F`, and not the tangent.* The arc starts
at `p` in `F`'s plane, to within `z`, and none of it to `q` is farther
from `p` than `q` is, so it is over `F`. If `q` is decidedly behind, the
arc goes in through `F`: at `p`, or, where its tangent leaves `F`
outward, at the one other point where a circle meets `F`'s line. Right
behind `F` there is the other solid's material, and the arc bounds its
own solid's material, so the two materials meet. This holds however thin
the other solid is behind `F`, where `q` itself may stand past it. It
asks nothing of the tangent, which may be off `F`, in the band or
behind.

A crossing is looked for twice, since one `q` can miss it:

- as far out as the bounds above allow, which finds a wall that goes in and
  stays in;
- no farther than where the arc runs level with `F`, its deepest, which
  finds a wall that dips in and is back out before the first `q`.

If both the tangent and `q` read zero, the sheet lies on `F` as far as `F`
was read, and it refuses.

*Not yet*: the reading asks for more than that argument does, so a crossing
may go unread. `F`'s fill is one radius about `p`, which `F`'s nearest end
limits, across the edge or along it, though only `F` over the arc counts.
And every ruled wall of the edge has to read, clear of the others' lenses,
though one arc behind `F` is enough
(`work/censusread/a-ruled-edges-crossing-is-read-only-near-it-where-the-face-is-short.md`).

## Causes of a refusal

`TouchUnread` names them all, and its item docs list the shapes. These
readings mostly give `InBand`, `Degenerate`, or one of `CurvedUnread`'s
`NoTangentPlane`, `NoSectorArm`, `Unplaced` and `Unreadable`. Its fifth,
`SheetsNotShownApart`, is the census's (`census/run_sheets.rs`).
