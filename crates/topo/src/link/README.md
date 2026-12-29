# Reading the sides at a touch

`crates/topo/README.md` says when a touch is read for its sides (C2,
tier 3′). This page proves the readings. A *link* is every face of a
solid through a point `p`, each as its sector of directions. The
question is whether those sheets bound one material.

Throughout, `l` is the *arm*, the length that a sign is read over in
metres. `z` is the band's zero, and `K·z` its escalation.

## A face's arcs (`arc`)

A face's boundary passes `p` once or more: at one vertex or at several,
or along an edge that holds `p` inside it. Each pass leaves `p` along one
ray, with the face on its left about the outward normal, and comes back
along another. The face's directions at `p` are *arcs* between those rays.

> From each leaving ray an arc runs counterclockwise about the outward
> normal to the first ray by which any pass comes back, at whichever
> vertex.

`arc::first_back` reads that end, for the faces of a link of real points
(`face_piece`) and for a face held inside two edges (`ends_at_other`). What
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
  [row](../../../../work/boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md));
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
  theorem `q` is zero along it, and its `b` has to read zero;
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

**Two faces along a recorded touch line** (`Link::cut_at_touches`). A rod
lying on a plate touches it along a ruling inside both walls, and the two
walls' sectors cover each other on both sides of that ruling. So neither
is one wedge of the other, and no pair is found. Where a record's tie of
the two faces ends at the point (`rest_facts::TouchTie`), each of the two
sectors is cut along the line, into its two sides. Each side of one then
pairs with a side of the other over one wedge, by the same reading as
above:

- **The line closes one end**, as a pinch of two lines does. Both faces
  hold it and both are developable, so they part by `t²` times one sign.
- **The other end closes as it did**, by an edge or by a horn, or it is
  **open**: each sheet stops at an edge of its own, and what lies between
  them runs out between the two edges. That is the rod's end flush with
  the plate's. An open end's `b` is decided, as a mouth's is. The gap has
  to be a void, since a sliver of material with no edge to close it is an
  overlap.
- **The remainder** closes the two edges of an open end on one ray, where
  they are to first order. The winding still agrees. The void between the
  sheets and the region past the two edges are one region through the gap,
  and the remainder reads one material with the first of them inside it.
  Along that ray `second_order::parts` holds every two sheets apart, and a
  sheet that is a face of neither edge refuses.
  Where the two edges' other faces have one stored surface, and face one
  way, the remainder holds them as one sheet (`rest::stitched`): no arc
  between two halves of one plane leaves it, so nothing else would tie
  their windings. That they lie on one plane is the body's structure, and
  the link does not decide it. Two faces on surfaces of their own are not
  joined, however near their planes, and the touch refuses undecided.

The cut comes only from the record. Two sectors that this link finds on
one plane, with no tie of their faces, stay on each other and refuse. No
other sector may hold the line's ray, inside it or on a bound: cut there,
a sheet that crosses the two faces along the line would no longer be read
crossing them.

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

**A touch line that ends inside one of the two faces**, a planar one. That
face's sector is its whole plane, which one ray does not divide. It is parted at a second
ray behind the line, the one opposite it (`FaceSector::cut_whole_at`), and
each part then pairs with a side of the other face as above. *Not yet*: a
cylinder's face refuses the cut, since only one stored plane says that the two
parts are one again
(`work/embedgate/a-touch-line-that-ends-inside-a-cylinders-face-is-not-cut-behind-its-end.md`).

The second ray says nothing of the body, so nothing may rest on it:

- It has to be clear of the link: a sector that holds it, inside or on a
  bound, or a horn along it, refuses. This is the reading that the touch
  line's own ray is held to.
- What the pairs leave of the two parts is one sheet again at that ray,
  joined because the two lie on one stored surface and face one way
  (`rest::stitched`). Where the join does not happen, what is left is still
  parted, and refuses.
- No verdict is read of a link that is still parted there, a crossing
  included.

So where the second ray lies changes no verdict, and it could be any clear
ray on that side.

## A cone's apex (`rest::at_apex`)

A cone has no tangent plane at its apex, and needs none. It is its own
tangent cone, so near the point the face *is* its rulings, at every
scale that its corner reaches.

- **The nappe has to be whole**: one corner that goes all the way round,
  or two that share both edges and make one full turn. Every ruling has
  to be decidedly on the one nappe. The census reads bodies that may be
  bad, so this is read and not assumed.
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
it.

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
