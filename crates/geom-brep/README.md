# geom-brep: curved geometry and offsets

`geom-brep` is the layer between the evaluators (`crates/geom`: analytic
surfaces, NURBS curves and surfaces) and the arena store (`crates/topo`:
the B-rep, a solid represented by its boundary faces, edges and
vertices). It defines what an edge's geometry *is* (an `EdgeDescription`,
never a bare curve), how a concrete curve earns the right to stand in for
it (an `EdgeCurve` is constructible only through certification against
its description, so an uncertified carrier is unrepresentable), and the
geometric classifiers topology stands on: dihedral wedges, tangency jets,
the surface-pair intersection table, surface–surface intersection (SSI)
by marching, per-half-edge pcurves, certified mass properties, and the
analytic and fitted offset surfaces that `shell` consumes. The thesis,
stated once: exact closed forms where they exist (DESIGN.md D3),
intensional descriptions with certified caches where they do not (D2/D4),
and every completeness claim backed by an enclosure rather than by an
algorithm's diligence. Marching proposes; certification decides; nothing
a marcher does is trusted. Every decision is a named margined predicate
through `geom_core::Decide` (DESIGN.md Q1): definite, coincident, or an
escalated typed refusal, never a raw comparison.

## Where in the code

| Decisions | Lives in |
|---|---|
| C1 locus ladder | `crates/geom/src/curves.rs` (`Curve3`: Line, Circle, Ellipse, Spiric, Nurbs); `crates/geom-brep/src/intersect.rs` (`Rung`); `crates/geom-brep/src/intersect/conic_arc.rs` (the plane×cone parabola and hyperbola arcs) |
| C2, C3 SSI and its certificate | `crates/geom-brep/src/ssi.rs` + `ssi/{march,certify,exhaust,enclose,jet,system,boundary,section,ends,pair,four}.rs`; `crates/geom-brep/src/intersect/section_bounds.rs` (the bounds a classified pair's section states, which retire the tube); `crates/geom-brep/src/row_contact.rs` (a shared row's contact class, read by C7's contact reader); `crates/geom-brep/src/within_band.rs` (the within-band reader limbs 1 and 2 read, and `ScalarLanes`, the per-scalar trait a scalar reaches it through) |
| C4 pcurves | `crates/geom-brep/src/pcurve_cache.rs` (value, certificate), `pcurve.rs` (conic constructors), `crates/topo/src/pcurves.rs` and `pcurves/` (storage, minting, branch walk); description form in `description.rs` |
| C5 dispatch table | `crates/geom-brep/src/intersect.rs` (`route`, the section functions); for curve pairs `crates/geom-brep/src/curve_pair.rs` (`method`, `meet`) and `curve_pair/{span,pose,polish,walk,on_surface}.rs`; for a curve against a face `crates/geom-brep/src/curve_face.rs` (`route`, `boundary`, `pose`, `cross`), `curve_face/{pose,cross}.rs`, and its doors `curve_face/{plane_crossing,line_quadric,conic_quadric,circle_torus,ellipse_torus,circle_roots,spiric_plane,composite,spline_face}.rs` |
| C6 structure certified for every member, values in the scalar, generic certification | `crates/geom-core/src/spline/`, `crates/geom/src/curves/fit.rs` |
| The carrier ladder (CONTACT-DESIGN C4's `Rest` table) | `crates/geom-brep/src/carrier_eq.rs` (`carrier_eq`, `CarrierDesc`, the kind-generalized ladder and the face-pair door's reading), `plane_eq.rs` (`oriented_plane_eq`, its planar arm); the face-pair door that reads it over two faces is `crates/topo/src/boolean/carrier_pair.rs` |
| C7 tangency | `crates/geom-brep/src/tangent.rs`, `contact.rs` (the contact reader: an edge's class over the whole edge), `edge_wedge.rs` (the turn bound, `WedgeWalk::covers`), `enters.rs`, `conic_bend.rs` (a conic edge's side of a plane one order down), `locus.rs` (the closed-form tangent locus, the `Tangent` witness lane); marks in `crates/topo/src/validate.rs` (`ContactMark`) |
| C8 fillets | `crates/sweep/src/blend/` (see `crates/sweep/README.md`) |
| C9 certification arithmetic | `crates/geom-core/src/interval/certification.rs` (the certification doors), `interval.rs`, `spline/hull.rs`, `spline/compose/{tensor,patch}.rs`; the importers in `scripts/gates/certification-doors.sh` |
| C10 BVH | `crates/bvh` |
| C11 NURBS substrate | `crates/geom/src/{curves,surfaces}/nurbs.rs`, `curves/fit.rs`, `*/projection.rs`; lofts in `crates/sweep/src/{loft,skin}.rs` |
| C12 consumers | `crates/topo/src/splitting/`, `boolean/`, `merge_faces.rs`; `crates/geom-brep/src/props/quad/`; `crates/geom-core/src/linalg/{svd,lsq}.rs`; where a chart singularity lies against a face, `crates/geom-brep/src/chart_singularity.rs` |
| O1 analytic offset mint | `crates/geom-brep/src/offset.rs` |
| O2 approximating surface | `crates/geom/src/surfaces/approx.rs` (`Surface::Approx`) |
| O3 meters and fit | `crates/geom-brep/src/offset_meters.rs`, `offset_fit.rs`, `patch_bound.rs` |
| O4 shell | `crates/topo/src/shell.rs`, `boolean/voids.rs`, `replace_face.rs`, `offset_together.rs`, `offset_axial.rs` |
| O5 validator posture | `crates/topo/src/validate.rs` (`OffsetFitLane::recertify`) |

## Curved geometry (CURVED-DESIGN C1–C12)

### The locus ladder and its certificate

**C1 — Intersection loci live on a three-rung ladder.** The *carrier*
of an `Intersection` edge (the 3-D curve cached against the intensional
description `{pair, selector}`, D2) is, by surface-kind pair and most exact
first: rung 1, closed-form `Line`/`Circle`; rung 2, the exact conic
`Curve3::Ellipse` (tilted plane×cylinder, tilted plane×cone,
equal-radius cylinder×cylinder)
and the exact quartic `Curve3::Spiric` (the axis-parallel plane×torus
section, one oval in the torus's own minor angle — minted by
`plane_torus_section`'s axis-parallel arm, which the offset-axial
door's rim mint calls; a plane through the axis cuts the more exact
`Circle`, and `Curve3::spiric` refuses it); rung 3,
a pair with no closed form (a spline operand), whose carrier is
evidence of any kind — a fitted cubic `Curve3::Nurbs` where the kernel
marched it, a closed form where a file stated one or recognition
promoted one — carrying the C2 certificate. The rung is the pair's, read off the C5
table, never the carrier's: what a carrier owes (C2) depends on its
pair's pose and its selector (D2), and not on its kind or on who minted it. The kind inventory is closed at the
kinds above: a section that has a closed form and no kind is minted
exactly into the NURBS container. A plane×cone parabola or hyperbola is
such a section, minted from the pair in closed form as a
rational-quadratic arc (weights `(1, w, 1)`, `w = 1` the parabola,
`w > 1` the hyperbola), never marched. The line, circle and ellipse
carriers stay kinds; they round-trip to rational-quadratic NURBS only as
an export/tessellation form. There is no polyline rung.

**C2 — The certificate of a witness-selected `Intersection` carrier has three limbs.**
A structural selector (D2: a curve known in advance, such as a row or
column of a swept or skinned wall, or of two analytic charts, that is
the edge on both surfaces) owes no limb 3: it is certified through each
surface's chart-image certificate, its on-locus residual and sup-norm
bound read per surface. It picks its curve by construction rather than
by measurement, so it owes no transversality margin; what its
certificate does measure is decided with a margin, as everything the
kernel measures is. A shared row also reads its contact class over the
whole row, never at sampled feet alone (today's means: C7's contact
reader, through `row_contact`). Two walls must cross along all of it,
or touch along all of it where the reader reads a touch: two analytic
walls, or two spline walls whose charts hold the same net along the
row, as a blend's section between two bands does (a touching row whose
two charts hold different nets is not read, and refuses); a row that
does neither refuses, and so does a row that reaches its chart's singular point (a
cone's apex). A spline wall's row on an implicit partner (a side of the
wall's domain within ε of the partner's surface, such as a lofted
wall's rim on a plane face) is the edge as it stands: exact on the
wall, and certified on the partner by its distance from the partner's
surface decided Zero (D4: within ε it is zero, whatever its sign); by
the wall's slope across
the row, one-signed with a margin; and by no exact branch of the pair
reading apart from the row (beside a row the clear test proves empty,
none does). A pose where a branch lies within reach of such a row but
does not read apart from it escalates typed, as an in-band coincidence
with that row, never as a broken join.
Limbs 1 and 2 are owed by every carrier, of every kind, however it was
minted. Limb 3 is owed unless the pair's section function, for this
pose, states the two numbers the tube would prove: a lower bound on the
sine of the surfaces' crossing angle over the carrier's stretch of the
section, and the clearance of the tube of radius 8ε over that sine
around the stretch, out to 16ε over it, from every other piece of the
two surfaces' ε-overlap (the section's
other components, and any near-miss region where the surfaces approach
without crossing) (`intersect::tube_bounds`, read by
`edge_nurbs::analytic_rung3`). Limb 2 within ε of both surfaces then puts the
carrier on the named component, which the witness mid-pin identifies.
(1) On-locus residual at the fixed `CERT_SAMPLES` schedule: for an
analytic operand the within-band reader's measured miss, the point's
distance from the surface read from below (`within_band::MissMeter`), so
a sample decided past the band is a miss and one within it proves
nothing limb 2 does not; for a NURBS operand
`|C(t) − S(u*,v*)|` at the projected foot point; any point of the
surface bounds the distance from above, so a foot is owed no limb of
its own.
(2) Sup-norm honesty between samples, by control-coefficient hull bounds
in certification arithmetic (C9). `geom_core::spline::compose` composes
the implicit form with the carrier, and `compose::tensor` encloses
`S(P(t)) − C(t)` as one composite for a NURBS operand so the
cancellation that is the whole content of the claim survives into the
bound. The implicit form converts to metres by a constant factor for
plane, cylinder and sphere. On the cone and the torus the metres form
is a root of a polynomial, which no polynomial composite carries, so
the conversion is a per-span lever instead: a scalar bound on the
carrier's distance from the axis, whose one square root is of a bound,
in the scalar's own outward-rounded arithmetic. The edge certificate
reads it per part of the carrier's knot spans, through one reader for
every carrier (`pcurve_cache::limb2_offset_sup`): the carrier's net
(`carrier_net::framed_carrier_net`: a spline is its own net, a closed
form its enclosing net), framed at each operand in the scalar's
arithmetic, by the operand's origin and axis alone (a plane by its
normal; `pcurve_cache::limb2_twin`), never by its parameterisation
reference, whose spread at an enclosure scalar would enter every control (C9's backend at the numeric channel), so the bound rounds at the part's own scale and never at
its distance from the world origin,
and on the cone a part the lever does not decide positive (one reaching
the apex) reads `√|f|` instead: `f` is the product of the distances
from the meridian half-plane's two generator lines, both on the implicit
cone. The search reads limb 2 through the same reader, against the
surface's whole carrier rather than a face's
(`pcurve_cache::Limb2Locus::Carrier`): a pair's section is a section of
carriers (C5), so it reads a cone as the double cone, whose lever is
`ρ cos α + |z| sin α`, taking the lesser of that reading and `√|f|`.
The coefficients are enclosures built at the lane scalar, a cone's
sine and cosine taken of its angle crossed in first, so a widened
operand is read as the family it is. At a
parameter-family scalar the limb is decided by the scalar like any
margin (E12): its symbolic identity is the residual of the carrier's own
description against the operand, per span, with the carrier's parameter
left free, formed by the limb from the operands' own values, and its
numeric channel is the composite's enclosure `[floor, upper]`; an
identity certifies every member of the box at every parameter of the
carrier. A curved closed form is read first on the dyadic spans of
its angle parameter (multiples of `τ/2ᵈ`), each enclosed alone at a
higher Taylor degree and composed alone, an uncleared span halved
into its dyadic halves (`pcurve_cache::limb2_quick`). A span may
reach past the edge's ends, since a bound over a span holding a piece
of the window bounds that piece. A span past them that still halves
its bound keeps halving, its halves past the ends dropped; one whose
halving no longer halves its bound is read again clipped to the ends,
and halved clipped from then on. That reading only passes, and only on
cleared parts that cover the edge's outer ends with no gap; a span it
cannot halve further ends it. Where it does not pass, the rounds below
read the carrier as though it had not been taken, and every refusal is
theirs. A span's reading is a function of the carrier, the operand,
the chart (a cone's nappe, taken from the window's middle) and the
span, so edges sharing a carrier, an operand and a nappe read their
shared spans once. Where the bound does
not clear the band, the composite's uncleared spans are halved round by
round, each piece cut from its Bézier segment's own row so no cut
compounds another's width: the limb passes once the bound
clears;
refuses on the composite's certified value at a break where that lies
past the band's zero, since no bound over a span holding the break can
clear; and otherwise refuses on the lowest bound any round reached
where the crate's stop rule ends the rounds (`crate::descent`, in its
own units: `SSI_HULL_WORK` spans recomputed over the rounds,
`SSI_HULL_CUTS` breaks added) — so a first composite already over
`SSI_HULL_WORK` spans is never subdivided and refuses on its first
hull, and a later round whose bound is NaN stops on the lowest certified
bound before it rather than escalating. The reading says which stop
ended the rounds (`HullStop`). At a point scalar, limb 2's
reading is an upper bound, and an upper bound shows no miss: a bound that ends above the band with no
measured miss past it refuses as a kernel approximation limit
([tolerance.recourse]; `AnalyticRung3Refusal::KernelLimit`), carrying the bound, the stop that ended the rounds,
the extent it was read over and the carrier's own enclosure width
there; its one story names that stop and loosening as the last resort,
and claims no cause; it is never
an ambiguity of the input and never a definite miss. Only the measured
value at a break refuses as a miss. A line against a plane is distant
from it by a function affine along it, whose sup is at an end, so a
reading that neither clears nor shows a miss there is decided on the
two ends' measured distances, `(p − o)·n` over `|n|` in certification
arithmetic at every scalar (the data and the ends' parameters lifted
through their certified brackets), read by whether an end's enclosure
excludes zero. An end whose floor is above zero is a measured,
certified non-zero distance: within the zero band it passes, a floor
past `Kε` is a miss, and otherwise — in the ambiguity band or
straddling its edge — it escalates on that measured value (`Escalated`
on `HullValue`), the input ambiguous at the tolerance. An end whose
floor is at or below zero (it cannot exclude the carrier lying on the
plane) passes if its upper end is within the band, and otherwise is
only an upper bound, which says nothing about the input: it adds
nothing to the composite's stall, which is the verdict (the kernel
limit at a point scalar, `Stalled` at an enclosure one). Both ends
passing certify the edge; a miss, then an escalation, refuses. At an enclosure scalar a bound that
stalls is undecided at that input (`AnalyticRung3Refusal::Stalled`),
and over a parameter box the drive bisects it (E6); the refusal carries
the enclosure and claims no cause and no terminality. A floor measured
inside the band is not a stall: it escalates on the measured value, the
classifier's terminal bit kept. Against
an analytic operand
the value at a break is limb 1's residual, a measured miss: at the edge
certificate it is the carrier's distance from the surface, bounded
below by `|f|` over an upper bound on the factor that divides it to
metres, read off the break's point. Against a NURBS operand it is the
bound's own quantity at a point, a bound on the miss.
(3) The uniqueness tube: over a chain of boxes around the carrier, each
padded by a rung of the radius ladder, the enclosure of limb 3's graph
quantity excludes zero, so each slice of a box holds at most one
solution, and each
connected piece of the solution set in a box ends on the box's boundary
at two points. Two solutions `x`, `y` on one slice give
`∇f₁(ξ₁)·(x − y) = 0` and `∇f₂(ξ₂)·(x − y) = 0` at mean-value points
`ξ₁`, `ξ₂` of their chord, so the quantity is `(∇f₁(ξ₁) × ∇f₂(ξ₂))·e`
with the two gradients read at independent points of the box. Where
both forms are quadratic (a plane, a sphere, a cylinder)
`f(x) − f(y) = ∇f((x + y)/2)·(x − y)` exactly: both points are the
chord's midpoint, which lies in the box, and the quantity is read at
one point of the box (`ssi::enclose::graph_quantity`). A torus's form
is quartic and a cone's is its elevation, and a pair with either reads
two points. Which reading a pair takes is its forms' alone, never one
reading tried after the other. On the ℝ³ arm the chain is limb 3's own
cover of the carrier: one box a span of its certification net, and at
a rung every box still to halve is halved at its span's midpoint, round
by round, until every box is a graph or the rounds stop. A box is still
to halve where, padded by the rung, it is no graph, it is wider than
the rung, and its padding alone does not hold it: the rung's own box
about the carrier's point at the middle of its span is a graph. A box
no wider than its rung, or one whose rung-box about that point is no
graph, is held by its padding, which halving does not narrow; the
second is a stop rule and not a theorem (a half reads across its own
axis), under which the same rungs proved as without it on every case
measured (1,344 carriers, pairs and rungs). The rounds stop by the
crate's rule (`crate::descent`, in its own units, `CoverStop`): the
rung is lost, some box being no graph and not to be halved, so no
other is halved; the widest box still to halve did not narrow over two
rounds running, a backstop no row reaches; or the next round would
pass the work bound, sixteen halvings a box of the first cover and 2048
at the least. A half is the same curve's hull over half the span, so
the carrier is not touched and nothing is re-proposed. The solution set in the chain is one arc, and it spans
the carrier; the proof is the same at every door, a search's and an
edge's at rest. For a carrier between two analytic surfaces the three
limbs are the edge certificate's own (`edge_nurbs::analytic_edge_limbs`,
through the scalar's certified lane): limb 2 against each operand, its
distance from that surface over the edge's interval, whatever faces
store pcurve rows (a planar face stores none), read by C5's within-band
reader, whose measured-miss stage is limb 1;
and the tube over the same interval, or over the whole carrier where
the carrier is rational with unequal weights (no piece of it has `f64`
weights at an enclosure scalar). Certification is a property of the
scalar's type, never an argument a door may omit. An edge door is two
functions: minting the canonical description is construction, generic
over any scalar that decides; certifying it (the sampled checks and
limbs 1–3) is bounded on the certification trait and takes its lane as a
plain argument. The edge door (`EdgeCurve::attach`) is the mint, then
the edge's checks over the minted edge, a certify half run through the
scalar (geom-core DL5.3): the minted edge is the one source of the spec
the checks read, check 2's turn and the canonical description. A
certifying scalar runs the checks and holds their certificate, check 6's
locus certificate inside it; a tangent-transport scalar (DUAL-DESIGN
DL1, DL3) runs nothing past the mint and holds no certificate, and no
code path at that scalar can call a certifying function. At rest
(`EdgeCurve::reattach`) a certifying scalar mints the edge's spec again
and runs every check over it; a tangent-transport scalar runs nothing. A pcurve door is two functions
in the same way: deriving the image (its class, its coefficients) is
construction, and the four checks, the envelope, the certificate object
and the incidence read that ends a door's refusal are certification
(geom-core DL5.3). A dual body carries no
certificate: what a dual measures is read against the input-identical
`f64` evaluation, which holds it (DUAL-DESIGN DL3). At `f64` the door certifies in full, and a
certificate is read wherever its support is bit-identical. An edge with an operand outside the
tube's enclosure roster (`ssi::enclose::has_implicit_enclosure`) refuses
the tube by naming that operand (`AnalyticRung3Refusal::NoTubeEnclosure`)
once limb 2 holds and the pair's section states no bounds for the pose. Each box, cut to the wall's knot rectangle (and to the
ℝ³ slab where a search clips to one), holds exactly one piece: two
simple solutions on its boundary, or a stretch of its boundary on a
side of the wall's domain that the boundary pass reads within ε of the
plane (the side's own section, where a side decided Zero is zero
whatever its sign, C3), whose cover puts every solution in
the box within ε of the side, or beside which the box reads clear of
the plane on the refined hull (`stretch_clear`), holding no solution to
stand apart from it. That piece meets the slice through every knot
two boxes share and the slices through both ends of the carrier: an
arc's end counting also where a zero of the locus is certified within ε
of the carrier's end, on a slice beside it, and a side's where the end,
moved across onto the side, lands on its stretch at a point the
boundary pass reads within ε of the plane. So the arc
spans the carrier (chart edges walked in runs of one sign or monotone;
ℝ³ faces by Krawczyk, on the face or, at an edge or corner of the box,
on the boundary folded across it, so a simple crossing is counted at
most once wherever on the boundary it falls, a touch never, and a
crossing none of these reads settles refuses the count). A
rung whose chain is a graph but not one arc gives way to a narrower one. A
chart chain may end at a node of the section (C5). Its radius is then read
box by box, narrowing in proportion to the box's distance from the
node. The pad a site reads there is not that radius but its own claim,
the widest of the cells the site lies in
(the carry's, C5: the boxes' windows cut to the knot rectangle, less
the cells the partner's form clears of the band, the node's own box
kept whole), each the farthest that cell's image stands from the
carrier. Its
last box holds the node, and the claim over that box is the node's own
reading: `∇φ`'s one zero there by the Krawczyk operator, within the
band of the carrier's end, its Hessian indefinite and its value decided
Zero, re-read about the edge's end vertex at rest and stored nowhere.
The chain stops about `√(εR)` from the node, `R` the surfaces' relative
curvature radius, by a fixed rule: the arc's samples settle toward the
node until `|∇φ|` times their distance from it falls to a fixed multiple
of the band (about `8√(εR)`), and the last box is twice the end span's
reach, which may be no more than a fixed multiple of that settle reach:
a site in it and not at the node is assigned to no arc and escalates. The ray the arc's end names (C5) is
the null ray of the node's Hessian whose sector holds the chain's last
boxes, and it is the carrier's end tangent; a mismatch refuses.
With none certified, the narrowest rung probed speaks: its enclosure
decided by the rule below where it did not clear, `SsiError::TubeNotOneArc` with what it found where
it was a graph but not one arc. For
plane×NURBS the chain is the
wall pcurve's windows, each the hull of a run of consecutive spans
(a run grows while its hull stays within its pad along each chart axis,
so a span wider than its pad is a run alone), or of one span where the
ladder over runs refused and the ladder over spans certified, the
certificate recording which (`ChartLayout`), padded along each chart
axis by the radius over that axis's chart speed (minted once over the
wall's domain, refusing a zero or non-finite axis by name), and the
enclosure is the chart form `∇φ·e⊥ / ‖chart stretch‖`. For NURBS×NURBS the chain is
of boxes in the ℝ⁴ state space, each the product of the two pcurves'
padded windows over a run of consecutive spans (at most
`PAIR_TUBE_BOXES` of them, the same windows hulled), and the enclosure
is the determinant of the 3×4 Jacobian of `S₁(u₁,v₁) − S₂(u₂,v₂)`, each
column scaled by its chart speed, stacked over the run's scaled unit
tangent `e` (orthonormal charts crossing at θ read `√2 sin θ`); each
box, cut to the product of the two knot rectangles, holds one piece
where its eight faces, three equations in three unknowns each, hold
exactly two solutions, each isolated by Krawczyk (a face piece is first
cleared by the mean-value form along the coordinate axes and each
chart's normal), and an end is reached where the slice through it holds
a solution or a box about it, `ε/8` per axis at that axis's chart speed,
holds one on its boundary (`ssi/four.rs`). At rest the edge certificate
reads each chart's image of the carrier from the one image function
(below), writes the two on the union of their knots so the chain is one
list of spans, decides each interior sample's two normals transversal,
and certifies the pair with this tube (`edge_nurbs::nurbs_pair_limbs`). A plane,
sphere, cylinder or ring torus beside one spline chart is certified at
rest through one door (`edge_nurbs::residual_nurbs_limbs`), on the wall
pcurve's chain and the chart form above. Each interior sample's two
normals, the partner's at the wall's foot (a curved partner's gradient
there) and the wall's own, are decided transversal at the shorter of the
extent and either surface's curvature radius there. The wall's image of
the carrier is the wall's pcurve row, from the one image function the
pcurve mint and the trace also call. Limbs 1 and 2 on a spline chart
are that row's certificate. An image whose refinement reaches its cap
is to end as a cap reached, never as a refusal of the edge (Ev, PR
8918): that rule is decided and not built
(`work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`), and
until it is, the cap refuses as below.

**A spline wall's image of a carrier is one function** of the carrier,
the wall and the band (`carrier_image::carrier_image`), and reads
nothing of the edge's other surface: the same beside any partner, and
for an arc that ends at a node.
A row known in advance (a side of the wall's net) carries its side's
own line on the wall's chart as its pcurve, and nothing images it.
It is the wall's foot path of the carrier, interpolated on the
carrier's own knots at the carrier's degree and no lower than cubic,
the knots graded toward a node included; a periodic spline is imaged on
the knots of its clamped view over the span, the net its certificate
reads; a closed form (a line, a conic, a spiric) has no knots and takes
a fixed uniform chain. **A carrier's knot vector is
the chain its certificate is built on.** The image takes a knot only where its
measured miss of the foot path exceeds its share of the band: at the
middle of the span that misses, or, where the path crosses a knot line
of the wall there across which the wall is less smooth than the image,
a break at the crossing (the knot at the image's degree, so its own
control point stands on the line). Past a fixed number of rounds or
knots it refuses, whatever the miss then reads, carrying the last
round's sampled miss in limb 2's words: a reading, not a bound. That
refusal is the interim the cap rule above replaces. **Nothing is stored to pick the path and no caller passes a start.**
The path is entered at one point of the carrier, a function of the
carrier alone: the middle of a spline's knot domain, the middle of a
periodic spline's period whichever interval of it an edge spans, and,
for a closed form, which has no domain of its own, the middle of the
interval asked for. There its foot is the wall's one chart point within
the band of the carrier, by an inversion that answers every such point
(`geom::NurbsSurface::invert_within`: the wall is subdivided and a
cell discarded only where its control hull is farther than the band);
the two chart points of one point of a seam are one foot.
From there it is followed both ways, each foot Newton's from the last
and never the wall's nearest point found afresh, and each within the
band of the carrier, decided as limb 1 decides a foot, or the step
halves. The miss is read against the path's own foot, continued from
its neighbour, never against a foot searched for from the image. So
the path stays on the sheet of a folded wall it was entered on and
reaches a seam from the side it came by. A carrier with no point of
the wall within the band, on any sheet, refuses typed as off the wall
there, with the wall's distance; several points farther apart than the
band at the entry refuse as an ambiguous branch, which is read at the
entry alone
(`work/sectarms/a-wall-image-reads-its-branch-as-unique-only-at-its-entry.md`).
A path pressed against a side of the wall's rectangle is accepted while
the carrier is within the band beyond it, and where the image would
miss the corner the path has at its landing on the side, the image
breaks there. A seam is not crossed: a carrier that passes a seam by
more than the band refuses typed as crossing a closed side. The rule
decided for it is the chart's cover, in which the image would break
where the path crosses the seam, its foot on the seam line, and the
certificate would charge the seam's closure gap; that is not built,
since the projection is clamped to the wall's rectangle and limb 3's
boxes are cut to it
(`work/sectarms/a-wall-image-does-not-cross-a-closed-side-in-the-cover.md`). An edge that ends or starts on a seam,
or runs along one, keeps one image, on the side it runs on. The pcurve mint's rim arms place an edge's end through the same
inversion and offer each chart point it answers to the iso
certification. The trace's
certificate, the pcurve mint and the edge certificate at rest all call
this function, on one chart operand: limb 3 reads the wall's chart on
its own cells, and where that refuses, on the certificate's grid
(`ChartedNurbs::certificate_grid`), the same two steps in a trace and at
rest. So rest re-derives a trace's certificate bit for bit from the
carrier alone, at the scalar the trace ran at: the image is one per
scalar, its feet and knots placed through that scalar's own reads, so
the `f64` and `Interval` images of one carrier are one curve to the band
and need not hold the same knots. On a spline pair the two charts'
images are put on one list of knots, the union of what each asks
(`carrier_image::carrier_images`), so a pair's image of a chart is the
function's value refined onto that union: the same curve in the chart
as the image taken on that chart alone, to rounding, and not the same
control points. A stored pcurve is the function's value remembered: the
value itself for one wall, the value on the union for a pair. An image is evidence: limb 2 bounds its distance from the
carrier on the wall's knot rectangle, and holds the image to the
rectangle, since past it the composite reads the boundary cell's
polynomial extension (`ssi::certify::chart_domain_limb`: an escape in
the band is added to the bound, one past it refuses). A pcurve row's
check 4 holds its fitted image the same way. The image function's own
images lie in the rectangle, since a control point its interpolation
puts past a side is put on it and the cost is read with the image's
miss, so the hold is read on images the function did not make. The certificate records the tube
by kind, a radius in metres or the per-axis chart pad (`SsiTube`), and
the exhaustiveness accounting banks exactly the region it records.
On the ℝ³ arm the tube and the pad are two claims about one carrier.
The tube is the widest rung whose cover proves one arc, and the
accounting reads it. The narrow rung is the narrowest whose own cover
is a graph and proves one arc, read from the ladder's floor up; no
trilean decides its margin, since a zero-free enclosure and a one-arc
proof are certified at any size. The carry asks it of each branch it
carries, and no other reader does, so a search nobody carries and an
edge at rest record none. A marched component's pad is the narrow
cover's reach, read box by box, the farthest a box of it stands from
the carrier; an open arc, which runs on past its carrier's ends inside
the tube, reads the tube's first and last boxes with it. A loop's
winding is read over the narrow cover too, whose boxes meet only their
neighbours. Neither cover is stored: it is a function of the carrier,
the pair and the rung, and a reader re-derives it by the one function
limb 3 proved over, at the box count the certificate recorded for that
rung or not at all (`ssi::certify::counted_chain`), so the region
banked is the region proved.
A component outside the chain is C3's exhaustiveness obligation, a
separate theorem. Refusal
is typed, never a retry loop, and one rule decides the chosen rung's
transversality enclosure: its near end past the band proves the tube;
the whole enclosure inside the zero band refuses as a sliver
(`SsiError::TubeStraddles`, naming on the ℝ³ arm where its narrowest
rung's cover stopped), two branches passing within the band of each
other, a genuine sliver of the operand pair at this tolerance (F6); and
anything else escalates (`SsiError::CertificateEscalated` on the tube):
a near end in the escalation band under `ssi_tube_transversality`, and
an enclosure that holds zero or reaches past the band from inside it
under `ssi_tube_transversality_straddle` and its ends' row, F6's ladder
speaking. An enclosure that holds zero proves no bound, so it is never
read as a margin of zero. A pair that reads two points can straddle
where the surfaces cross cleanly, since the range of two independent
gradients over a box is wider than the crossing's own; the cover's
halving narrows it with the box, and where the stop rule ends that
first the enclosure is decided the same way, as is the enclosure's own
slack. Hull bounds are an entry requirement: no schedule-max-only
certificate ever reaches an at-rest body, and the tube is required for
every fitted `Intersection`, not only where several branches were found.
The witness is `carrier(mid)`, minted from the cache the schedule sees.

**A check's name is the taxonomy's to say, not a rendering each sentence
picks.** `CertCheck` carries a `Display` on its declaring row, written
as an exhaustive match so a check the taxonomy gains has no word until
someone writes one, and `CertifyError`'s three check-naming arms render
through it. Each word is the phrase a person would write ("the
touch's between-samples bound"), not the variant identifier: these rows are
not doors anyone calls, so the identifier buys a reader nothing that the
typed field does not already give a program, and every neighbouring arm
of the same `Display` is English prose. The word also carries the KIND
of quantity the check meters, because the sentence cannot: not every
check that reaches the definite arm meters a residual (a sup bound,
`CertCheck::bounds_a_miss`; a parallelism defect), and the exhaustive
match is where each one's kind is written. The
censuses beside the taxonomy hold the words apart and hold each away
from its identifier: two checks saying one phrase makes a refusal
ambiguous about what it refused, and a phrase that IS the identifier is
the rendering this contract replaced.

### Surface–surface intersection

**C3 — March, then certify; the stepper is trusted for nothing.** No
per-step predicate can prove "no other branch within reach" from local
data, so none is asked to. `ssi/march.rs` is a candidate generator
(Hoffmann §6.2: third-order local approximant from the underdetermined
jet system solved by SVD, Frenet choice of free coefficients, Newton
refinement; all f64, libm-only, fixed iteration order). Each side
enters the section through the one exact description it has: its
implicit residual where it has one in metres (plane, cylinder, sphere,
cone, torus), else its chart (NURBS). The pair is one system on
`ℝ³ × ∏ Dᵢ`, the point eliminated wherever a chart side exists, so the
trace shape is decided by the sides: two residuals, an implicit pair in
ℝ³ (2×3 SVD; `cylinder_sphere_ssi`); a residual and a chart, one
equation `f∘S = 0` on the chart's knot rectangle (1×2); two charts, a
parametric pair in ℝ⁴ on `G₁(u₁,v₁) − G₂(u₂,v₂) = 0` (3×4 SVD;
`ssi::Section`), from which the 3-D curve and both pcurves fall out as
projections of one traced object on one shared parameter. The trace's
**domain** is the compact part of its state space: a chart side
contributes its knot rectangle; two residual sides have no compact set
of their own, so the pose's ball where one is proved, cut by the
operation's region, bounds them, and the region alone where none is. No face's trim sizes a domain. A
component is closed, or ends on the domain's boundary (a rim end on a
rectangle's side, or a cut end on the region's), or ends at a node. A branch jump is a certificate refusal. The
stepper guards the step where it mints it: no step is longer than the
march domain's diagonal, and a march speed that is not positive and
finite, a step that is not finite or does not move the state
(`SsiError::StepUnusable`), or one that collapses into the band
(`StepCollapsed`) refuses naming the speed. The step's rungs read the
curvature at the step's start against ε, and no extent caps them. Each
step's first try is at most twice the last step kept, and a try is kept
where its predicted state's residual is at most ε plus the settle
tolerance; a try whose end leaves the domain (the wall's rectangle, or
the caller's ℝ³ slab) has its midpoint, and its last predicted state
inside the domain, on the locus to the same reach instead. Otherwise
the step halves and predicts again, down to the band, where
`ssi_step_progress` refuses. Every try, kept or halved, counts against
`SSI_MAX_STEPS`, and a step whose halving would pass it refuses there.
The residual test and the restart set how many samples the march gives,
with the rungs; the certificate decides how many more a carrier gets:
where limb 1 or 2 refuses the fitted
carrier, definitely or in band, on a margin that is not poisoned, it
names the spans it refused, every gap between samples that a refused
span meets is halved with one gap on each side of it, the new sample
settled onto the locus wherever it settles, and the carrier is refitted
and certified again (`ssi/refine.rs`). A midpoint that does not settle
is read by the march's transversality decision at the gap's chord
midpoint, the state Newton started from: in the band the surfaces are
near tangent there (`SsiError::TransversalityBand`), undecided the
decision escalates (`SsiError::Escalated` on `ssi_transversality`), and
either is the refusal, with the clearer angle's lever; clear of it, the
gap is one refinement cannot halve. Where the refused residual stops
falling over two consecutive rounds (two definite margins, the later no
smaller, or two in the band, whatever their values), limb 3 is asked
once of the carrier, and its refusal stands: a carrier across two
branches is one no halving answers. The door that returns an
uncertified triple does not ask it, and refines as long as limbs 1 and
2 locate a refusal. A gap is halved only while half
of it clears the
band, and no round gives the branch more steps (gaps between samples)
than the march may take (`SSI_MAX_STEPS`, one wall per branch on its
steps, whether marched or split by refinement: a named resource wall
like the cell budget, not a derivation); where refinement can go no
further, the certificate's refusal stands, naming where refinement
stopped (gaps whose half falls in the band, midpoints that did not
settle, midpoints that settled outside the domain) and the limb and
margin each earlier round refused (`SsiError::RefinementExhausted`). At
the wall, a refused residual that stopped falling over the last two
rounds ends in the tolerance as the arithmetic's floor; one still
falling ends as the curvature-held march's does.
A certified branch is not refined for its tube. The tube's rung is the
whole chain's, and where a chain box is wide against a rung limb 3
halves its own cover of the carrier (C2), so the samples a branch was
certified on are the samples it keeps.
Before any march, the
plane × NURBS lane decides its own domain boundary, the wall's knot
rectangle, against the plane, one side at a time (`ssi::boundary`: the
plane's form along one boundary curve of the wall, as a curved
partner's is read). A side
either lies within the band of the plane, or meets it at isolated
crossings, each found to the sweep floor and decided transversal along
the side, or refused as a graze, the locus tangent to the side, naming
the side (`SsiError::BoundaryGraze`). A side within the band is
decided over a strip beside it where the wall's slope across it is
one-signed. A side whose own distance from the plane is decided Zero
(D4: within ε it is zero, so its sign is never read) is a `Side` region
where the locus is coincident with it (below), whichever side of the
plane it stands on, and where a strip whose rung spans the band (radius
at least Kε) is clear of the plane, which holds no zero to stand apart
from it; where the least cover distance, an upper bound on how far the
strip's zero set lies from the side, is in band, the side and that
zero set are read as one coincidence, refused as one
(`SsiError::SideCoincidence`); where that bound is past the band,
nothing is certified apart, and the side's own crossings decide it.
Otherwise, nothing where the strip is clear of the plane (its plane
distance one-signed and the wall moving further that way inward; a
piece of the side whose Bernstein hull straddles zero is halved until
one-signed, the side reads in band at opposite signs or a halving that
does not narrow a hull, and it refuses past its halvings,
`SsiError::SideSignBudget`), a `Side` region where the locus is
coincident with the side (below); where that
slope does not clear the band the surfaces may be tangent along the
side, and it refuses toward C7 (`SsiError::BoundaryTangent`); where no
strip has it one-signed, or none holds the locus's certified zero set
inside it, the side's own crossings decide it. A corner within the band
on no side decided over a strip is classified by the plane distance's
two inward partials over a corner cell: a branch starts at it where
they are of opposite inward sign; where they are of one sign the locus
leaves the domain there, and the corner is a `Corner` region where the
locus is coincident with it, nothing where the corner's distance, in
band and not decided Zero, has that sign too (a corner decided Zero is
never read by its sign, and its clear cell is a `Corner` region), and
otherwise no region, its roots ordinary crossings.
In the band the
pass does not pick a side: a region asserts no topology. A `Corner`
region certifies that its cell's solution set is at most one arc lying
within `reach` of the corner, a `Side` region that its strip's solution
set lies within `reach` of the side. A region is reported exactly where
the locus is coincident with its corner or side: its certified zero set
stays inside its cell, so an arc in it ends on the domain's sides, and
is certified to lie within ε of the corner or side, its `reach` that
certified distance plus ε. Otherwise no region is reported, and the
roots decide, the arc traced between them as any branch is. A side
whose strip holds the locus's certified zero set but not within ε of it
keeps its interior roots, each decided along it, and leaves a root at
one of its corners to the other side through that corner; a corner
both of whose sides are such is classified as a corner on no decided
side, and their roots there are its. On a wall narrower than the
widest strip every side within the band whose slope across it clears
the band is such a side, its strip the whole domain. A reported
region's cell holds no zero beyond its certified zero set, so a root in
the cell is the region's, and every other root is kept. Whether a
vertex lies on a face stays the
consumer's decision, and the exact empty answer stands outside the
domain. Every root is settled onto both surfaces, or refuses
`SsiError::EndNotOnLocus`. The crossings are the only ends a branch has
on this lane, and between them the simplest candidate is tried first:
from a crossing, the Hermite cubic to the nearest crossing not yet
used, through their tangents, one span exact at both ends, its two
states taking the march's transversality decision. Where anything
refuses it (that decision at either end, the march tolerance, or the
certificate), a march runs from the crossing to the unused
crossing on the side it leaves, the one nearest where its last step
meets that side, its step the curvature's against ε, the carrier's and
the bend of the branch's own chart path alike, kept by its residual as
every step is; a
march that leaves where no crossing matches refuses as the march's
limit (`SsiError::CrossingUnmatched`). The march runs on the wall's
chart, so it ends only at the knot rectangle. The ℝ³ lane still ends an open
branch at the caller's slab by its boundary search
(`ssi_branch_open_end`), and the slab is not
geometry (`work/ssiedge/ssi-r3-slab-is-not-geometry.md`). Neither candidate
is trusted, its pairing of crossings included: the certificate decides
each on the chart lane, so limb 3 proves its tube one arc in the knot
rectangle, and a cubic to another branch's crossing either leaves the
locus, which limbs 1 and 2 refuse, or holds more than one arc in its
tube, which limb 3 refuses. The Hermite is one span, not a polyline of
samples, so refinement has nothing to halve in it: a refused Hermite is
marched, and the march's carrier is refined as any is. The fit is given
the cubic's four samples where the march gave fewer, by halving gaps at
their midpoints settled onto the locus, read where they do not settle
as refinement reads them. Where nothing halves and every gap's half
falls in the band, the polyline is a sized refusal in its length
(`SsiError::ShortBranchUncertified`), naming the lever of what bounds
the branch, the wall or the caller's slab. Otherwise it stops with
nothing to halve, counting what each gap's midpoint did: on the ℝ³
lane as `SsiError::RefinementExhausted`, the slab's limit as its
refusal (`SsiError::TraceUnresolved`), on the plane × NURBS lane as
`SsiError::MarchShortOfFit`, the march's limit. Where neither candidate
certifies, the march's refusal stands, with two exceptions. Where the
march's own states were too short to halve, their sized refusal
carries the Hermite's. Where the march refused for want of step, its
step in the band, the Hermite's refusal on the transversality decision
at an end stands where it refused there (the march refuses at its own
first state as the Hermite does at that end, so the Hermite refused at
the far end, which the march never reaches). Otherwise a branch whose
ends' distance over five falls in the band (`ssi_short_branch`) is the
sized refusal in that distance, carrying the Hermite's; a longer one
may be long and the step is the short quantity, and the refusal is the
step's (`SsiError::MarchStepInBand`), carrying the Hermite's, its
levers the bend and the tolerance below which the step clears the
band. The extent sizes no realized
step; it is the point decisions' clamp, the region decisions' lever,
the seeding floor and the tube
ladder's widest rung.
Exhaustiveness is an in-op obligation (`ssi/exhaust.rs`): every cell of
the bounded domain is *excluded*, *accounted* or refined. A cell is
excluded where an implicit residual is bounded away from zero by
enclosure; the boundary pass's mean-value enclosure of a strip or
corner cell the plane misses counts too. On a cone cell that reaches
the axis or the apex's plane the quadric `cos²α·ρ² − sin²α·h²` is read
instead of the residual, since it has the double cone's sign. A cell
is *accounted* where it is contained in a found branch's tube or in a
boundary contact's certified region. Any other cell is refined down to
the named floor, where the op refuses
`SsiError::ExhaustivenessInconclusive`. Where the pose counts the
section's components (C5), exhaustiveness closes by that count: the
march, seeded at the counted witnesses (an open arc's lies between its
two cut ends), returns certified branches matched one to one to the
count, each counted cut end the end of exactly one branch and each
witness on exactly one branch, else a desync; the cell
sweep runs where no pose counts. For a pair with a ruled side (a
cylinder or cone against a plane, cylinder, cone or sphere) the count
is the ruling sweep's, and a `debug_assert` re-derives it: each cell of
the ruling angle has its rulings' meetings with the partner (the roots
of a quadratic, in closed form) outside the domain the march ends at or
inside a found branch's tube (DESIGN's error taxonomy, row 5). Each floor is minted once over
the domain it bisects (`SweepFloor`), and a floor that domain cannot
resolve refuses `SsiError::FloorUnresolvable` before any sweep runs:
one that is not a positive finite width, or one narrower than the
finest cell bisection can cut at the domain's largest coordinate. On
the chart lane the refusal names the rate that crossed the floor, so
the cell budget never answers for a floor no cell can reach (an
attainable floor can still spend the budget by cell count). Before
any of it, every SSI door refuses a domain whose centre is not finite
or whose half-extent, feature extent or floor scale is not positive and
finite (`SsiError::DomainUnusable`). The receipt and that refusal
state their lengths in the units their own lane subdivides in and carry
an `ExhaustLane` saying which — metres on the ℝ³ lane, chart units plus
the certified `SupSpeed` that crossed them on the chart lane — so metres
come from `floor_meters()` rather than from a caller holding the rate.
The op does not return until every branch is found or it refuses; the
subdivision doubles as the seed generator, so finding never depends on
luck. Closure of a trace and loop
topology are named trileans on parameter-space distances. Near-tangential
configurations refuse toward C7, each decision by what it reads. A
decision at a point reads `sin θ · min(ρ, E)`, its arm from
`ssi::point_arm`: `E` the extent, and `ρ` the reciprocal of the larger
principal curvature of either surface there, read from a chart's
first and second fundamental forms (`shape_operator`) and from an
implicit form's Hessian (`implicit_max_normal_curvature`), a plane's
being zero; no
chart's parameter lines enter it. The point decisions are the march's
states, a Hermite candidate's two ends and refinement's unsettled chord
midpoint, which refuse `SsiError::TransversalityBand`, and the at-rest
per-sample check of the spline lanes (`residual_nurbs_limbs`,
`nurbs_pair_limbs`), which refuses
`PlaneNurbsRefusal::NotTransverse`; each names which of `ρ` and `E`
its arm was (`PointLever`). A decision over a region (the boundary
strip, and limb 3's tube on both lanes) reads the certified least
`sin θ` over it, levered by `E` alone.
The NURBS × NURBS lane is one complete operation, the full solution
set over the product of the two knot rectangles, read through a handle
(`ssi::Section::of`). Its boundary pass runs once per handle, at the
first reading that needs its crossings: each side of either rectangle
is a face of the product, the other surface against that side, and the
pass walks all eight faces as limb 3 walks a box's
(`ssi::four::face_roots`), each solution it isolates settled onto both
surfaces with its face's coordinate held, or refused
`SsiError::EndNotOnLocus`; those are the crossings, the only ends an
open branch has. The lane reports the two boundary regions the
plane × NURBS lane does, each built from a solution handed to the
reading as known, because the lane has no parameter inverse to find a
side's image on the other chart:
- **A `Side` region** comes from a shared row: a row of both charts
  that the caller hands in with its two certified images. The region
  is the row's cover, a chain of boxes along the row, each wide enough
  across it to hold the accounting floor's cells beside it, over which
  the pair's crossing reading (`graph_margin`, `ssi::four::row_cover`,
  `row_crossing` at that width) is zero-free. Each slice across the row then holds at
  most one solution, so no closed loop lies in the cover; where the
  row is an exact solution, it is that solution. Its cells are
  contact cells in the accounting.
- **A `Corner` region** comes from a shared vertex at a corner of both
  rectangles. The reading certifies the crossing reading zero-free
  over the corner cell, and reads the signs of the direction the
  section runs along there, as the plane lane reads a corner's
  inward partials. Mixed signs make every arc in the cell monotone
  in all four coordinates, so no arc closes in the cell, which is a
  contact cell; uniform signs make the corner a crossing where a
  branch starts.

A face the walk does not resolve within its pieces and that no handed-in
row or vertex covers (the section touching or running along a side, or
through a corner, of either rectangle) refuses
`SsiError::PairBoundaryUnresolved`. Its two readings are one contract. `branch_at(seed)` settles the seed's feet on both charts
onto the section by Newton (outside either rectangle it refuses
`SeedOffDomain`; where the surfaces are tangent, by the march's
transversality decision); a seed inside a tube already certified is
that branch, any other is traced to the crossings it reaches as an
interior seed is, fitted, refined and certified, and the answer is the
branch whose certified tube holds the settled seed, or
`SsiError::SeedOutsideTube`. What is proved is that the answer is
the branch through the state Newton settled on. Newton's convergence to
the component nearest the seed is not proved, and the tube check does
not catch a seed that settled onto another component (the branch is
traced through the settled state, so its tube holds it); a seed far
from the section gets whichever branch Newton reaches, with no distance
gate. The backstops are the caller's: the offset door's seed lies
within `d / sin(φ/2)` of the moved seam, and a wrong branch
disagrees with the edge's moved vertices (`VertexDisagreement`). `all()` traces every open branch between the
crossings no certified branch already ends at, every closed loop from
the pair lane's seeds (cells of the product whose two charts' boxes are
not certified apart, at the seeding floor), and accounts every cell of
the product, excluded or inside a tube, at the accounting floor, in
chart units at the fastest of the four chart speeds
(`exhaust::account_pair`). Exhaustiveness is `all()`'s obligation.
The residual × NURBS lane, a plane, cylinder, sphere or ring torus
against a wall, is read through a handle of the same shape and contract
on the 1×2 trace (`ssi::ImplicitSection::of`; `plane_nurbs_ssi` is its
`all()` against a plane): its state is the wall's `(u, v)` and its one
equation the partner's residual in metres along the wall, the partner
read through its canonical form (`ImplicitForm`; the plane's is its
distance). Its boundary pass, the side-by-side pass above, read on the
partner's form, runs once per handle at the first reading that needs it.
`branch_at(seed)` settles the seed's foot on the wall as the pair lane
settles its feet (outside the wall's rectangle it refuses
`SeedOffDomain`), and what it proves, and its backstops, are the pair
lane's. It answers what holds the settled seed (`ssi::SectionReading`):
a `Side` or `Corner` region the pass reported, or the branch whose
certified chart tube holds it. `all()` traces every open branch between
the crossings no certified branch already ends at and every closed loop
from the lane's seeds, and accounts every cell of the wall's knot
rectangle, excluded, in a tube, or in a region. Its branches carry the
wall's pcurve and none on the partner, which has no chart there, as an
ℝ³ branch carries none; the uncertified door
(`trace_plane_nurbs_uncertified`) returns the plane's pcurve too, the
carrier's exact affine image on the plane's chart. Its limb 3 is the
chart tube read against the partner's form, `∇f·S⊥` over an upper bound
on `‖∇f‖` (`ChartPhi`), and its seeding and accounting exclude a cell
where the form over the wall's box there is clear of zero.
Hoffmann §6.5's tracing through singular points is deliberately not
adopted. Subdivision is recursive bisection with a linear scan over
tubes; the C10 tree is not wired in.

### Pcurves

**C4 — Pcurves are per-half-edge certified caches, certified in metres
through the map.** A *pcurve* is an edge's image in a face's `(u,v)`
chart. Its home is the half-edge (`Body::pcurves`, a
`SecondaryMap<HalfEdgeKey, PcurveCache>`): a row is the edge's image,
a function of the edge and the chart alone, plus the half-edge's
**joint element**, the integer (whole periods, a torus's second period,
a sphere's twin bit) that carries its image onto the end of the
half-edge before it in its loop. A joint on an analytic singular set
(a sphere pole, a cone apex on one nappe, a spindle torus's point)
stores the pole rule's decided element, the turn on the face's side,
so the lift runs on through the singular point as the face's boundary.
A joint whose element cannot be decided past the band (a spline chart
whose net's own stretch is undecided in either channel, or a singular
point where the pole rule does not decide) is a typed refusal at the
door that makes it. Every stored element records a decision.
The element is the record of the joint decision (`decide_joint`), made
at the door that makes the joint: a reader of a finished body reads
the record, and a reader mid-operation runs the same decision without
storing it.
On a periodic channel the image is placed over the edge's span in the
chart's principal window, so where a carrier's parameter happens to
start moves neither the stored image nor any joint element. A chart
coordinate is a coordinate in the chart's cover and never wraps. An
angle read off the geometry becomes one only through a stated
reference; an azimuth's is the side of the principal window's cut line
its direction lies on, decided in metres (`pcurve_chart_cut_side`), so
the read jumps only across the band of that line at the window's start,
on its angle-0 side, a band as wide in angle as the band is against the
direction's length. For an arm whose phase is the direction's angle that
is the window's own cut. For an arm whose offset moves the angle along
the edge (a parallel, a rim, a focal section, a torus tube's `σ·m`, a
Villarceau `t0`) it is a generic angle no corpus direction is on, and
placement's marks name the copy either way. A sphere's latitude is read
the same way in its own window, `(1 − π, 1 + π]`, whose cut is generic
for the latitude read too: a far-half meridian reads its polar angle
anywhere on `(π/2, 3π/2)`, so the cut cannot be `atan2`'s at `π`.
Every whole-period question uses the channel's own period, which the
chart owns: by renaming where no reader tells the copies apart,
through the marks where one does. No whole-period integer is read off
a value.
A loop's lift is derived by summing elements from its `first`, so no
stored byte depends on which half-edge is `first`. A seam edge has both
half-edges on one surface with one image and two joint elements, so no
coarser key works; this holds on every closed channel, each with its
own period (τ in azimuth, a torus's τ in its second angle, the knot
domain's length on a spline net decided closed in that direction). Its parameter *is* the carrier's
`he_plus`-forward parameter; traversal sense per face is derived, never
stored. `PcurveCache::certify` is the only constructor. The certified
statement is `|S(P(t)) − C(t)| ≤ ε`, a 3-D displacement over the whole
edge, bounded by an envelope whose own statement the certificate names
(`EnvelopeStatement`, whose variants carry their own derivations).
Where `S ∘ P` has a closed form, the envelope alone is the certified
statement: it bounds the displacement over the whole span, spelled in
the carrier's own coefficients so that a minted row's identity is a
theorem rather than a trig round trip, and a sampled check adds
nothing it does not already prove. For `Pcurve::Harmonic` (both sides
in `span{1, cos t, sin t, t}`, so a corruption hiding between samples
is unrepresentable) that spelling is the carrier's incidence with the
chart (centre on the axis, radius, orientation, axial line, per chart
arm, and the chart frame's rounding, `Frame::rounding`) plus the
stored image's fidelity to the image `certify` re-derives from the
carrier, metered through the chart's stretch; the shared schedule is
then the closed-form tables' cross-check, run on the point lane (the
f64 witness replay, the `Witness::Inexact` scalars) and as a property
test of `chart_image_harmonic ∘
chart_pcurve = carrier_harmonic` over the covered classes, not in a
certificate over a parameter box. Where no closed form exists, the
image is the one the chart holds exactly. A fitted image on a NURBS
chart is bounded between the shared schedule's samples by hull bounds,
whatever the carrier's kind: a spline carrier enters the composite as
its own net, a line as its degree-1 net, and a circle, ellipse or
spiric as a per-span enclosure in certification arithmetic (C9).
On an analytic chart, a carrier with no closed-form image (a spline
carrier; a circle or an ellipse on a sphere, cylinder, cone or torus,
or a line on a cylinder or a cone, that the chart's class readings do
not show one of its own) stores the *projected image*, the
chart's own inverse applied to the carrier, `P(t) = ψ(C(t))`: the
carrier written in the chart frame (a net, a conic's harmonic form
`c + a·cos t + b·sin t`, or a line), plus a partition of the span into
pieces that each stay in one `atan2` sector. Its channels are the
chart's one reading of a point's coordinates (D3; `geom::ChartChannels`,
the table `geom::ChartInverse::point` reads), each angle named on its
piece's branch, which the sector condition decides at derivation, so
evaluating the image decides nothing. On the plane it is the
carrier's net mapped through the affine chart; on the cone its second
channel is the coordinate of the carrier point's foot on the
generator. `S(ψ(x))` is the point of the chart nearest `x`, so the
envelope bounds `|S(P(t)) − C(t)|` over the whole span as the
carrier's distance from the chart (the composite of the chart's
implicit form along the carrier, in metres through a per-span lever),
plus the stored net's fidelity to the re-derived one through the
projection's Lipschitz bound and the frame's defect; per piece, the
sector condition is decided, and a span reaching a pole or the apex
refuses. Every condition is decided over the pieces and spans the
edge's own interval overlaps: the net's geometry past the edge's ends
is not the edge's. The period gate reads the image's sweep on a cover
finer than its pieces, graded toward its two ends, so a whole turn
certifies and a sweep past one refuses. The row reads no mate surface: an intersection carrier's
uniqueness tube is the edge's certificate (C2), not the row's. No
UV-space tolerance appears in any certified statement; the chart's
stretch is the lever arm. A row certifies against its carrier and chart alone, on one branch (a τ jump
is unrepresentable in `Harmonic`'s `α + β·t`, and the projected
image's sector condition refuses one); no caller's window enters
it. On a periodic chart a harmonic image's winding is structure the
row stores, never decided in metres: the row holds its windings (`β`,
and `σ` where the second channel is an angle) as the derivation's own
values, `certify` compares them with the image it re-derives exactly,
and the image's sweep is the carrier's own span, which the edge
certificate decides at the carrier's rate. The envelope is the row's
one statement in metres. A row is its placed image: a lifted copy is
the row together with a deck element and is never certified again.
The face's rows lift its loops, and `topo::pcurves` certifies the
loop: at each joint the walk decides the deck element (the whole number
of periods on each periodic channel, and on a sphere the involution
twin) as an integer, by the half-period marks read outward from zero,
however many periods that is, with no cap and with
half the step to the next point of the joint's orbit as room: half a
period on a cylinder, cone or torus, and a quarter period on a sphere,
whose twin sits half a period over in azimuth. Where two points as far
from the axis as the joint's chart ends can be (the vertex's distance
less the two ε that bound each end) and that half step apart in azimuth
are farther apart than the joint bound, the integer names the joint's
own orbit point; nearer a pole or a narrow cone's apex it may name
another lift of the same point. The joint's
3-D coincidence is not decided again in the chart, since it follows
from the two rows' envelopes and the edge certificate's pinning of each
carrier's ends to the vertex. A loop's winding is its elements composed
once around, read off the invariants a change of starting half-edge
leaves alone: off the twin, at most one period on each periodic
channel; through the twin, an odd number of half turns of azimuth, at
most three, and no bound on the second channel, whose periods are not
such an invariant there.
A closed chart polygon is built only where the winding is zero and
every joint's integer was decided with room past the joint bound. A
vertex on the chart's singular set (a sphere's pole, a cone's apex) is
decided as 3-D incidence of the vertex on that set; a chart with no
singular set decides nothing there. On a spline chart,
where a net can fold and a 3-D coincidence does not name the sheet, each
joint also states its chart-space gap. Planar faces store nothing; `chart_pcurve` derives on
demand. On every other chart the row is mandatory at rest: every
half-edge of the face stores its certified row, and tier 3 reports a
missing row as a finding, saying why it is missing by re-deriving the
face (never minted, or the derivation refuses), and re-certifies every
stored row, a half-minted face's included. A topology door may drop
rows mid-surgery; every public producer ends with a full mint, so
validity is judged on what the producer returns. Every class of carrier
a chart can hold has a route into a certified row, and a face no route
covers refuses at the producer rather than reaching rest uncached.
A closed-form class gate is a lane choice (D3): in band or definite,
the carrier takes the general lane, its projected image, whose
certificate does not rest on the class; the closed form is taken only
where the class is shown, and a pair whose general lane is not yet
written refuses "not yet". Those pairs are: a
line within the band of a sphere or a torus, which hold none; and
every carrier on a spindle chart. Whether a line is a ruling of a
cylinder or a cone is one reading (`ruling_miss`), shared by the mint,
props and the boolean: the line's greatest distance over the edge's
span from the ruling, in metres. The ruling is anchored where the
closed form places its image: on a cylinder, the ruling through the
line's origin; on a cone, the generator through the apex that the
line's anchor names, whose distance is that form's whole miss. The
cylinder's meridian form images the ruling at the chart's radius, so
its class gate adds the origin's radial gap, and a Zero there is the
form's own miss. A reader
that images nothing anchors the line at its span's start. Whether the carrier lies
on the chart at all is a residual, not a class gate: a definite miss
is a contradiction between what the edge states and its geometry,
ended by the door that reads it (D4 ¶1 (iv)), and a read in band, at a
pose or undecided, ends in the decision's lever at every door. Which
sketch entity an edge came from (`EdgeAuthority`) is provenance, and no
ending reads it. A
carrier whose route refuses (a spline or a conic whose projected image
reaches a pole) refuses at the producer like any other refusal: no
class goes unrouted, so the exemption excuses only a scalar that holds
no certified lane, at which a net's projected row cannot read its hull. The
lanes: `Harmonic`, `IsoLine`, `IsoArc`, `Spiric` (the
plane-cap and torus-wall images of a `Curve3::Spiric`, on its own torus
and on that torus's mirror through the cutting plane, data-free and
closed from the carrier's own parameter), `FocalSection` (a conic
whose projection onto the plane normal to the chart's axis has its
focus on the axis, in two instances: a tilted plane×cone ellipse on its
cone, its second channel the harmonic slant, and a Villarceau circle on
its torus, its second channel the tube angle, linear in the parameter;
the azimuth is the projection's Kepler true anomaly, and, as for
`Harmonic`, the envelope alone is the certified statement — the
harmonic closed form of the Kepler decomposition plus its remainder,
drift and frame terms — with the schedule its cross-check), `Projected`
(the projected image above, on an analytic chart), `General` (on a spline
chart; a curve in UV the description states, at the honest fitted grade)
and `Fitted` (on a spline chart, at the same grade; a fit, which is a
proposal held as its door admitted it, `Real::Admits`, with no values
at a dual: geom-core DL5.3). Carrier-primary
stands: the 3-D carrier is the authoritative machinery and the edge's
parameter stays chart-neutral. A two-surface edge is `EdgeDescription::Intersection { pair, selector }`,
a curve of the pair's intersection picked by a structural selector where
the curve is known in advance (a closed form of the pair, or a curve
chosen in a region of 2-D overlap; stated by a construction, recovered
by an import; certified by its own meter and incidence on both surfaces, each surface's chart-image certificate, the `|S(P(t)) − C(t)|`
statement its pcurve carries) or by a witness where it must be derived
numerically (certified by its transversality or order-k jet margin);
`EdgeDescription::Chart { surface, pcurve,
wrap }` is a locus one chart defines (wraps, iso lines, splits whose two
faces share one surface), with `EdgeAuthority` recording who determined
the locus. Which form an edge between two faces takes is read off its
sides by key alone: both halves on one face is a wrap, two faces on one
surface record are that record's chart, and two records are the pair.
Two records are never one surface at rest, because the act that decided
a coincidence leaves the faces on one record (DESIGN `[coincidence.door]`).
The pair carries a structural selector where the pair's curve has
a closed form and a witness otherwise; a coincidence in band
is refused at the structural act that made the two faces adjacent, and
a rung that cannot decide or a region that does not read refuses typed,
naming the lane. The chart collapse and its fence are
`docs/PCURVE-UNIFY-DESIGN.md`, not restated here. Volume and
area read a face carrying a `General` pcurve through the trimmed
quadrature lane (`crates/topo/src/props/quad_lane.rs`), and tessellation through the
mesher's trimmed path; a rational `General` image refuses typed there,
and the quadrature lane refuses a face under an image of more than
1024 knot spans (`TRIM_IMAGE_SPANS`).

### Dispatch

**C5 — One total kind-pair table, no runtime fallback.**
`intersect::route(SurfaceKind, SurfaceKind) -> PairRoute { rung,
implemented, note }` is an exhaustive match with no wildcard arm, so
adding a `SurfaceKind` breaks the build (D3). "Try closed-form, else
march" does not exist: an arm's rung is a documented decision, and an
unimplemented arm refuses typed naming its routing and what it lacks.
Within-pair degeneracies are trileans run before any rung (axis
parallelism at derived angular thresholds, centre/axis distances against
radii): definitely generic goes to the arm's rung, exactly degenerate to
the closed form, in-band to `SectionError::Escalated`. Equal cylinder
radii, and a sphere's centre on a cylinder's axis, are decided by their
margins like every other coincidence (D10). A pair of analytic surfaces
decides its tangency and coincidence once, on its pose, before any rung,
and every reader (the pair's SSI door, the section value, the section
certificate) reads that one decision: a closed-form margin where the
pose has one, and otherwise the pair's **critical gap**, a certified
sweep of a one-parameter distance between the two surfaces' spines,
never a root formula; in band, it escalates. A pair of a NURBS face and a
surface with an implicit residual `f` (plane, cylinder, sphere, torus;
the cone once that pair has a cone partner form, which its ℝ³ tube
enclosure does not give it) decides its tangency and
coincidence once, in its classification, on the composite `φ = f∘S`
over the NURBS face's knot rectangle, before any march, and every
reader reads that verdict: the hull of `φ` decides apart and
coincident; the boundary pass decides each side (a side the boolean's
records declare is read from them); one regularity sweep of the
rectangle decides the interior, where an isolated critical point of `φ`
with a nondegenerate Hessian and its value decided in the zero band is
a tangency decided Zero (a point touch where the Hessian is definite, a
node where it is indefinite, its arcs ending at it), and a tangency
along an interior curve, or anything in band, escalates. A side of the
rectangle collapsed to one point not decided clear of the partner
refuses at the door, before the sweep, naming the side. The
interior-loop guard's loop-free stage is that sweep's verdict outside
the touches it decides: about a touch decided Zero, `φ`'s level sets at
nearby values within the band are small closed curves, so the sweep's
same-side join exempts the touch's cells, and the touch is the section
there. On a wall with creases (knots of multiplicity at least the
degree) the one sweep reads each piece of the rectangle between them,
each crease line along itself and each crossing of two as a point: an
extremum of `φ` on a crease is a critical point of `φ` along that line,
or a crossing. A pair
of two spline sides (NURBS, or `Approx` read as its fit) is classified
the same way over both rectangles; until that is built, its tangency is
its certificate's (C2). Tangential outcomes (`TangentLine`, `TangentPoint`) are
classification data, refused as carriers. `SurfaceKind::Approx` is its
own kind, and as an intersection operand it is its fit: `(Plane,
Approx)` and `(Approx, Plane)` route to the plane×NURBS arm over
`approx.fit()`, and every other `Approx` pair routes as the fit's kind
does. Nothing is composed into the edge's bound: the fit's distance from
its description is the face's claim (O3, re-derived at rest by O5). Such
an edge's carrier lies within `2ε / sin θ` of the described section
along the wall, `θ` the angle between the two surfaces, the same
conditioning every certified `Intersection` edge already has; that is
stated here and not enforced.
The same rule governs curve pairs. Two carrier spans (a carrier and a
parameter interval) meet through one exhaustive `(CurveKind, CurveKind)`
table. A candidate that names a point is settled against each span by
the point-on-span reading, which composes geom's one-carrier readings
(the point's foot over the span, and whether it lies on the carrier)
with the span's reading of its ends, and decides nothing of its own; a
point is decided off a carrier only on a lower bound on its distance to
the whole carrier. A candidate that names a parameter on each span (a
polished pair, its polish held to the two spans) is read as that pair:
its own gap, and each parameter's place on its span, with no foot.
Line, circle and ellipse pairs are closed forms that solve in one conic's
angle and measure in metres; a
pair with a spiric or spline side is the certified bisection walk, which
is also the closed forms' differential test oracle. A candidate generator's
in-band decision escalates and never prunes, and a candidate admitted under
a `Zero` reading is placed by the exactly degenerate formula, never by the
generic one. Two spans meet along stretches. A *stretch* is a longest
interval of one span which is nowhere definitely off the other; a
*meeting* is a longest interval of one span which is everywhere
definitely on the other, a single point for a crossing or a touch and a
longer interval for a shared run. A touch's meeting is the in-band arc
where two distinct curves stay within the band of each other about one
point of closest approach (the extremum of the one's equation read along
the other); `meet` reports it as a point of that arc together with
the arc, its positional uncertainty, and its kind is a point meeting,
not a run. A reader asking a question the arc can straddle reads the
arc's ends, and escalates where they disagree. A reader of a touch may
read that it exists, its hit kind
and its position within the band, which any point of the arc serves;
whether it crosses, and on which side each curve lies, is the meeting's
kind, decided once by `meet` and never re-read from the curves'
tangents at the reported point. A shared run is one curve over both
spans. Each span's ends are read against the
other span before anything else. A stretch holding exactly one meeting
is reported as that meeting, which takes the whole stretch; a stretch
holding no meeting, or more than one, escalates, since between two
meetings in one stretch the spans are nowhere definitely apart and
whether they are two crossings or one run is undecided. Two curves may
cross any number of times, and each crossing in a stretch of its own is
its own meeting; a candidate nearer a found meeting than the band's
escalation width cannot be decided distinct from it, so it is not read
again.
Its pieces are not thereby cleared: they are cleared by the
candidate's own window, two-sided or one-sided at a span end the polish
is held at, with its curvature bound read over the pieces themselves,
and otherwise the stretch escalates.
A closed form that already holds a meeting divides that meeting's root out
of its equation and solves only for the others. The reader is given no
topology: two edges joined at a vertex meet there because their ends meet.
The reader still takes points, not topology. A caller that holds the
topology names a stored point both edges end on as both spans' end
(`Span::joined`), which keeps the premise true where two certified
carriers' ends stack: each lies within the band's zero of the vertex, so
the two can lie up to twice that apart.
Two curves on one surface record are not a curve pair to this table.
Their 3D gap is identically zero in the model, so a contact decision on
it reads only the construction's rounding against the band. They meet
where one crosses the other's plane, through the curve × face arm for
that curve against that plane (`curve_face::cross`), at a root on the
curve's own section of that plane, read through the surface's chart:
the co-surface arm (`curve_pair::on_surface`), whose plane door
(the pose's plane arm, `curve_face::pose`) shares `meet`'s transverse harmonic
(`pose::height`). Which curve crosses which plane is fixed per pair of
curve families, at write time, by one table in the arm, its *direction
table*, on the transversality rule: the plane is that of a curve whose
plane is transversal to the surface all along that curve, and a meeting
is kept only where it lies on both curves' own sections. A pair whose
curves' planes both touch the surface somewhere along their curves has
its row fixed all the same, and escalates in band there. On a plane
record, and in a sketch plane, two curves both lie in the surface, so
no plane of either is transversal to it: they meet by the table's own
in-plane arms (two lines; a line and a conic by the conic's distance
from the line; two circles; two ellipses), entered with coplanarity
given by the type that holds the pair (two edges of one plane record,
or two segments of one sketch plane) and never read, each candidate a
root in a parameter that is settled by its place on each span. A span
there keeps its ends as its holder has them, a profile's stored
vertices or a face's vertex positions. A curve on a surface is built from chart
coordinates on a surface record: its key, and its surface as stored or
on another chart of it. An edge carries its face's record, and the arm
refuses a pair on two records whichever way it reads the pair. That the
key and the surface are one record's stays the caller's: the region
doors and the sphere cut-in read both off one face, and the planar loop
walk names its own premise for the ray's plane. Every consumer holding
two curves on one surface reads that arm (the region doors' landings,
the sphere cut-in, the planar loop walks' rays against a line, conic or
spiric arc, profile validation's pair pass, the at-rest
ring-against-outer contact reading, the census's pairs on one plane
record), and none hands the pair to `meet`. A pose proves two spans
apart from where each can lie (its cover's distance range from the
other carrier) before a carrier reading in the band escalates, and a
meeting says whether it crosses or touches.
Implemented: plane×plane, plane×sphere, sphere×sphere (rung 1);
plane×cylinder, plane×cone (the parabola and hyperbola in closed form,
each arc minted per window, `ConicBranch::arc`),
axis-aligned plane×torus (its axis-parallel pose off the axis the
`Spiric`) (rung 2); cylinder×cylinder in every pose (its parallel
rulings and its bisector ellipses closed form, every other crossing pose
marched over its ball cut by the region), cylinder×sphere,
sphere×torus, cylinder×torus, torus×torus, plane×torus off the
axis-aligned poses, a cone against an oblique cylinder, a cone, a
sphere or a torus off its axis, plane×NURBS and plane×`Approx`,
NURBS×NURBS and every pairing of `Approx` with NURBS or `Approx` (rung 3);
NURBS (and `Approx` as its fit) against a cylinder, sphere or torus is
classified, its tangency and coincidence decided and its loop-free
verdict read, and where the sweep declines it is read whole over the knot
rectangle on the 1×2 trace (`ImplicitSection::all`, rung 3). The offset door reads
plane×NURBS through `ImplicitSection::branch_at` and NURBS×NURBS through
`Section::branch_at`, each at the old edge's middle. The boolean reads
plane × NURBS and NURBS × NURBS (and `Approx` as its fit) through the
section value (`pair_section`, through its march door), built
from the whole-section reading `all()`:
- each closed branch is a loop component, with its witness and carrier;
- each open branch, `Side` region and `Corner` region is a component
  that reaches its chart's boundary;
- a refusal maps by name, tangency and grazes to tangent, and an
  unclosed accounting to intractable, carrying its cause.

A component that reaches its chart's boundary is not interior to the
face. A point of the rectangle's side that lies in the face lies on one
of the face's pcurves (C4), which is an edge of the face. So the
interior-loop guard clears such a component as it clears an unbounded
one.
A spline × implicit pair is classified before `all()` is read, in the
order above: the hull decides it apart or coincident, or escalates; a
collapsed side not decided clear refuses at the door; the boundary
pass refuses a graze by name and finds where the section ends; and the
regularity sweep's loop-free verdict, every component open with its
ends on those sides (`Components::Reaching`), is the value's, with no
`all()`. The guard clears it where each of those sides bounds the face,
and otherwise reads it whole. Against a plane the hull is the net's
control heights, read at every scalar, the pass is run once and handed
on to `all()`, and where the sweep declines the value is `all()`'s.
Against a cylinder, sphere or torus `φ` is the partner's canonical form
along the wall: the hull is the Bernstein hull of the tensor composite
`f∘S` in certification arithmetic, read through the march door, its
apart on a floor in metres and its coincidence on a ceiling, each
through the form's divisor, the torus read only as a ring torus
(`R > r`), where the divisor's lower bound is positive; the pass reads
`f∘C` along each side as the curve × face table's ring composite and
`∇f(S)·S_d` across it; and where the sweep declines, the value is the
1×2 reading's `all()` (`ssi::ImplicitSection`) on the same pass, each
component listed as against a plane, a branch's witness bracketed in the
wall's chart along `∇φ` until the form's certified sign changes. The sweep decides a cell
it reads neither excluded nor regular, at whatever width, as a critical
point: `∇φ`'s one zero is isolated by the Krawczyk operator on `φ`'s
Hessian over the cell widened about itself, its Hessian's determinant
read for a touch or a node, and its value on a ceiling in metres for
Zero; a point not decided so declines the sweep, as does a cell still
unread at the floor. A section whose decided points are touches alone,
and whose pass found no end, is those touches, each a point component
with its witness and a tangency decided Zero, the reading the guard's
touch arm takes. A node, or a touch beside components with ends, is
read whole with the decided points handed in, as a section the sweep
finds closing about an excluded point is when every critical point is
decided: each point's Krawczyk box, the widest centred on it, up to a share
of its piece, that the operator proves holds its one zero of `∇φ`, is a
region whose cells the sweep reads as accounted by the point and halves
no further, seeding skips and accounting reads, and a march ends on
entering a node's box. The node is listed with its
point (its enclosure within the band, else `spline_node_box`), the
wall's normal, the two null lines of `φ`'s Hessian carried to the wall's
tangent plane and the sector side, each read off the Hessian enclosure
that decided it; each arc end there names the ray whose sector holds
its tube's last boxes (C2), every ray claimed once (else
`spline_node_ray`); a touch beside arcs is a point component with them.
Each arc is carried on to its node: its carrier is fitted through the
march's states and through samples inside the box settled onto the
section, its span ending at the node's point with the named ray as its
end tangent, and C2's tube certifies it to the node.
The boolean reads the rung-3 arms cylinder×sphere and the three torus
pairs, the closed-form conic pairs plane×sphere, sphere×sphere and
plane×cylinder, and plane×torus in every pose, through the section value (`pair_section`), classified, then
carried: the classification decides the pair's pose once and, where a
closed form counts them, its components (`Components::Counted`); it
costs no march and needs no lane. Carrying marches and fits the loops
at `f64`, and lists the components: a counted section's, the count the
proof and the march matched to it one to one (each counted cut end
the end of exactly one branch, each listed witness on exactly one
branch, a loop's on a closed one, each claimed winding held, else a
desync), and
otherwise the march's own closed branches (`Components::Marched`), each
winding about an operand as the fitted loop's turns about the
operand's axis and core circle, read over the loop's narrow chain
in ℝ³ (C2), say (`pair_section::winds`); a point is read on a carried loop within the
band padded by the loop's pad (`CarriedComponent::pad`, where its
closeness and uniqueness are argued). A reader that needs a list no closed form
counts carries; a site's component is its foot on the carried section,
its one reading. That foot is the site's orthogonal foot on the
carrier within the band's zero, its along-residual decided zero
(`CarriedComponent::reads`), or the end of an open component the site
stands past, never a witness the padded band reads on: a reading that
cannot decide it escalates. A spline wall against a plane, cylinder, sphere or
ring torus is carried from its whole reading: each branch between two
rim ends as the reading fitted and certified it, and each `Side` region
as the row along its side, the wall's net's row verbatim with the
side's own line as its pcurve, certified on the chart lane as a branch
is (C2's limb 3 holds it by its side arm, each box's piece a stretch of
the side) and carried as a branch is; a `Corner` region carries none
(`NoCarrier::WallRegion`). A row limb 3 does not hold carries its
certificate's refusal (`CarryRefusal::SideRow`). Each arc's pad is the farthest
from its carrier that the cells of its chart tube's windows stand, cut
to the knot rectangle, less those the partner's form clears of the
band, imaged on the wall, refined until the section's arcs read apart.
A site is read on the arc whose cells hold it, each cell widened by the
band's escalation along every axis and read against the whole carrier.
The cells of two arcs that, widened so, share a point are halved, the
cleared halves dropped, until none do. The pair has stopped narrowing
where two cycles of halvings running, one along each chart axis, clear
no half and part none, or where no cell still meeting can be halved;
there, or at a work bound that grows with the section's first reading,
the two arcs carry neither (`CarryRefusal::PadsMeet`, naming the stop).
An arc with no close neighbour keeps its first reading, cells a rung
wide. A pair traced
in ℝ³ is read over its own ball where its pose proves one, cut by one
region per operation, as at one band:
the ball about the overlap of the two operands' boxes, padded, which
holds every section point the operation can use. No face's or site's
extent enters it, so two faces on one carrier read one value. A
component is closed, or open with both ends on the domain's boundary,
or ends at a node (Edge descriptions). A node is a point where one
surface's residual `f`, restricted to the other surface `S` where `S`
is smooth, has a critical point at value zero whose Hessian is
indefinite and nondegenerate (by the Morse lemma, two branches crossing
transversally). That Hessian is the node's one datum: `f`'s
second-order form on `S`'s tangent plane `T`, corrected by `S`'s
curvature times `∇f`'s normal component. At a tangency of two smooth
surfaces `∇f ≠ 0`, and it is their relative second fundamental form.
At a singular point of `f`'s surface lying on `S`, `∇f = 0`, and it is
`f`'s own quadratic form on `T`: a cone's apex (null lines the two
rulings in `T`) or a spindle torus's tips. A horn torus's centre has a
degenerate form and refuses as contact of higher order; a spline's
singular tip (a collapsed side where its tangents span no plane,
`chart_singularity::spline_collapsed_row`) refuses by name until its
tangent cone is read. Where neither surface is smooth (two cones
through one apex) the criterion does not apply: their section is their
shared rulings. A node is decided on the pose (a Zero tangency whose
section still has carriers, or a singular point's closed-form margin),
placed in closed form or enclosed alone in a certified box, and a site
at it reads as the node. The value lists each node with `S`'s normal,
the Hessian's two null lines and the side of each other the surfaces
lie on in the sectors between them. A definite Hessian is a touch, an
isolated point of the section; a degenerate one refuses, except a
plane holding a cone's ruling, whose section is that line. Each arc is its own listed component with its own carrier,
whose span ends at the node's point, and its end there names its line
and the sense it leaves along: that carrier's direction there. A germ leaving a node is minted from its arc end, and no
reading of a site names an arc there.
Arcs that share nodes are one node-joined set (`NodeSet`), the
connected component: the set claims its winding about each surface,
and its arcs claim none.
Two cylinders decide their pose on closed-form margins: parallelism as
`sin θ · L` at the region's radius `L`; then the gap `e` along the
common perpendicular against `r₁ + r₂` and `|r₁ − r₂|`, or the axis
distance where parallel. A pair with a ruled side reads its pose on the
sweep of the discriminant along that side's rulings: its double root
the tangency, decided on the pose, the arcs where it is positive the
components, a cone's apex on the other surface a closed-form margin
(its residual there), whose Zero is a node or a touch, and for two cylinders
the margins above its extremes. Each torus pair's pose
(`SphereTorusPose`, `CylinderTorusPose`, `TorusTorusPose`,
`ConeTorusPose`) guards its
operands, reads the partner's symmetry on the section certificate's
lever and pivot margins over the torus's own ball `|x − c| ≤ R + r`
(which holds the whole section; the smaller ball for two tori), and decides the
**critical gap**, the one place a torus pair's tangency is decided. Two
tori are decided one surface or not before any of it
(`pair_section::torus_coincidence`): one where the bound on their
distance, the core circle's move plus the tube difference, decides
`Zero`, apart where a datum alone decides past the band; the bound holds
at every point of both, so it reads no ball, and the Boolean's carrier
ladder reads the same decision for two torus faces it reads undeclared. A
sphere, a cylinder and a torus are the points at distance `ρ` from a
spine (a point, a line, a core circle), and two of them are tangent
exactly where a critical value of the spine-to-spine distance equals
`ρ₁ + ρ₂` or `|ρ₁ − ρ₂|`. A cone is its own spine at `ρ = 0`, and a
point's distance from the double cone is critical at its feet on the
two whole lines of the cone in its meridian plane, signed
`ρ cos α ∓ h sin α`, so its levels are both `r`. A coaxial partner's spine distance is
constant, and its gap is the closed-form tube row read across the
coaxial slack. A sphere's spine is a point, whose critical distances
from the core circle are its two meridian ones, so its gap is closed
form too, read across its rounding. Every other pose's is a certified
sweep of the torus's core angle (`pair_section::gap`), two tori's on
either core, the second where the first escalates, so the verdict does
not depend on the order: a cell clears where the distance `D` stands
past the band from both levels (it moves at most `R·w` over a cell) or
where `D²` is smooth and monotone on it (a Taylor bound on `(D²)′` with
a bound on `(D²)‴`); a turn of `D` whose window bound reads within the
zero band, or the least distance and `|ρ₁ − ρ₂|` both within it (the
tube-circle tangency), is `Zero`; anything else at the floor escalates.
Each margin is a length, less its rounding: a slope's sign is certified
on `(D²)′` shrunk by its own rounding before anything divides it, so a
slope within its rounding of zero reads no sign however small `D` is,
and what is left, over the most `D` reaches, bounds the sine of the
crossing, levered by the core radius. Where the core crosses a torus
or a cone partner's axis `D` has a kink, and no cell holding one clears on its
slope: a tangency on a kink always escalates, unless it is the least
distance at the level `|ρ₁ − ρ₂|`. Over a transverse gap
the symmetric poses (coaxial, parallel, square) count their components
in closed form, the coaxial ones as circles and the rest the general
rung's, marched by `carry` over a ball that holds the whole section
(`PairPose::ball`: the sphere, else the torus's `|x − c| ≤ R + r`, the
smaller of two tori's), every branch closing inside it; a general
sphere × torus pose is the sphere arm's, marched; a general cylinder,
cone or torus pose has no closed-form count of its components, and its
components are the march's (`Components::Marched`), which the general
rung's door (`ssi::cylinder_torus_ssi`, `ssi::torus_torus_ssi`,
`ssi::cone_torus_ssi`) marches past a transverse gap. `implemented` covers the whole operation.
The conic pairs' poses are their closed-form doors' (`PlaneSpherePose`,
`SphereSpherePose`, `PlaneCylinderPose`, `PlaneConePose`): each circle or
tilted ellipse is one loop whose carrier is the whole closed curve,
plane×cylinder's rulings are cut by the region as two parallel walls'
are, a tangency is its touch point or tangent ruling with no carrier and
the deciding row its verdict, and none is marched. A plane through a
cone's apex cutting the cone is the apex's node with the four rays
leaving it where the region holds the apex, and the two generators cut
by the region where it does not; a plane through the apex clearing the
cone is the apex point with no carrier. A parabola or a hyperbola lists
each branch with no carrier, so its carry refuses naming the conic.
A cone against a cylinder or a cone (`ConeRuledPose`) is classified
on the sweep along the cone's rulings over the region, both nappes at
once: a ruling along an asymptotic direction of the partner reads its
sheet by the root form that stays finite, the other sheet leaving the
region as an open component with cut ends; a double root of the
discriminant is a tangency only where the rulings' clearance ceiling
over it is decided `Zero`, the sweep's margin being a floor on that
clearance; and an apex on the partner is divided out of the rulings'
quadratic, its node's arcs ending at it. Two cones through one apex,
and two on parallel axes of one aperture, are not built here. A cone
against a sphere off the cone's axis is the same sweep against the
sphere, read over the sphere's own ball padded as cylinder × sphere's
is, so no component is cut; its tangencies are decided on the pose
before it, in closed form: the sphere's centre stands `(ρ, h)` from the
apex across and along the axis, its distance from the double cone is
critical only at its feet on the cone's two lines in its meridian plane,
`g± = ρ cos α ∓ h sin α` from it, and `|g±| − R` decides each tangency,
the sweep reading no ceiling. With the apex margin these are every
critical value of the clearance, so a `Zero` line is a touch at its
foot, the section's whole, only where every other one is decided
positive: one point, or two where both lines are `Zero`. A `Zero` line
beside a crossing (the other line nearer than `R`, or the apex inside)
is a touch beside other components or a node, which the pose does not
prove, and refuses by `kc_sphere_tangency`. A sphere on the cone's axis is
`cone_sphere_section`'s closed form, read elsewhere. A cone pair's
components are the general rung's, marched in ℝ³ from the count's
witnesses (`ssi::cone_ruled_ssi`), the branches ending at the region
or, for a sphere, closing in its ball. A crossing tangency is a node,
its arcs one node-joined set; the apex on the partner is another. The
ℝ³ march ends a branch at the apex's node or at a crossing tangency's
(C2's node end). The
principle: the arc is carried on to the node, and the node's own box
holds the rest of the section about it, where the node's arcs meet and
the cone's gradient vanishes, so no Krawczyk zero of `∇φ` could stand;
the box's claim is the apex's closed form, the only point of the box
where the two surfaces are tangent (the partner's gradient `g` there
keeps `(â·g)² − sin²α|g|²` negative, which at the apex is the cone's
form indefinite on the partner's tangent plane), and a box whose claim
fails refuses, naming the node. The current means, each a size or a
count that serves the principle and not the principle itself: the march
ends on entering the apex's cube, `√(ε·extent)`'s scale at the march's
tolerance (`ssi::march::node_cube_half`), its samples settled toward
the apex until their distance from it falls to a fixed multiple of the
tolerance, the last the apex; a seed settled in that cube refuses,
naming the node, as a component the march cannot follow, and a seed in
a found branch's node cube is marched to that refusal, never taken for
the branch's; the carrier is
graded into the cube as the chart lane's is into its node box, which a
cone on an oblique axis needs, and graded finer while the tube beside
the cube refuses, up to a fixed count of grades, past which it refuses
naming the count and the finest grade's refusal
(`SsiError::NodeGradesExhausted`): a narrow cone on an oblique axis
against a wall at the widest band is that limit's pose today; the
chain's last box is the
certificate's cube about the carrier's end, the same reach at the
band's escalation, halved while its claim fails and it still holds the
chain's end, a chain whose cube is claimed at no width refusing naming
that end and the widest cube (`OneArcRefusal::NodeUnclaimed`), and it
absorbs the boxes it holds before the tube is read;
the boxes beside it narrow in proportion to their distance from the
apex; and the carry names each end's ray as the chart lane does. A
crossing tangency of a cone against a cylinder or a cone has no closed
form, so its cube's claim is a Krawczyk proof (`ssi::crossing`): the
tangency's Lagrange system in the point and the multiplier, `∇G = λ∇F`
with `F = 0`, holds one zero in the cube widened by the multiplier's
range there, so the cube holds the pair's only tangency; the partner's
value there is decided zero at the band (`ssi_crossing_on_partner`), and
the sign of the bordered Hessian's determinant decides a node (the
partner's form indefinite on the tangent plane) from a touch. The march's
cube about a listed crossing has the apex's reach, centred on the zero's
box of the first claim that reads a node about the listed point, from
that reach halved down to the seed floor; a listed crossing no such
claim reads refuses naming it
(`SsiError::NodeUnisolated`), and the certificate's cube about a chain's
end that no apex holds is claimed the same way. A sphere's crossing is
still refused at the section (`kc_sphere_tangency`).
A cone off a torus's axis (`ConeTorusPose`) reads its apex
against the torus before its gap, the apex's residual there a
closed-form margin whose Zero is a node or a touch by the cone's form
on the torus's tangent plane, and a ruling in that plane refuses;
neither is marched, since no sweep counts the arcs through such an
apex for the ℝ³ march to end at, and
the pair's value refuses them as not built. Past a clear apex the gap
is the sweep, its transverse components the march's
(`ssi::cone_torus_ssi`); a parallel axis is that general pose too. A
gap undecided beside an apex within a sixty-fourth of the tube radius
of the torus escalates as the apex's question, the near-node's. A
coaxial cone is `cone_torus_section`'s closed form, which the value
reads elsewhere. A cone against a plane is the conic pairs' closed
form (above). Against a spline side a cone has no arm, and refuses.
A plane against a torus (`PlaneTorusPose`) is read first by the C5
table's own axis rows (`plane_torus_section`), levered over the torus's
ball: a plane holding the axis, square to it, or parallel to it short of
the inner equator is the closed form's, and the value lists its curves,
each one loop whose carrier is the whole closed curve (two meridian
circles, two concentric circles or two spiric ovals), each winding
about the torus; a plane on the tube's top or bottom is tangent along
its circle, the tangency's locus with `pt_cap_gap` its verdict, and
none is marched. Every other pose has a closed-form gap: the plane touches
the torus only on the tube circles about the two core points of extreme
height over it, so the rows `r − |h ∓ s·R|` (`s` the normal's part
square to the axis, `h` the plane's height over the centre) decide its
tangency, and with `s·R − r − |h|` they count its loops, two round the
axis, two round the tube, one null loop or none, each the general
rung's, marched over the torus's ball (`ssi::plane_torus_ssi`) and
matched to the count by its winding about the torus; the null loop
carries a witness on the tube circle it cuts.

The same rule governs a curve against a face. A carrier span and a face
meet through one exhaustive `(CurveKind, SurfaceKind)` table, in the
curve-pair vocabulary (stretches, meetings, an in-band decision
escalating and never pruning), and the boolean's root doors are its
arms: a spline span against an analytic face and an analytic span
against a spline face are two arms of the one table. The pair is
decided from the strongest evidence first, and each rung reads only
what the rungs before it left undecided: what the operands' topology
already states; then the span's ends; then the span against each of the
face's boundary edges, through the curve-pair table; then the face's
interior. Topology decides by incidence. A span that the curve-pair
table shows to run the whole of an edge of the face's own body, end to
end, is that edge. It then meets the body's faces only at the vertices
and edges they share, and nothing is read against their interiors. This
holds under the boolean's precondition that its operands are valid
bodies, which it assumes and does not certify per call.
A shared run along a boundary edge is a coincidence, decided at the
coincidence door (DESIGN `[coincidence]`) and never by surface
arithmetic, and a point meeting there is a meeting on the face's
boundary. An interior arm with no closed form settles
each piece of the span against each cell of the surface by enclosures:
clear when the two are definitely apart; exactly one transverse meeting
when an interval Newton (Krawczyk) contraction on the piece and cell
succeeds, its Jacobian enclosure definitely invertible; otherwise
subdivided down to the tangency floor, where it escalates. A surface
with no signed residual is given none: a point is decided on it by a
certified foot within the band, and off it by a lower bound on its
distance past the band. A meeting inside the chart is placed in or out
of the face by the face's trim.
The interior is read through the span's carrier, and the carrier
reading reads no face. Its *pose* (`curve_face::pose`), one exhaustive
match over the two kinds, says how the span's carrier stands to the
surface: it lies in it (`Lies`), is apart from it (`Apart`), touches it
(`Tangent`, a point of the in-band arc together with the arc, as a
curve pair's touch is reported), passes through a point where the
surface has no tangent plane (`Through`: a cone's apex, a spindle
sheet's apexes or its horn's cusp), or meets it at finitely many
isolated points, which the arm's method places and reports each as a
crossing or a touch (`Isolated`; `Tangent` is the special case the pose
alone decides, one meeting that is a touch); in band it escalates. The analytic curves are smooth, and a
chart pole is the parameterisation's singularity, not the surface's, so
these classes are exhaustive for every kind pair with a closed pose. `Lies` holds over the whole span: a line or conic that lies
in an analytic surface over an arc lies in it everywhere. `Lies` is a
reading of values only: whether an edge is recorded on a face stays
with the coincidence door and the face's declared cover, in `topo`. An
enclosure cull that clears the span decides `Apart`, and it is the
pose's method for `Apart`, a stage of the pose's reading run before the
roots; in band it hands on to the pose's other classes and never
refuses alone. No door decides a pose of its own. A spline arm has no
closed pose, and its method is its one reading. The ring composite (a
spline span against an analytic face) decides by `Decide` signs on
Bernstein coefficients computed at the scalar, reals at `f64` with no
rounding charged and enclosures at `Interval` (DESIGN
`[simple.conditioned]`), so it decides on the value channel and
answers at every deciding scalar, a dual the meetings its value
finds. The spline-face arm reads by enclosures. A meeting's place on
the span is *solved* or *proposed* (`curve_face::Place`): a closed
form's root is a `T`; a searched root (the ring composite's, a line's
against a spline chart, a conic's bisected against a cylinder, a cone,
a sphere or a torus) is a proposal and holds no `T`, only its candidate,
the bracket the search closed on and its point, on the value channel
(DUAL-DESIGN DL5.2, DL5.3). A reader decides on a proposal through
one door (`Place::decide`: its answer is a sealed selection, and its
closure is `Copy`, so neither its answer nor a capture it owns can carry a
`T` out; a shared borrow with interior mutability, a sending end, a
thread-local or a caught panic payload could, and convention alone holds
those), or, where its decision joins
many meetings (point containment's ray, a region's legs), places them
all on the value channel; a dual reads the arm's selection as its base
does. `Place::decide`, `Place::value` and `Place::point` hand a reader
the candidate and its point alone, with nothing that bounds the
proposal's other candidates. A proposal becomes a stored
`T` through one door, each scalar's own side of it
(`curve_face::StoresCrossing`, `Place::stored`): where the scalar
certifies, the candidate is admitted by its check, its point read ON
the surface within the band's zero, and only inside the bracket its
search proved holds the crossing; at a dual the value the
base scalar's side admitted is kept, bit for bit, and the tangent is
the one the equation the root solves determines, `−(∂F/∂p)/F′` for a residual `F` along the carrier;
a line's crossing of a spline chart at a dual is not built and refuses
typed as such (`StoreRefusal::NotBuilt`). The storing door hands the
parameter back with what bounds its other candidates
(`curve_face::Stored`, `curve_face::Candidates`). A searched crossing
is admitted only inside the bracket its search closed on: the ring
composite's about the metred residual's sign change
(`curve_face::composite::Bracket`), a conic's bisected root's
(`half_angle::Bisected`), a line's crossing of a spline chart's
(`curve_face::line_patch::Advance`). That bracket's length along the
carrier is its reach (`curve_face::Along`, `geom_core::solved::Reach`),
a reach with no finite bound refusing at the door; at a dual the reach
the base scalar's side stated when it admitted the value is kept beside
the lifted value. A searched crossing is placed on
its span
(`curve_face::cross`) and in a face's trim (the
face reading's containment) for every candidate within the reach, or
the reading refuses (`Unsettled::Reach`). A run of a spline span
within the band of the surface over part of the span is an undecided
window, and no run meeting is read. The span's meetings with
the surface are `curve_face::cross(span, surface, band)`: the pose
first, then the one method `curve_face::route` names for the arm,
answering in the curve-pair vocabulary, each meeting a crossing, a
touch or an end hit with its place on the span. The conic × quadric
arm's first-harmonic core is its closed form for a second harmonic read
Zero, and the half-angle ladder is its general lane: a lane choice
(DESIGN `[verdicts.consumers]`), Zero taking the closed form and in band
and definite the general lane. Where an arm cannot decide, its refusal
is part of the answer: the meetings it found, and the span's *undecided
windows*, each an interval of the span outside which the arm has
decided everything, given by the arm's own method (a closed form's
unsettled candidate spread, a subdivision's undecided cells,
`composite`'s in-band pieces, `spline_face`'s undecided floor boxes),
each with why it did not decide inside (the shape of the boundary pass
read past its refusals, `curve_face::located`). An arm with nothing
local leaves the whole span as one window, and no arm refuses whole by
kind. A door takes typed operands. The plane door has one entry point;
dropping a root at an end of the span is the consumer's choice on the
answer's end hit, not the door's. Every door is here (DESIGN's
Layering row): the plane door (the pose's plane arm, its rows in
`plane_crossing`), `line_quadric`, `conic_quadric`,
`circle_torus`, `ellipse_torus`, `spiric_plane`, `composite` and
`spline_face`. The spiric × plane door reads a spiric span by its
*section reduction*: the span is one oval of its torus cut by the
spiric's own plane, so it meets a plane not parallel to that one only
on the line where the two planes meet, which the line × torus door reads
against the spiric's own torus over the stretch of the line on the
oval's side of the axis's projection on the spiric's plane, each root's minor angle the span's parameter.
It reads the count again on the two lines of the spiric's plane that
stand the band's escalation above and below the cutting plane, and
refuses as a tangency where either differs: an oval with one extreme of
its height within the band of the cutting plane, a near miss or a shallow
dip. The oval is convex, so where the count is none on all three lines
it lies wholly on one side of each, and one of its points read across
the line says whether it lies within the band on one side of the
cutting plane; there it refuses too.
A span
on one of two cylinders of equal radii whose axes meet is read against
the other through their bisector planes (`factored_crossing`), reached
only where the surface-pair pose decides that pose. On its own wall, the
partner's residual is the product of the span's distances from the two
planes. So the span crosses the partner where it crosses a plane, and
lies on the partner where it lies in one: decided on the partner, as the
conic's farthest offset from the plane times the lever 2|â₁×n̂|
(2cos(θ/2) on one plane, 2sin(θ/2) on the other), and answered as the
curved lane's lying-on. Where the read cannot
decide, it refuses typed: two crossings within the band of each other
(a node), or a conic whose plane is within the band of a bisector
plane's. It never hands the span back to the quadric door. Every consumer of where
a curve meets a surface reads `pose` or `cross` (the boolean's sweep,
the plane split, the slit, the sketch trace, the point-in-solid ray,
the co-surface arm, the ring path's plane roots through the co-surface
arm, the census's touch confirm), and one that serves fewer answers
matches on the answer and refuses the rest typed.
The face's interior is `cross`'s answer read through the trim, every
time: each meeting is placed by the trim. A span meets a face along
stretches as it meets a curve, and where the face's boundary reaches a
stretch the face's side of it is read at its boundary meetings and
between them, never point by point: the boundary pass cuts the stretch
at its meetings with the face's boundary cells, each meeting at a span
end carrying its stretch; a piece inside the stretch of an end's meeting
that holds no other meeting is that end's; every other piece is placed
once by the face's placement, at a point decided clear of every boundary
curve. A root joined to a span end by a run everywhere decided on the
other object is that end's meeting, whatever its chord to the end; a
root near an end with no such run, its chord to the end in the band's
gap, escalates. An end the band reads in its gap, neither on the
other object nor decided off it, owns no meeting: it is owed a meeting
that holds it or lies within the band's escalation width of it, and
otherwise escalates on its own reading. A run with a point in the gap,
an end included, or whose certificate did not finish, joins neither
way, and a root whose place turns on such a run escalates over it.
A root's run to an end is the arc of the carrier
between them that passes no other end, the same arc however the root's
parameter is named, so no answer rests on which copy names it: on an
open carrier a root past an end has one run, to that end; on a closed
one a root inside the span has the span's two parts, and a root in the
gap the span leaves has the gap's two halves. A root inside the span
joined to both ends is neither end's, the span being on the other
object from end to end, and stands where its chords put it; a root in
the gap joined to both is the meeting of each. A window whose region on the
surface the face's own placement certifies wholly outside the face,
with no boundary of the face reaching it, holds no point of the face;
any other window, less the stretches of the boundary meetings at the
span's ends, refuses the face reading, naming the window and its
why.
Implemented: the table (`curve_face::route`), the end rule
(`curve_pair::Span::place_root`, which `cross` places every root by and
the pose reads a graze's place by, its run read on a plane, a sphere, a
cylinder and a ring torus by `curve_face::carrier_distance::run_on` and
on no cone or spline surface (a line's run from its root on a plane by
the end's own offset, `line_run_from_a_root`: the offset is affine and
zero at the root); a root so joined is `OnSpan::Joined`, its
run with it, so a root `50ε` inside the span from an end `0.5ε` off the
surface is that end's meeting and no inside one. The root is read on the
turn from the span's start (`Span::on_turn`), its sides deciding its
region; where a side is undecided it is read in each region that side
allows and answered where they agree, else it escalates on the side.
Each joined end's run is a `curve_pair::EndRun`, the one door `cross`
and `topo`'s `face_reading` take a joined root's extent from. A whole
turn is read by the turn rule (`Period::whole_turn`). Two spans' meetings
take the rule too (`curve_pair::meet`): a meeting inside one span that a
run of it, from an end holding a meeting, joins to that end, the run
certified on the other span's carrier (a line or a circle,
`curve_face::carrier_distance::run_on_curve`), is that end's meeting and
leaves no root of its own. The meeting's place is
the run's one root's (a proposal where a search found it), and the run
is on the value channel, where every reader of it decides. The run is
read on the carrier, so each reader says what it is to a face: the
boolean's face reading, which a spline span's reading goes through,
takes a joined end as its vertex's where the face's boundary is clear
of the run, and where it is not read the run from the root to the end
through the trim by the stretch reading (below). A joined root is its
end's: where the face's boundary reaches the run, that end's meeting is
on the face along its run and is read as an end touch is, its boundary
meetings the boundary's; never a meeting at the root. Where a boundary
meeting lies on the run between a root on the face and its end, the
event is that boundary meeting's, which the face reading does not place,
and it refuses as unbuilt
(`work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`);
a root in a piece no placement reads, or a run the reading cannot read,
refuses (a member the pass cannot read with the pass's own why). The
stretch reading walks a run at the body's scalar:
a solved root's run directly, and a searched root's inside its place's
door (`Place::decide`), on the search's own parameter, answering a
selection (a verdict, a `CrossWhy`, or a fault's words); a run joining
several roots, whose far end the meeting does not carry, refuses as
unbuilt there
(`work/germ/a-joined-run-to-several-roots-is-not-walked-by-the-stretch-reading.md`);
and a reader of an untrimmed plane or carrier (the split plane, the
bisector planes, the covered posture) takes it as the end's. What an
end owns is `cross`'s answer, and whether the end's vertex lies on the
object is the vertex rows'. A reader that holds both decides neither by
the other and checks them one way (`curve_face::ends_agree`): a meeting
at an end, or the span lying in the object, stands on a vertex not
decided off it; where it does not, the read refuses on the carrier's
end, escalating where that end reads in the band's gap, and on a
surface with no distance (a cone, a spline) the end is unread and
nothing is checked. The readers that call it are the plane readers:
the split's record (`classify`), the bisector planes
(`factored_crossing`) and the boolean's planar lane, against the
vertex's offset from the plane. Readers outside `cross` remain:
`census::point`
(`work/censusread/census-point-touch-re-places-a-joined-touch-by-its-chord.md`),
the junction window
(`work/splice/the-junction-window-gives-an-ends-root-to-a-declared-junction-ahead-of-cross.md`),
and the cone apex in `topo::boolean::face_reading`, which calls
`Span::place_root` with a run reading of its own), the boundary pass
(`curve_face::boundary`), which the boolean's sweep reads ahead of the
carrier for a spline face and through which its on-carrier crossing
reading reads every face's boundary, each meeting's stretch
(`curve_face::stretch`, the span probed against the meeting's cell as
the curve-pair reading reads a point between two meetings, at doublings
of `escalate/4` and at the span's end, out to the first probe read off;
the stretched pass carries it on every meeting,
`curve_face::located_stretched`), the stretch reading
(`topo::boolean::stretch_reading`, walked by the off-face reading's one
walk, which the boolean's off-face reading, its face reading's windows
and its joined ends read wherever the face's boundary reaches a
cluster's ball: a run of pieces within the band's zero of the carrier
and past every meeting's stretch is placed at a piece's foot, the next
piece tried where one reads on the trim or in band, its soundness step
written there),
and the spline span × analytic
face arm (`curve_face::composite`, which the boolean's planar lane reads
against a plane and its curved lane against a cylinder, cone, sphere or
torus). That arm composes the face's canonical residual along the span (the ring
composite) and reads it piece by piece, a piece never straddling a
knot: clear where the residual, metered, is definitely past the band
over the piece; one crossing where it is monotone and its ends lie
definitely on opposite sides, bisected and read on the surface; and
otherwise cut where it is definitely past the band. A piece within the
band that no cut parts, a meeting within the band of a crease and two
crossings within the band of each other refuse. The composite is formed
in a chart frame built in certification arithmetic, so the frame's
rounding enters its enclosures. A line against a spline face is read
by its own method (`curve_face::line_patch`, through `curve_face::cross`):
the line is the meet of two planes through it, and each plane's residual
composed with the chart, with the offset along the line, is a rational
Bernstein form on each of the chart's cells whose coefficients are linear
in the net, computed at the scalar. A cell is clear where one residual's
coefficients are all past the band on one side; holds at most one
crossing where the residuals' gradient boxes (the quotient-rule
numerators, on a rational chart) have corner determinants of one proved
sign, which is also the crossing's incidence on `S_u × S_v`; and holds
exactly one where, so, the image of its boundary winds round the line,
read by the parity of a ray in the residuals' plane on the boundary
rows' coefficient signs. A cell whose boundary is within the band of
the line is grown about its crossing, inside the chart's domain and
across its knot lines (a region of up to four cells' parts, read by the
same tests over every part), and a grown region that holds a crossing
claims its rectangle. A crossing is narrowed until its offset along the
line spans no more than the band's escalation, and reported with its
region's chart rectangle, which the face's trim places; one within the
band of the span's ends is a stretch, as is a cell within the band of
the line that no test reads: the line is not read over a stretch, and
nothing there is counted. The span ×
spline face arm is built for an analytic or a NURBS span
(`curve_face::spline_face`, the boolean's spline-face door reading it
past the boundary pass): it settles boxes of the state `(t, u, v)` on
`C(t) − S(u, v)`, a displacement read against the band with no meter,
clear where the box's enclosure is past the band and one meeting where
the Krawczyk test holds, which also isolates the meeting's
neighbourhood. A NURBS span's point and tangent over a parameter window
are its control hull's and its hodograph's, read as the chart's are. The
span and the chart are cut at their creases and no box touching one
carries a proof; a box within the band at the floor that no
meeting holds refuses, wherever it lies, so a meeting within the band of
a crease, on the chart's domain edge (a closed chart's seam included) or
within the band of another refuses, and nothing in band is dropped. An
end of the span is the end vertex's meeting: the walk reads past it as
far as the carrier runs, and a box holding the end's state on which
every solution lies within the band of the end, by the mean value
theorem, is accounted for by it, so an end at the carrier's domain end
or on the chart's edge is read without reading past either. An end on
the chart's domain edge, the face's rim, is first read by its sector:
where the span's departure, enclosed over a window leaving the end,
leaves on the far side of the rim from the face's inward departure,
enclosed by the chart's partials over a window inside the edge, every
solution in that box of the state lies within the band of the end, a
tangent touch and an end on a crease included, and the walk does not
read past that end. A spiric
span against a spline face is unbuilt. Of the analytic arms, the
plane-crossing door (the pose's plane arm: a line's root, a conic's
roots against the plane), the line × quadric door
(`curve_face::line_quadric`), the conic × quadric door
(`curve_face::conic_quadric`), the conic × torus doors
(`curve_face::circle_torus`, `curve_face::ellipse_torus`, over the
shared half-angle root cores `curve_face::circle_roots`) and the spiric
× plane door (`curve_face::spiric_plane`, over the line × quadric door)
are built here, each keeping its method; their classes are the pose's
(`curve_face::pose`, the rows `curve_face_pose_*`, decided in that one
module), and `curve_face::cross` reads the pose then the door's method,
placing each root against the span's ends and ordering the meetings
apart by their chord (`curve_face_cross_*`). Every arm answers
`Isolated` only once `Lies` is excluded, and `Lies` has one source: the
within-band reader, which answers whether a carrier over a span stays
within the band of an analytic surface, and which the edge certificate
(C2's limbs 1 and 2) and the tangent witness read too. It reads, in
order, the closed-form shapes the kind pair can show, a measured miss
at fixed points, which proves only that the carrier leaves the band,
and the enclosure; each stage proves only the side it answers, and a
closed-form quantity the pose also reads for its other classes is one
function. A dual reaches the reader through its value view, by one
method of the scalar's lane trait that forwards to its base, and takes
its base's answer. A reader stopped at the kernel's limit refuses as
that, never as in band. A
`Tangent`'s arc is `(π/2)·√(2z/κ)` in the carrier's parameter about the
double root, `κ` the residual's second derivative there and `z` the
band's zero plus the extreme's own reading, which a residual falling
from its extreme no faster than a first harmonic of that curvature
never understates on the span. `Kappa` is read only where it decides,
levered by the carrier's own scale at the touch: a double root past the
span whose reach at the band's escalation stands clear of it leaves the
span `Apart`, and one whose reach falls inside it is a window over that
reach (`curve_face_pose_graze_reach`). On a cone, whose form `F` bounds
the residual only through its floor, no class is decided on `F` in its
zero band alone (`curve_face_pose_cone_on_surface`,
`curve_face_pose_cone_graze`). `cross` answers an unbuilt arm, a conic
or a spline span against a spline face among them
(`PoseRefusal::Unbuilt`), with one window over the whole span. The ring
composite's windows are its own: a piece it refused, widened by `Kε`,
the walk reading on past it; the run before a knot where a pass within
the band reaches the knot; the stretch about a crease a meeting lies
within the band of; a touch's in-band run; and an end it reads in the
band's gap, over the stretch on which its meeting may lie. A
contradiction among its readings stops the walk. Every other window is the arm's own
data, never a second reading: a graze rung in band (the belly, a line's
discriminant on a wall or a sphere, a first harmonic's extreme, `Kappa`)
is the graze's reach at `Kε` clipped to the span, a reach that
definitely misses it `Apart`; a line's apex rungs in band are its roots'
spread about the apex, widened by `Kε`; a root whose slack the meter
refuses is the root ± its slack, widened by `Kε`; a walk's refused piece
is the piece, widened by `Kε`, the walk reading on past it (its parity and
degree checks read only a walk with no window); a root in band of an
end, or two roots in band of each other, a window about them. A rung
that decides the class over the whole span, a conic's apex, and a
method with nothing local (the line × torus quartic ladder, the walk's
budget or first cut) are one window over the whole span. A window that
misses the span is dropped with the meetings it could hold; windows
that overlap or touch within the band are one, a fault's why ahead of
any other; a found meeting lies in no window. The doors' older
entries (the ray lane's `line_wall_roots`,
`line_sphere_roots`, `line_cone_roots`) read the pose and then the
method, and decide nothing of their own, for the readers that do not yet
read `cross`: each answers the first window that meets the span as its
old refusal, so a refusal off the arc refuses nothing. The curved lane
reads `cross`, and `line_quadric_roots`, `conic_quadric_roots`,
`circle_torus_roots` and `ellipse_torus_roots` read the same way for the
door rows alone, as test readers. A
meeting inside a spline
face's chart is placed by the trim at the chart point it was found at,
on its own sheet (`topo::spline_region::spline_chart_placement`);
a point in space has its placement built
(`topo::spline_region`, the spline arm of the boolean's
point-in-face door, over the trim and the chart's Bézier cells of
`topo::spline_trim`): on the carrier by a foot decided within the band,
off it where every Bézier cell of the chart is decided past it; then in
where such a foot lies in the trim, read from the face's lifted pcurve
loops, and out where a foot exists and every cell not decided past the
band lies wholly outside the trim, each reading clear of the trim by
more than the band along the chart.

### Fitted-cache structure

**C6 — Structure is combinatorial and certified for every member;
values are the scalar's; certification is scalar-generic.** A carrier's
*structure* is its combinatorial part: degree, knot and control counts,
knot multiplicities, the order of its breakpoints, and every decision a
fitting loop or a skin takes (knot count, sub-arc count, merged knots).
Its *values* are knot positions, weights, control points and the
combination coefficients the knot algebra derives from them. Values are
held in the scalar, each entered where it is made as what it is: a
constant of the construction's form (π as `T::pi()`, never as the
arithmetic that computes it) or of an imported file through `from_f64`;
a value the model determines (a skin through its sections among them)
computed in the scalar; a fit that proposes one description of
something already described (an edge's image in a spline wall's chart)
`f64` until the certificate that checks it admits it, once, through the
door of `crates/geom-core/README.md` DL5.2. At an enclosure scalar a carrier stands for the
family of its members, so its knot positions and weights may be
enclosures as its poles are. Structure is decided once for every member:
at a point scalar it is read off the values; at an enclosure scalar it
is certified to hold for every member — consecutive knot runs ascend,
every weight is positive, and a parameter's span read hulls every span
the parameter can lie in for some member. A structure decision whose
members may disagree refuses typed, naming the decision, and carries
its margin so that a refinement of the inputs can lift it; a decision
that was only a shortcut (equal weights, the integral test) takes the
general route instead. No decision rule breaks where documents sit: the
sub-arc count allows one sub-arc to reach `(π/2)(1+η)`, η a named
structure constant, so an arc whose true sweep is a multiple of π/2
counts the same for every member. η is `1/16`: it keeps a sweep of
`k·π/2` at `k` sub-arcs for every `k ≤ 4`, a full turn included (which
needs `η < 1/3`), it is exact in binary, and a sub-arc's
tangent-intersection point stays well conditioned
(`cos(Δ/2) ≥ cos((π/4)(1+η))`). The arc's other decisions (that its sweep
is not zero, whether it ends where it starts, and that it is short of a
turn between two points or one turn back to its start) are certified over
their brackets the same way. A fit's structure (knot vectors,
degrees and control counts) is the deterministic `f64` pipeline's, and
the certificate re-evaluates against it at any `Real`, so the interval
lane proves what the f64 lane chose. A refinement made inside a
certificate chooses nothing: its refined weights are generally not
`f64`, so it is held only as homogeneous enclosures `(w·P, w)`, and the
projective knot algebra has no meaning at the certification scalar; the
knot algebra a construction runs at that scalar (a skin's compatibility
step) is that homogeneous algebra too. No topology-determining predicate
reads knot counts, spans or fitted coefficients except through named
certified margins; the name table is a function of recipe structure and
verdicts only.

### Tangency

**C7 — `TangentIntersection` and second-order sector classification.**
`EdgeDescription::TangentIntersection { pair, witness }` mirrors
`Intersection` one differential order up. Its jet (`tangent.rs`,
`TangentJet { sin_theta, kappa_rel }`) is certified per sample, one
reading per equation of the jet system, each a length at its own lever:
the two surfaces' separation along the shared normal within ε (the
touch itself, a fact about the pair), the witness within ε of each
surface, normal parallelism within the derived angle at lever arm
`1/κ_rel` (the witness's offset across the locus), and the relative
transverse normal curvature
`κ_rel = κ₁ − κ₂` bounded away from zero (the IFT denominator of the jet
system), with C2's hull bounds and tube between samples: the witness
within ε of each surface by C2's limb 2 against it; the touch by one
signed reading of the pair's separation, `ε₁d₁ + ε₂d₂` per part on one
partition both surfaces share (each `dᵢ` the carrier's signed distance,
`f` over a divisor certified positive per part, and `εᵢ` its side,
constant along the edge), refined against its own bound and decided at
ε (at a parameter-family scalar its symbolic identity says the carrier
lies on both operands, its parameter left free, and its numeric
channel is the reading's enclosure: an identity certifies that the
carrier lies on both surfaces at every member of the box, so the
separation is zero there; today the two operands' residuals are joined
as a sum of squares); and the tube by the sampled `κ_rel` less its drift,
which off the axis of a torus or a cone has no argument and refuses
(`TangentDriftUnargued`). Where
first-order sector ranking ties exactly, classification descends one
order. Two curves or sheets leaving along one tangent part by the one
parting reading (`parting`, `(κ₁ − κ₂)·û·l²/2`, decided by each site
under its own name; `parting_side` against a reference side, of which
`enters_material_order2`, a curve against a plane, and `tied_germ_turn`
are cases): a surface pair along a declared tangency and the boolean's
bound-against-bound readings alike (`topo::boolean::sectors`, `fate`,
`slit`). An edge bound of a vertex's sector against a face is read
through the one bound-side reading (`topo::bound_side`), taken by
`topo::boolean::sectors` and `topo::splitting::neighborhood` alike, over
one vertex's star (`topo::star`), and so is every divider bound, in
both verbs. A conic edge against a plane
descends through `conic_bend_side`, its lift certified from the
carrier's curvature bounds less the first-order residue. Any other
tied bound descends by the parting of its bend past the face's normal
section along it (a bisector bends as its own sector's face does), on
the first order's own ladder: decided, it leaves the face; within the
zero band, it rides it; in the gap between the zero band and the
escalation band, or where no bend is certified (a spline face, a
spiric or spline edge against a curved face), it falls back to its
first-order tie; a poisoned reading refuses. A tied line or conic edge
against a sphere or a cylinder is read on its witness as well, its own
point at the arm the parting was read at, by the carrier's signed
distance on the same reading (`topo::link::Round`): off the zero band
the verdict stands only on that point's side; a point back within the
zero band reads as the tie, and one on the other side refuses.
Readings of different equations are never
summed: the witness's offset along the shared normal and across the
locus are perpendicular, and a residual is a defect of its equation, not
a distance to the locus (as for `Intersection`). Two terms are summed
only when both move one reading, as the two surfaces' signed distances
move the touch, the witness's position along the shared normal
cancelling. Tier 3 has two levels: every
definitely-tangent edge carries a recorded `ContactMark` (`Tangent` when
jet-determinate, `SmoothUnderdetermined` when the surfaces
under-determine the locus, e.g. a G2 sketch join), and the must-carry
rule fires only on `ContactMark::Tangent`, refusing a conventional
description there (`OnPair`, or a `Chart` that is not a wrap, declared
or derived) `TangentNotIntrinsic`. Tier 3 reads a body at the ε it was
built at, the run's. An edge whose stations read definitely
transverse at one and definitely smooth at its neighbour, or a convex
corner at one and a concave one at its neighbour, brackets an
unsampled in-band point and is refused (`MixedDihedral`, naming the two
stations; along a tangency, stations whose material pairings or ends
differ are refused the same way, ending as a defect);
a constructor reads the edge it wrote by the same fold
(`topo::edge_wedge_description`), `must_carry_over_edge` answers a class
bracket `MustCarryVerdict::Mixed` to the doors that re-ask a pair, and
every one refuses a mixed edge typed but one: the blend's contact edge, routed smooth by its carrier's construction, ends a mixed reading
as `SurgeryInvariant`, the surgery contradicting its own routing, since
the rolling ball's exact contact cannot read a corner anywhere along
it. Each face's unit normal and its normal curvature along the edge
are read from the face's parametric jet at the edge's pcurve point
(`S_u × S_v` normalised, and `II(d̂,d̂)/I(d̂,d̂)`), whatever the
surface's kind, and an edge beside a `Nurbs` or `Approx` face is
classed and marked as one beside an analytic face is.

An edge's contact class (a crease of one sign, or a tangency) is a fact
of the whole edge, so it is decided over the whole edge, by one reader
of how the two faces meet along it that every reader of the class
consults: check 4's fold, `must_carry_over_edge`, the constructors'
fold, and the first-order readings of the `Intersection` and
`TangentIntersection` certificates. Stations can refute a class (two
that disagree bracket an in-band point, above); they never establish
one for the stretch between them. An edge is an open cell: its contact
class is a fact of its interior, and its ends are vertices. A crease is
an open condition, the dihedral's sine of one sign and bounded away
from zero on every stretch of the edge short of its ends, so a bound on
how far the faces' normals and the carrier's tangent can turn across a
stretch may carry a sign read at its end across it. Where the sine
reaches the band at an end of the edge, or its arm closes there (a
cone's ruling at its apex), that end is read one order
down, as a side is read at its order of contact: the sine there (times
the arm's closing factor, where the arm closes) is conceded at the
band, as a distance within ε of the vertex, and its
first order not zero there (one or two) is decided with the crease's
sign; an end still undecided at order two is unread. The faces then
close at that vertex: flat where the dihedral's cosine there is
positive, a smooth point of the body (a fillet's mitre at the corner
where the top face is tangent to both its cylinders); folded otherwise,
which is the vertex's tie ([topology.tiers]), read at the vertex and
not by the edge. A tangency is a closed
condition, the dihedral held within D1's band, so no rate carried from
a point establishes it: it is proven only where the two faces' normals
are compared at points both faces hold exactly by construction, where
their cross product along the carrier, `(N₊ × N₋)·C′`, vanishes
identically and an enclosure of it decides. The tangency band is the
same angle at a point and over a stretch. Today's means, chosen by the
geometry and never by the class the stations read:
- two analytic faces along a line or conic carrier:
  `(N₊ × N₋)·C′`, each `N` the face's normal field along the carrier
  (its implicit gradient where that holds off zero on the edge, or with
  its vanishing factor divided out where the edge reaches a chart
  singularity: today a cone's ruling and a spindle's meridian), is a
  trigonometric polynomial of known degree in the carrier's angle,
  decided over the edge on the half-angle ladder, which also gives a
  mixed edge its exact bracket;
- two analytic faces along a spline carrier: the same product, a
  polynomial in the parameter of each knot span (over a power of its
  weight on a rational one), read span by span, so a knot of any
  multiplicity is a cut between two pieces. A span the edge enters only
  within the band of its far knot, the band taken in the carrier's own
  parameter, is not read itself: the next span's polynomial, run back to
  the edge's end, is read for it. Only a crossing is read here. Such a
  carrier is a fit, on its faces within its tolerance and not by
  construction, so a sine in the band along it proves no tangency; that,
  and a crossing this means does not decide, is left to the turn bound;
- an edge that is a row of both faces' spline charts, an iso line's or
  an arc rim's, the two charts holding the same net along it:
  `det(B′, D₊, D₋)`, `B` the row and `D` each chart's derivative across
  it, is a B-spline whose control coefficients bound it, its knot spans
  entered as a spline carrier's are. A sine, or an order of it at an
  end, whose coefficients are all exactly zero is conceded as it stands
  wherever each norm it is over is decided off zero somewhere on the
  span (`contact_row_regular`), so where one vanishes at a point alone
  (a collapsed side's vertex); where one may vanish along the whole span
  nothing is read. An arc rim's row this means does not decide is left
  to the turn bound;
- a spline wall's row against a plane: the row is decided within the
  band of the plane over each knot span (its distance's control
  coefficients against the plane, `contact_row_on_plane`), so the
  plane holds its points within the band; the plane's normal is one vector everywhere,
  so `(N × n)·B′`, `N` the wall's chart normal along the row, is the
  sine at those points, a B-spline bounded and conceded as the row of
  two charts is (`contact::plane_cover`);
- a crease anywhere else: the turn bound (each face's normal turns
  across a span by at most its largest principal curvature times the
  length of its points' path, `NurbsLane::window_normal_turn` and
  `CellResolution::LADDER` on a spline chart, the least principal
  radius along the carrier on an analytic face, a cone's by how far its
  azimuth turns; the carrier's tangent by its curvature bound times its
  length), bisecting a span it does not carry (`WedgeWalk::covers`); on
  a shared row whose two charts hold different nets, the crossing
  reading over the row's cover (`ssi::row_crossing`).

Curved
contact census is CONTACT-DESIGN's, at `crates/topo/README.md`.

### Fillets

**C8 — Fillet validity is reified predicates, evaluated before any
construction; blends are analytic-first.** Implemented in
`crates/sweep/src/blend/`; `crates/sweep/README.md` is the reference.
What binds from here: the six named margined predicates over the inputs
(radius vs `1/κ_max` of each support, face clearance, spine regularity,
chain G1, convexity-sign consistency, corner configuration) all answer
before anything is built, which is what lets an interval replay certify
validity over a parameter box. They run in that order, except face
clearance's reach arm (every band against every face of the body it
does not blend), which needs the plan's feet: it runs in the surgery
after predicate 6 and before any mutation.

**What a blend does with the body's other features is Boolean
semantics.** A convex band's result is `S − R` and a concave band's
`S ∪ F`, where the region `R` (or `F`) is the material between the band
surface and its supports' strips over the band's extent, closed by its
end faces, read from the supports' carriers and the band's ends and
never from the features near it. Every case follows by set algebra: a
feature wholly inside `R` goes with it, as a feature wholly inside a
Boolean's tool goes with the tool, a void and a free solid inside it
included; a protrusion or an island wholly inside `F` is absorbed, the
island's voids, which lie in `F`, filled with it; a hole whose mouth lies wholly on
the face `F` covers is sealed, a through-hole turning blind and a blind
hole a void; and a feature crossing the band surface has a result too.
What is built of it: face clearance reads each face three ways (clear
of the region, wholly inside it, or crossing it), and the carve takes a
feature wholly inside the material a straight band's cut-off removes or
fills, attached to the rest of the body only by cycles on the band's
caps or on its supports' strips: a through-feature between the two
caps on the ruled fillet and the plane–plane fillet and chamfer (a bore
under a convex band, a bar between the end walls under a concave one),
a cup on one cap on the plane–plane band (a blind bore under a convex
band, a pin under a concave one), each of whose faces that meet the cap
is a plane or a cylinder, and a cup on one support's strip on a
plane–plane band that is a whole chain of one link, cut off at both
ends (a dimple under a convex band, a boss under a concave one). Every
other case refuses, a case the rule defines and the surgery does not
build, and it refuses at the meter that reads it, not by which case
it is. The clearance screen and the exact ring meters read the
supports' own boundary features and the end faces' cycles
(`FaceClearanceUncertified`, `RingClearance`); the reach reads every other face, a crossing as a
measurement and a face it cannot certify either way as a bound
(`FaceClearance`); and a request whose every reading is inside but
that no carve takes refuses `WhollyInside` (a void or an island with no
cap cycle). So a cup on the ruled band, whose far faces have no exact
region to be read in, or a hole whose mouth a concave fill covers,
refuses as a bound where its wall meets the end face's plane. A ring on
a support that the strip meter reads crossing its strip refuses at the
ring meter (`RingClearance`); one it reads neither inside nor crossing
(one touching the trimline, one it cannot certify) and one beside a
band ending at a mitre, a turn or a corner are read at the screen,
nearer the edge than the band sets back, and refuse there whether or
not they lie inside. A crossing refuses as an unbuilt case too, not
as an exception to the rule, as the Boolean refuses the surface pairs
it does not serve; the clearance and ring recourses name the reorder,
blending before a feature that came after the edge
(`crates/sweep/README.md`, predicate 2). The band and its supports are
in-place surgery, not a literal Boolean against a body for the region:
that tool is cusp-edged along both trimlines, and most band × feature
surface pairs are outside the intersection table (C5).

Every constant-radius arm mints a torus or a cylinder (the envelope of
equal spheres over a circle or a line spine); a cone belongs to the
variable-radius family.
Trimlines are stored as `TangentIntersection`. Scope: a straight band
(plane–plane, or the ruled band about a straight spine) ends at a
trivalent vertex between planes as the request decides — by how many of
the vertex's three edges it names. All three: the corner patch (the
sphere octant; the chamfer's plane through the three feet), where the
three edges round one way. One: the cut-off — the band ends in the end face's plane section
of it, a chord for a chamfer, and for a fillet a circle where the end
face is perpendicular to the edge and an ellipse otherwise
(`fillet3_cap_transverse` picks the kind). Two: the mitre — each band is
cut off by the other's support, so the two meet along their
intersection, a line for a chamfer and a planar ellipse for a fillet;
where the shared face's
sector is reflex the mitre joins over the wedge the two bands'
extensions overlap in. At a vertex whose edges mix convexity, one edge
and the two that round alike end so too. Chain G1 classifies a
junction of two plane–plane links rather than refusing it: Zero, one
band runs through a joint; definite, the chain breaks into two ends at
a turn; the sliver band escalates. It still refuses at a junction that
involves a curved link. Every other end refuses — a curved end face, a
foot landing inside a support rather than on a rim edge, an end vertex
of valence other than three, a mixed-convexity vertex whose odd edge
(the one rounding unlike the other two) is requested with another of
its edges — with one typed refusal, `UnbuiltEnd`, whose tag names why
and carries its own site; what a built end is stays the blend's own
verdict, with no public name. A
spine that is neither line nor circle refuses `SpineUnsupported`: the
canal-surface blend, an approximating surface per O2, is not
implemented.

### Arithmetic substrate and the BVH

**C9 — Enclosures run on the in-repo interval backend.** Every enclosure
certification needs is transcendental-free (implicit residuals are
polynomial in the stored data — a cone stores its opening as its slope
`k = tan α`, so its form is `ρ² − k²h²` and its metres lever's one
irrational is `√(1 + k²)` — de Boor is ring arithmetic, hull bounds are convexity facts),
so certification arithmetic is IEEE-754's correctly rounded operations —
`±`, `×`, `÷`, integer powers and `√` — and no transcendental, over
`geom_core::Interval` — the evaluation scalar itself, a newtype over
`interval-transcendentals`' `DInterval`, outward-rounded where the
operation is inexact, always compiled, MIT-clean. Its refusal is the
backend's decoration (`dec < Def`), read as `!is_certified()`: a bracket
that may not certify carries ordinary endpoints, so a consumer asks the
refusal by name, and the certification doors refuse it whatever its
endpoints say. The doors are the `Certification` trait's
(`geom_core::interval::certification`), sealed to `Interval` and
imported by name: a file that imports them has no `Real` in its
production code, so a value typed `Interval` there reaches neither
evaluation's weaker `is_poison` nor a transcendental, and
`scripts/gates/certification-doors.sh` holds that over its list of
importers. Generic code over a lane scalar in the same file (`Bounds`,
`CertifiedBounds` and `Decide` are `Real` subtraits) evaluates on that
lane, at `T = Interval` too, and crosses into certification arithmetic
only through `Interval::from_certified` — inherent, since the crossing
is written where a lane scalar is held — which carries the certified
door's verdict as a `Def`/`Trv` cap on the decoration. No copyleft
dependency exists in any build configuration. Certification code reads
brackets through `Bounds` and asks admission through
`CertifiedEnclosure`.

**C10 — One deterministic AABB tree, conservative-superset contract.**
`crates/bvh`: arena-order build, median split on the longest centroid
axis with total tie-breaks, no hash iteration; a query may only prune
pairs whose padded boxes definitely do not interact, so results stay a
function of exact predicates (D9), pinned by an idealized/realized
differential suite. Boxes of curved entities are certified-conservative
(analytic extents closed-form, NURBS from control hulls). Wired: the
boolean edge×face sweep, placement separation, viewport picking. Not
wired: SSI seeding/exhaustiveness (C3).

### NURBS scope

**C11 — The NURBS substrate, bounded.** Clamped knot vectors, and one
periodic form: a closed fitted section loop is a periodic cubic, C² by
its knot structure and with no start, a carrier kind of its own with a
period as a circle has. It is seated by its span; an edge on it is the
loop's carrier and a span, and a reader reads the clamped view over
that span, whose interior knots are simple. Unclamped forms are a
designed absence. Strictly positive
weights enforced at construction (the convex-hull property every hull
bound stands on); evaluation and derivatives generic over `Real` by de
Boor in fixed order. Algorithms: knot insertion, refinement, removal and
degree elevation on curves and surfaces (`split_at` is insertion to full
multiplicity), point projection with certified residuals,
and the fitting stack (interpolation, column-wise collocation for
skinning, the bounded approximation loop). Lofts and sweeps
(`crates/sweep`) are *definitional* surfaces: the produced NURBS is the
definition, with no residual obligation; only items derived from them
carry certificates. Absent by decision: scattered-data surface fitting,
degree reduction, UV-space booleans beyond trim loops.

### The seams the curved work touched

**C12 — The refactor inventory, as it now stands.** (1) The
face-intersection seam consumes the C5 table; the curved-boolean
refusal retires arm by arm, never wholesale. (2) Sector classification
has the C7 second-order lane. (3) `EdgeCurveSpec::split_specs` splits a
NURBS carrier by knot insertion and a conic by parameter interval.
(4) The census is CONTACT-DESIGN's. (5) `merge_faces.rs` merges
cosurface runs through the same never-numeric ladder; a curved run that
closes its chart's full period refuses. (6) Curved tessellation
meshes every non-planar face on the chart lane from its loops' stored
pcurves, on every chart row (`mesh/src/trimmed.rs`, its chart scope),
with certified chordal bounds from hull-bounded jets on a spline chart
(`nurbs_cert.rs`), a fitted image refusing typed. (7) Mass properties on
curved-cut faces are certified quadrature (C9, `props/quad/`):
harmonic pcurve boundaries, polynomial and rational patch flux; a cone
face needs none, its flux `apex·VA` and area `|axis·VA|/sin α` closed in
the boundary's vector area; rational
pcurve channels refuse `QuadratureUnsupported`. A measurement refines
where its enclosure is widest until its caller's predicate over the
enclosure resolves (a sign, a relation, or a resolution over the measured
surface, each stated by the caller), refinement stops paying, or the
budget its caller stated is spent. It returns the narrowest certified
enclosure it reached, with the reason it stopped (`[tolerance.measure]`):
never a silent Gaussian, and never a refusal for width alone. A plane cap or torus wall
bounded by a `Curve3::Spiric` takes `props/spiric.rs`: the cap's vector
area and the wall's chart Green form along the spiric are elliptic
integrals in the torus minor angle, enclosed by a fifth-order Taylor
rule (`props/taylor.rs`) that reads the spiric's integrands with no
operation past the ring ones but `√`, on the same schedule. A plane
cap bounded by a rational spline rim takes the same rule
(`props/rational_rim.rs`): its vector area is `(1/2)∫ B × B′/w²` per
Bézier span, `B` the homogeneous numerator about the reference, and the
closed form keeps its typed refusal for a door with no quadrature lane. A sphere face bounded
by circle arcs — rims, meridians and sections tilted against its chart
alike, holes included — has no conic or spline trim and is on the
closed-form lane, measured by Gauss–Bonnet over all its loops
(`props/curved.rs`, `sphere_face`). A cylinder or sphere face bounded by
a spline chord, its pcurve the chord's projected image, takes the
rotational-chart Green lane (`props/quad/rotational.rs`), every loop
read: on the sphere the poles' terms come off the face's winding and
its sense bit, which says which side of its loops the face is. A chart
singularity in a face's closure is a vertex of it. STEP import reads
where it lies off the face's region (`chart_singularity.rs`, `locate`);
tier 3 places it on the boundary by the same reading
(`place_on_boundary`) and reads its side through the face's
point-in-face door. On a sphere loop of circle arcs `locate`
takes a pole's side from this lane's own stereographic turning
(`sphere_pole_left`, on `pole_side`'s premises): the loop's premises, a
junction's cusp and the pole's distance to each arc's circle are decided
at the band. A premise, a cusp or a pole in band leaves the side
unread, a refusal that is never handed to the chart walk, and ends on
the lever of what the band holds: the loop's edges, a sliver to widen,
or a tangent corner to reshape. A cusp read zero refuses the same way.
A premise of the loop decided past the band, Zero among them (an edge
shorter than the band's zero), is walked instead. So a sphere face lies on the side of
its loop that holds no chart pole. The closed-form lane and
tier 3 read that side to cross-check the face's sense bit, and refuse a
contradiction, wherever at least one pole lies off the loop
(`sphere_loop_side`). A wrap tip's spur bounds nothing and leaves the
loop's chart image, taking the pole at its tip off the loop, but the
face holds that pole: tier 3 hands each tip the image drops to the
reader as a point the face holds (`boundary_material_sign_holding`), so
the face lies on the side that holds its own singular vertices and no
other pole. The closed-form lane's cross-check of the bit takes the
same datum (`curved_face_holding`). A face whose loop holds both poles is read through
its seam region, the faces of its surface it reaches across shared
edges: a pole on an edge interior to the region lies inside it, so the
region is the side of its boundary that holds such a pole
(`sphere_region_material_sign`); a region with two or more boundary
loops is read by the sign of its area. A region with no boundary covers
the sphere and encodes no side: covered once, it is a shell whose
orientation checks 7 and 10 read. A region whose boundary carries both
poles, or whose poles lie on no member's loop, encodes no side: the
pole-free reading would assume the rule above, which tier 3 enforces
and this reader does not lean on. For a region of one face the flipped bit describes the
complement, another valid body. Where a region's faces overlap, tier 3
refuses it by its cover census (`sphere_region_cover`), read for every
seam region of two faces or more, whatever its members' own boundaries
encode: each member's Gauss–Bonnet area on the side its bit claims,
summed, less the area its boundary claims (the sphere, with no
boundary), is a whole number of spheres, so the members claim the region
a whole number of times, once for a region covered once. A cover of the
sphere twice over is claimed twice. A region whose members all carry the
wrong bit is claimed `Σ χ_f − χ_R + 1` times, `χ` the Euler
characteristic of each member and of the region as spheres with holes:
`n + m − 1` times for `n` one-loop faces bounded by `m` loops, so twice
for a both-poles pair, and `n − 1` times for a ball of `n` lunes turned
inside out, which the census refuses from three lunes on. The
measurement door reads the same seam regions without tier 3
(`topo/src/props.rs`, `seam_refusals`), so it refuses the regions tier 3
refuses, and a region whose faces' bits disagree, which tier 3 refuses
as check 4's lamina. A loop with a pole off it on each side
encodes no side: under either sense its face holds a pole, which is
validity's to refuse. Nor does a loop whose poles both read undecided,
each within the ambiguity band of an arc of the loop: such a face is
measured under its bit alone. A pole within the band of an arc's circle
and clear of the arc is read: whether a pole stands on an arc is its
distance to the arc's circle along the sphere and its foot's place in
the arc's span, so a pole's antipode in band of a great circle reads
unless its foot is in the arc's span as well. A face with holes reads its side
off the sign of its own Gauss–Bonnet area. (8) In-house SVD and
least-squares solvers with fixed elimination order
(`geom-core/src/linalg`). (9) The curvo audit is `docs/CURVO-AUDIT.md`
(it has no SSI); the stance is DESIGN.md Q5.

### A face's measure, read at the face `[geom-brep.face-anchored]`

A face's measure reads its surface over the face alone
(DESIGN `[tolerance.epsilon]`): no datum enters a face's term at a
lever beyond the face. A datum its record's kind forgets is never
read; an intrinsic one (a sphere's or a torus's centre, a cone's apex)
enters only as the surface's shape at the face. The face's records are
its geometry: its surface record, each edge's carrier over its span,
and each vertex's one stored point. Every term is read from them, at
the face, and a quantity that stands far off (a datum, a point of the
record) enters only through a difference evaluated without rounding it
at that distance.

- **`[geom-brep.face-anchored.anchor]` One anchor.**
  `props::face_anchor` reads, from a face's stored vertex points alone
  (one per vertex), where its measure is read from: `at`, the mean of
  the points, and `lever`, the least corner of their box (each
  coordinate one of theirs). No loop order, traversal start or carrier
  direction moves either, so a face reads the same however an
  operation wrote its loops, and both lie within the points' box, so
  every term's lever is the face's own extent. The corner is read with
  no arithmetic, so a face of grid points reads its vector area exactly
  and a face far from the origin rounds no coordinate taking it. `at`
  is kept as the corner plus an offset, so a reading levered from
  another point takes `(lever − from) + offset`, never a rounded
  absolute coordinate. Every reader of a face's measure takes it,
  planar and curved, at every scalar (current means: `props::planar_face`,
  the arms of `props::curved`, `topo`'s `props::closed_form_of` and
  `props::rounding_bound`, `props::quad_lane::planar_face_about`,
  `plane_cap`, `polygon_face_about` and the carried faces' vector
  area).
- **`[geom-brep.face-anchored.closed]` A loop is read closed through
  its vertices.** Each edge, line or curved, contributes its carrier
  over its own span, and each end of the span is joined to its
  vertex's stored point by a straight segment. A vertex's segments are
  shared by the faces that meet at it and read in opposite senses by
  them, so over a closed shell the faces' vector areas sum to zero in
  ℝ and the shell's sum depends on no face's anchor and on no
  reference point. Inserting a vertex on an edge's carrier, as a
  section does when it cuts an edge, changes no reading: the carrier's
  pieces join back into the whole and the new segments have no length.
  A walk of line edges is not a second rule: there the carriers and
  segments are the polyhedron of the vertex points to rounding. A
  vertex's point is stated once (current means: keyed by the loop's
  vertex tag), so two edges cannot state one vertex two ways.
- **`[geom-brep.face-anchored.shape]` A face's flux is its position
  term plus its shape term.** About a reference `c`, a face's flux
  `∫ (x − c)·n dA` is read as `(a − c)·A⃗ + S(a)`: `a` the anchor's
  `at`, `A⃗ = ∫ n dA` the vector area over the closed loops
  (`.closed`, summed about `lever`), and `S(a) = ∫ (x − a)·n dA` the
  shape term, posed in the face's own frame. `S(a)` is two terms: the
  anchor's signed offset from the surface record times the face's
  area projected along the record's normal there, with a minus sign;
  and a curvature term, zero for a plane and of one sign over the
  face, measured to the same closed curve the position term reads. The
  offset is the one quantity read at the datum's distance, and it is
  evaluated from the stored record and points without rounding at that
  distance (current means: compensated arithmetic, `geom_core::exact`'s
  error-free sums and products carried in double-double); the
  curvature term reads only directions from the datum. A kind whose
  offset is not yet read that way is a defect with a row, never a pad,
  and the offset's rounding is never called irreducible (DESIGN
  `[verdicts]`: a formula amplified by a vanishing quantity is
  re-posed, never covered by K). A face's area follows the same rule:
  it is read over the face, never divided by a quantity that vanishes
  as the face flattens. Each kind's curvature term and area are
  current means, kept with its arm.
- **`[geom-brep.face-anchored.plane]` A plane's term is its boundary's
  flux, read through its record.** A plane's curvature term is zero,
  so its shape term is minus its anchor's offset from the record times
  its projected area. Over loops on the record the offset is zero and the
  term is the fan the face's own boundary spans from a point of the
  face. A face whose loops stand off its record, as a face a union's
  glue moved onto a record in band of its own, reads its record
  through the offset, which the error-free evaluation takes at the
  face's extent wherever the record's origin stands. Over a closed
  shell the fans meet at their shared segments (`.closed`), so the sum
  is the volume they bound about any reference. The interval lane
  encloses the same flux about the same anchor (`topo`'s
  `props::quad_lane::planar_face_about`: its part along the normal and
  a slack for the part across it), so the two scalars read one flux.
  Check 7 decides on that enclosure at a scalar that rounds; a scalar
  whose sums are already enclosures decides on its walk's own sum of
  this flux (`topo`'s `props::Round::certify`).
- **`[geom-brep.face-anchored.datum]` One re-anchoring, for
  coincidence.** `extent::anchored_at` slides a datum along the orbit
  its kind's symmetry forgets (`Forgets`) to the point of it nearest a
  given point: a plane's origin to that point's foot on the plane, a
  cylinder's axis origin to its foot on the axis. `surface_anchored_at`
  applies it to a surface. The carrier is unmoved; only where a reading
  takes the datum from moves. The coincidence verdict re-anchors a
  cylinder pair at the foot of its extent's centre
  (`carrier_eq::at_consumed_extent`). A face's measure reads no datum
  at a lever (`.shape`), so it needs no re-anchoring.
- **`[geom-brep.face-anchored.bound]`** `topo`'s `props::rounding_bound`
  levers each face's terms from the face's own extent: no term reads a
  datum beyond it.

The guards are `topo`'s
`sliding_every_record_along_its_symmetry_moves_no_reading` (every plane
record turned off its face's loops about a corner, which is not the
anchor, then every record slid far along its own symmetry, a tilted
cylinder's along its axis, changes no reading beyond rounding) and
`sweep`'s ring-on-cone rows (`one_body_reads_alike_in_both_orders`: one
body's volume enclosure is as wide in both operand orders).

## Offsets and shell (OFFSET-DESIGN O1–O6)

The *offset* of a surface `S` at signed distance `d` is the normal
pushforward `S_d(u,v) = S(u,v) + d·n(u,v)` along the unit chart normal
(`∂u × ∂v` normalized; positive `d` is along the stored normal, the
face's `sense` bit takes no part). *Shelling* turns a solid into a
thin-walled one: offset the boundary inward by the wall thickness and
either keep the hollow closed (a cavity) or open it through designated
faces, leaving annular rims where the wall shows.

**O1 — Analytic offsets are minted by struct-update; degeneracies refuse
at the door.** The analytic kinds close under offset (`offset.rs`,
`offset_surface`): plane `origin + d·normal`; cylinder and sphere
`radius + d`; torus `minor + d`; cone with `axis`, `half_angle`, `u_ref`
verbatim and the apex slid by `−axis·(d/sin α)`, i.e. the pure parameter
shift `v ↦ v + d·cot α` (`ConeOffset` states the apex, the shift and the
pointwise displacement as one derivation, along the continuous extension
of the opening nappe's normal field, so nappe attribution follows the
shift; the turn a face-outward distance owes that convention is the
consumer's, discharged at `topo::offset_nappe::face_nappe` for every
door that needs it). Refusals are named predicates over the *realized*
stored float,
decided before any mint: `offset_radius_floor` (margin `radius + d`;
`OffsetError::RadiusFloor`) and `ring_torus_convention` (`geom::RingTorus::of`,
the ring's one mint, on the realized minor: margin
`major − (minor + d)`; `TorusRing`). The cone has no door predicate
because nothing stored degenerates; whether a face's `v`-window crosses
the shifted apex is the consumer's question (`offset_apex_window` in
`topo/src/replace_face.rs`). NURBS refuses `NotClosedUnderOffset` into
the O2 lane. Self-intersection has no special case: where `d` reaches
the collapse threshold the door refuses (O3), never a silently looped
surface. Trimmed offsets and solved-distance offsets are not
implemented; nothing here forecloses them.

**O2 — The approximating surface lifts the `EdgeCurve` triple one
dimension.** The offset of a NURBS is not a NURBS (normalizing `n`
introduces a square root), so the kernel fits one and carries the
intent beside the fit (`geom/src/surfaces/approx.rs`):
`SurfaceDescription::Offset { base: Arc<NurbsSurface>, d }` is the
intensional layer and its only inhabitant (the canal blend is the next,
not built); `SurfaceSpec { description, fit, window }` is what an
`ApproxSurface` is made of, and the surface is geometry. Its certificate
sits on the face's slot (`topo`'s `SurfaceSlot`), whose cases are
private: `SurfaceSlot::certify(spec, certifier)` runs a certifier,
`SurfaceSlot::carried` carries a slot under an isometry, and
`SurfaceSlot::plain` refuses the approximating kind, so no face wears
an approximating surface without a certificate a door derived or
carried. The certifier is injected because the derivation lives one
crate up (`offset_fit.rs`) and is `f64`-only. The certifier
carries its own target, and every production certifier's is the run's
`Tol`, so the surface stores no tolerance and every re-derivation
classifies at the ε of the run that performs it (D4 ¶1). The base is an
owned `Arc`, not an arena key (layering, and `Surface` values travel
without an arena), and it is NURBS by type: analytic bases mint exactly
under O1 and never reach this door. Storage is the seventh variant
`Surface::Approx(Arc<ApproxSurface>)`, so every dispatch site must say
what it does with one: geometry questions (evaluation, boxes,
tessellation, pcurves, sections, C5) read the fit, O5's re-derivation
at rest reads the description, and the other kind-indexed questions
treat it as its own kind (the tangent span bounds decline it, the
census keys on the kind); dihedral classification reads its fit's
jet, as it reads a `Nurbs` face's (C7).

**O3 — The certificate is C2 lifted, on two meters the fit needs.** The
claim is `sup_(u,v) ‖S_fit − (S + d·n)‖ ≤ ε_precision`, pointwise in the
base's own chart parameters. Meters (`offset_meters.rs`, read off
`patch_bound.rs`'s per-cell control-hull enclosures): the *regularity
floor*, a certified lower bound on `‖S_u × S_v‖` (the area quotient's
least coefficient ratio along each piece's own direction, the
`PatchCell::m_inf` its sup is the companion of), classified by `offset_normal_floor` with
the patch's faster chart speed as lever (read from the norms of
coefficient vectors, D4 ¶2, as the floor's companion `sup‖S_u × S_v‖`
is), deliberately not `|d|`, since
whether the normal degenerates does not depend on `d`; and the
*collapse headroom*, principal curvatures `[κ_lo, κ_hi]` from the closed
form of the two fundamental forms, refusing through
`offset_curvature_headroom` when `|d|` reaches `1/κ` on the folding side.
Both bound conservatively (they can refuse a regular patch, never accept
a degenerate one). The fit (`offset_fit.rs`) is the NURBS Book's A9.4
grid interpolation at the base's own parameters, then a
certify-and-insert loop that refines the cells carrying the sup until
every cell certifies or the crate's stop rule (`crate::descent`)
refuses naming what stopped it — `SeedOverCap` before any round,
against the cap on a grid's total sample count; `WallReached`, naming
that cap or the cumulative budget on the samples fitted over all the
rounds (`OFFSET_FIT_WORK`); `RefinementStalled` on two idle rounds,
the second marked in both directions; the last two carry the last grid's bound
and the smallest any round reached (`BestBound`, whose doc states when a
request at it certifies); `BoundNotFinite`, carrying that smallest
finite bound or none, when the last grid's bound is not finite;
A9.10's downward knot-removal compression is not built.
`OffsetCertificate` has two limbs: `on_locus_max`, a sampled residual
that steers, and `hull_sup`, the certified bound via
`spline::compose::patch` over the rationalized composites
`X = Ẽ·Ẽ − d²·w̃²` and `Y = Ẽ × M̃`, which are small exactly when the
fit is good, plus the sign witness `D = Ẽ·M̃`. `D` does double duty:
it proves `E·n` carries `d`'s sign, and it floors `‖E‖` at
`|D|/(w̃·‖M̃‖)` — the reading of the three components TOGETHER, which
is what keeps a small-`|d|` bound near `|d|`'s own scale where the
componentwise mignitude of `Ẽ` collapses on a rotating normal. A
rational base is ordinary here: its weights decide only which terms
`M̃ = w³·m` carries, and the rational quarter cylinder certifies
through this door — `offset_surface` is where a NURBS base refuses
typed, `NotClosedUnderOffset` on every one of them, rational or not,
because normalizing the chart normal is what breaks rationality. This
fit is the approximating-surface route that refusal names.

**O4 — What shell is.** `shell(B, t) := B − offset_inward(B, t)` by
definition, boolean-family; its execution never runs the crossing
pipeline. An open shell is unrepresentable by construction (every edge
has exactly two half-edges; D1 is manifold-first), and shell does not
need one. *Sealed* (`topo::shell`): one clone with every boundary face
moved to its inward offset, every chart of a solid at once (a chart is
body-wide, and each solid's own faces are grouped by chart; all-planar
solids through `offset_planes_together`, which solves each corner
against all moved planes; planes meeting revolved walls through
`offset_charts_together`; anything else through
`offset_surfaces_together`, which derives each edge as the section of
its two moved surfaces, transporting it only where both sides' offset
actions agree on it, and each corner as a root of the moved surfaces
meeting it; the first two are its closed forms, and
`replace_faces_offset` is its one-chart spelling), then inserted
through the shared void-insertion door `boolean::voids::insert_void`
with the construction's own d-vs-reach margins carried as
`VoidContainment::Carried` evidence; the door never derives
containment. Every boundary thickens, the outer shell inward and each
void outward by the same signed distance (a void's faces are wound with
their material side outward), and each void moves with its dilated twin
into a solid of its own: for `k` voids the result holds `k + 1` solids
and `2(k + 1)` shells, every operand shell surviving under its key. The
invariant this
preserves is that every cavity is born through that one door (three
producers: boolean subtraction, shell, the full revolve of a holed
profile). *Opened* (`shell_open`): the sealed construction, then each
designated chart's cavity counterpart offset back outward onto it and
the pair reduced by rim surgery (`canonicalize_chart`, `kfmrh`) to one
annular rim face. Nothing opens; the result is closed, the designated
shell's thin solid is single-shell (a hollow operand's other thin
solids keep their two), and the invariant is closure, not genus (one
opening is a cup, genus 0). Refusals: a wall past a curved face's reach
at O1's floor, inverted cavity walls at edge re-attachment, two facing
planar walls closer than `2t` (`WallClearance`), and two planar walls at
an angle whose moved regions cross (`OffsetsCross`); curved walls
have no clearance gate yet (Open, below). A fitted
face's edge with a plane is their section over the fit through the old
edge's middle (`ImplicitSection::branch_at`, C5): the branch there, the
fit's boundary row where a `Side` region holds the middle (the plane
holds that row within the band), a refusal by the corner where a
`Corner` region does, and `NoBranch` where the middle settles outside
the fit's window; and a row
of its fit whose sides both move with it — a seam the face shares with
itself, or a plane along whose normal every cross-row step of the old
net's two rows at that end runs, all one way, the two rows' weights
equal (which puts the fit's normal in the plane along the row; a plane
containing it otherwise takes the section) — is extracted from the new
fit, at the row its iso image names. Its corners are the planes' roots
along those edges, a section's sought from its end at the corner; the
fit itself is not rooted, and a corner no root of which lies on a moved
fit refuses (`CornerSection`, naming the corner's vertex and an edge of
the fit meeting it). A fitted face's edge with a spline face or another fit, moved or held,
is their NURBS × NURBS section through the old edge's middle
(`Section::branch_at`), in the old edge's sense; a refusal of that
trace is reported as from the old edge's middle (`FromMiddle`).
Measured: a crease
between two moved fits derives there (the shelled twisted loft's four
wall–wall seams at ε = 1e-6), and a seam where the two are tangent (a
smooth one) refuses by the section's transversality decision. A wall
moved alone beside a held spline wall refuses at that seam, typed by
whichever reading of the section meets it first: inward, the boundary
pass does not resolve the side the section runs along
(`PairBoundaryUnresolved`); outward, the old edge's middle settles
outside the fit's window, the moved fit no longer meeting the held wall
there (`NoBranch`, as at a plane), or, where the move is far inside ε, the
boundary pass refuses as inward or the trace loses the section at the
side (`CrossingUnmatched`, or the step-progress decision). A concave
crease's section lies outside both fits' windows; no row measures its
verdict. Its other boundary refuses: `Approx`
against a curved analytic face (`NeighborPairUnroutable`, naming
`Approx`); by
`FittedBoundaryUnsupported`, a curve on the fit that is no line of its
chart, or a line along a seam the face shares with itself that holds
neither parameter fixed, a scaffold edge, and a seam the face shares
with itself not described as an image on its own chart; a section
outside the fit's window (the section's own verdict); and a scalar with
no fit or section lane (`ApproxLaneUnsupported`,
`NurbsLaneUnsupported`).

**O5 — The validator reads a certificate by its support, per face as
per edge.** A certificate is a fact about its support, the exact data
it reads: one the kernel derived in this process is read wherever
that support is bit-identical, and derived wherever it is not; a
stored certificate whose support differs is never read, and none is
read from outside the process (a document persists the recipe, an
import derives its own). Where the support has moved, `validate.rs`
re-runs the O3 derivation on an `Approx` face through
`geom_brep::OffsetFitLane::recertify`, the door the pass takes as a
parameter (`ApproxCertification` on failure; `ApproxLaneUnsupported`
where the scalar's seam hands the pass no door). An `Approx`
face's dihedral marks are read from its fit's parametric jet, as a
`Nurbs` face's are (C7).

**O6 — Sequencing and the demo gates.** The units are landed in the
order O1 → O3 meters and fit → O2 storage → face replacement and shell.
Live gates, each named where it refuses: the area enclosure is
unmetered; rational
pcurve quadrature refuses typed; the Klein bottle's BULB wall pairs wait on
the `cylinder × torus` and `cone × torus` arms — its own two rims. The
bulb has no cone-abutting-cylinder adjacency at all: its flare is
bracketed by two tori, by construction.

## Edge descriptions

How `geom-brep` keeps DESIGN `[edges]`: the text DESIGN held before its
rules and mechanics were split (2026-10-18), verbatim. Bracketed ids are
`docs/DESIGN.md`'s clauses.

**Background: pcurves.** A surface is a map `S(u,v) → ℝ³`. A face is a
region of that surface's parameter plane, and each boundary edge is
therefore also a curve `P(t) → (u,v)` in that plane — the *pcurve*. An
edge shared by two faces classically carries three representations: a
3-D curve plus one pcurve per adjacent face, with the consistency
requirement `Sᵢ(Pᵢ(t)) ≈ C(t)`. Pcurves are not optional — trimming,
tessellation and intersection marching happen in (u,v) — and the
redundancy among peer representations is a classic bug farm.

**Our rule:** an edge's geometry is stored as an *intensional
description* of what the locus **is**; every concrete representation
(the 3-D carrier, both pcurves) is a derived cache carrying a certified
residual bound against the described locus ([tolerance.residuals]). The type is
`EdgeDescription<T>` (`crates/geom-brep/src/description.rs`):

```text
EdgeDescription =
  | Intersection        { pair, selector }   -- a curve of S₁∩S₂, `pair` the set
                                             -- {S₁, S₂}, unordered; the selector
                                             -- picks which curve: a witness
                                             -- (the branch through a point, also
                                             -- the marching seed) or a structural
                                             -- selector (a construction's
                                             -- pushforward); whether the surfaces
                                             -- cross (read `Intersection`) or touch
                                             -- to order k (read `TangentIntersection`)
                                             -- is what the certificate reads, never
                                             -- a second stored record
  | Chart(ChartCurve)                        -- a curve ONE surface's chart defines:
                                             -- (surface, Pcurve) with a `wrap` flag
                                             -- (iso-lines, seams, same-surface splits)
  | Scaffold(MappedCurve)                    -- construction-time pushforward of a
                                             -- lower-dim entity; never at rest
```

A two-surface edge is always a curve of the two surfaces' intersection,
and its selector says which: no two-surface edge is conventional. The
selector follows one question, asked of the geometry and never of where
the body came from: **is the curve known in advance?** Where it is —
the surfaces' contact or crossing has a closed form (a ruling where a
plane meets a cylinder or a swept wall, a circle where coaxial surfaces
of revolution meet, a row or column of a swept or skinned wall), or the
curve was chosen to lie in a region where the two surfaces overlap in
2-D — the selector is **structural**: that closed form, picking the
curve exactly whatever the contact order, certified by its own meter and
incidence on each surface, each read through that surface's own
chart-image certificate (the one meter every pcurve carries). A
construction that knows the curve (a profile vertex swept, a section
placed, a section vertex skinned through a loft's sections) states that
closed form directly, and an import recovers the same closed form from
the same geometry, so a native body and its imported copy carry the same
selector: the closed form is a property of the surfaces, not of the
history. Where the curve must be derived numerically from the geometry
— a crossing or tangency with no closed form — the selector is a
**witness**, the branch through a point, admitted only where its margin
certifies: transversality for a crossing, the order-k jet system's
margin for a tangency of order k, each taken across the locus, over the
faces, never along the edge. A construction therefore never classifies
its own joins by measurement, and the sketch's joint class is the one
reading of their kind. A curve no lane can yet select refuses typed,
naming the lane, native or imported alike; a coincidence of two surfaces
in band is refused at the structural act that made them adjacent. A locus one chart defines
(parameterization seams — infinite-order contact, the seam's position
pure convention; iso-lines; splits whose two faces share one surface) is `Chart`: one (surface,
`Pcurve`) form covers all of them (PCURVE-UNIFY-DESIGN); the exact
classes stay as certification lanes, not variants. A `MappedCurve`
survives as the `Scaffold` payload, as a structural selector and as the
`EdgeAuthority` record — one authoritative source, never two peer
representations needing cross-reconciliation.

**Deliberately omitted: an `Explicit` (extensional) variant.** Taken as
an unconditional challenge: every edge must have an intensional
description — there is no escape hatch, so it cannot be reached for
when not absolutely necessary. This holds for imported geometry ([import]):
the intrinsic variants are checkable properties of the geometry as it
now stands, and a closed-form selector is a property of the surfaces,
so extensional input is *adopted* by recovering the selector a native
body would carry, or refuses typed where no lane recovers one. What import pressure-tests is the completeness of the
taxonomy (imported fillets force `TangentIntersection`), not the need
for a fallback.

**Validity predicates with margins.** `Intersection` requires
*transversality*: normals of S₁, S₂ linearly independent along the
locus, so the implicit function theorem makes S₁∩S₂ locally a
1-manifold; the margin (angle between normals) governs the conditioning
of every derived cache. A branch may end at a *node*, a point where
it crosses another branch of the same pair and the two surfaces are
tangent, or one is a cone singular there, at its apex (two equal cylinders with intersecting axes: their section is
two ellipses crossing at p ± r·unit(â₁×â₂)); there the section is one
connected set, so the witness selects the branch, and transversality
holds on the open edge, which is where certification samples it. A tangency's validity sits one
differential order up: surfaces coincident within ε and normal-parallel
within the derived angular threshold ε·κ_rel ([tolerance.epsilon]: lever arm
r = 1/κ_rel) *along* the locus, separating quadratically *transverse*
to it (relative normal curvature bounded away from zero — otherwise the
surfaces osculate over a patch and the "locus" is not a curve).
Reconstructing a tangency locus is well-conditioned *despite* the
tangency because its defining system includes the first-order
normal-alignment equations: the normal angle grows linearly with
transverse distance, and the curvature difference is the
implicit-function-theorem denominator for that jet system. Order-k
contact generalizes: defining equations from the k-jet, margin at order
k+1, so a curvature-continuous join (k = 3) is read as a tangency where
its third-order separation certifies, not left under-determined. In the intrinsic variants "the locus lies on both surfaces" holds
*by definition*; only the caches need certification. Vertices
generalize the same way (three surfaces / endpoint of a locus, with a
witness). A locus in the ambiguous band — a dihedral within a few
derived angular thresholds of tangent, certifiable as neither — fails
loudly at construction exactly as at import; a conventional description
is not an escape hatch from ill-conditioned geometry. An edge whose
stations read definitely transverse at some and definitely smooth at
others is such a locus: the dihedral is continuous along it, so the two
readings bracket an in-band point the schedule did not sample, and it
refuses typed, naming the two stations.

**Prefer-intrinsic rule, tier-3-enforced.** Every two-surface edge is
intrinsic, and its selector is decided by the geometry alone: a closed
form where one exists, a witness where the curve must be derived. A
fillet we build carries its rolling ball's contact rail; a sweep carries
the ruling its profile vertex sweeps out, whatever the joint's contact
order; an imported copy of either recovers the same closed form. A
closed form that selects the curve is description, not history; [identity]
provenance stays the record of who built the edge, and native and
imported bodies carry identical descriptions. At rest, a witness
selector must certify its reading:
a definitely-transverse locus as `Intersection` (`TransverseNotIntrinsic`
otherwise), a jet-determinate tangency as `TangentIntersection`
(`TangentNotIntrinsic`, where `geom_brep::tangent_certificate_lane`
admits the class). The rule needs two surfaces and a definite reading, so
a wrap edge (one surface), an edge whose dihedral is not read
definitely (in band), and an edge beside a spline face fall outside
it: beside a spline face the dihedral is read (C7), and no selector is
demanded.
An unenforced preference drifts silently — exactly the failure shape this
document exists to kill.

**Witness contract.** "Selected by the witness point" is verifiable only
if the witness is *pinned*: the stored witness IS the carrier's
mid-parameter point, enforced by certification (`WitnessMidpoint`).
Pinning removes the aliasing freedom that let any point on the
component certify, including points encoding a wrong winding; residual
freedom is documented where it is geometrically invisible (circles:
whole-period translation). Every op that mints an `Intersection`
computes the witness as carrier(mid) in the certification schedule's
own association order.

This makes [identity]'s provenance load-bearing rather than bookkeeping: the
intensional description largely *is* the provenance.

## Open

- Shell's curved wall clearance: two facing curved walls closer than
  `2t` shell to a self-intersecting cavity that tier 3 does not catch
  (`wall_clearance` gates planar operands only). Ev ruled B on #1737:
  the clearance engine's body-level half moves into `topo` behind the
  interval scalar, and the curved gate at the shell door reads it.
  The engine has not moved yet (`editor_core::clearance`); the work is
  CLEAR's (`shell-curved-wall-clearance-window`, parked on
  `shell-curved-clearance-consumer`).
- Corner taxonomy: a built end's kind (patch, cut-off, mitre, overrun)
  is the blend's private verdict with no public tag; the finer run-out
  taxonomy (per-end assignment,
  setback parameters) is reserved for the design that implements
  run-outs.

## Parameterization conventions

Moved from DESIGN `[topology]` on 2026-10-17. Bracketed ids (`[topology]`, `[coincidence]` …) are `docs/DESIGN.md`'s clauses.

- **Parameterization conventions** (authoritative text in the `geom`
  crate docs and its `curves`/`surfaces` modules): curve entities are
  complete loci; a construction states an edge's bounds from the
  quantity that defines them (for example a segment's length, an arc's
  span, an extrusion distance, a knot domain, a split's certified
  parameter), and the vertices certify them: certification's endpoint
  pinning (check 3) reads the carrier at the stored bounds against the
  `he_plus`-forward vertices, and its interval-span check (check 2)
  enforces forward, nonzero, ≤ one-period spans. The vertices are the authority the bounds are
  certified against, not their source; where the vertices are the only
  definition (a line between two computed points), their distance is
  the definition. Shared azimuthal frame for all revolution
  surfaces (axis = +a₃, v_ref = axis × u_ref, seam at u_ref — for
  revolved bodies u = 0 IS the profile half-plane); sphere uses
  latitude; cone v = slant length with the apex a true chart
  singularity (poison normal, never sampled); normals are the chart's
  ∂u × ∂v with no "outward" contract — topology carries sense. A seam
  (a **wrap edge**) is a property of a face, not a place on its
  surface: an edge both of whose sides bound one face, across which
  that face's chart domain closes in one of its periodic directions.
  Where it sits is where the construction cut the wall — the profile
  vertex — read off the edge's carrier through the chart (a meridian
  wraps u, a torus parallel wraps v, a closed spline net's boundary
  column wraps u), so the mirror-nappe cone's chart u = 0 needs no
  spatial pin. A wall keeps the cuts its author wrote and the kernel
  adds none: a one-segment closed loop sweeps to one wall with one wrap
  edge, a k-piece loop to k walls on one surface key.
