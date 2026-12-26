//! **The section certificate: a face pair's section, classified, and
//! every component of it either evidenced by the crossing layer or
//! proved not to lie inside both faces.**
//!
//! # The class it closes
//!
//! A face `F` of one operand can meet a face `G` of the other in a
//! closed loop interior to both faces: a loop that touches no edge of
//! either body. No edge event marks it, the join cuts nothing along it,
//! and on the crossings path face-region propagation carries each face's
//! side across it from regions the crossings elsewhere did cut. On the
//! no-crossings path the vertex probe sees each shell outside the other.
//! Either way the result is a valid body that is wrong: the overlap is
//! counted twice under ∪ and dropped under ∩ and ∖.
//!
//! # The evidence lemma (L1)
//!
//! Let `Σ = carrier(F) ∩ carrier(G)` and `γ` a connected component of
//! it. If `γ ∩ F ∩ G ≠ ∅` and `γ ⊄ int F ∩ int G`, some point `x` of
//! `γ ∩ F ∩ G` lies on an edge of one face inside the other: either
//! `γ ⊂ F ∩ G` and `x` is a point of `γ` on a boundary, or `x` is a
//! relative boundary point of the proper closed subset `γ ∩ F ∩ G` of
//! the connected `γ`. The sweep examines every edge × face pair whose
//! boxes overlap and which the narrow phase (`separating`)
//! does not certify apart, and records the contact there, or refuses
//! (premise **S**); a pair certified apart has no point to record. So the components no event can evidence are exactly those
//! with `γ ⊂ int F ∩ int G`, and the certificate's job is to prove, per
//! component, that `γ ∩ F ∩ G = ∅` or `γ ⊄ int F ∩ int G`.
//!
//! An event on a pair is a point of SOME component: with `Σ = γ₁ ∪ γ₂`
//! an event on `γ₁` says nothing of `γ₂`. So events are read in two
//! places only: W4, where the section has exactly one component, and
//! the no-event decision.
//!
//! # The two faces asked first (F1)
//!
//! A surface goes on past its face, and what it does there says nothing of
//! the pair: a spline wall may graze, touch or run along a cylinder wholly
//! past the cylinder face's rim. So a spline face against a face on an
//! implicit surface is asked first whether a closed loop of `Σ` can lie
//! inside both ([`super::faces_first`], over
//! `geom_brep::pair_section::spline_implicit`'s `faces`, where the proof
//! is). Where it cannot, the pair is cleared whole, whatever its surfaces
//! do off the faces. The stage is asked before the section is classified,
//! only clears, and on a decline the pair is read as below.
//!
//! A clear leaves two kinds of closed loop to others. One that crosses a
//! side of the wall's chart is W1′'s, so every side a loop may cross must
//! bound the wall's face. One that lies whole within the band of an edge of
//! the implicit face is **on** that edge, and the edge's own read against
//! the spline face answers for it (S′, below).
//!
//! The no-crossings path needs `Σ ∩ int F ∩ int G = ∅`, and it follows as
//! under W4: every other component inside both interiors lies in cells of
//! the wall where the surfaces are decided transverse, so the walk along it
//! leaves one face across an edge that crosses the other (S), or it is
//! within the band of an edge (S′).
//!
//! **Two implicit faces**, neither a plane's, are asked the same question
//! by the same rule (`geom_brep`'s `faces::read_implicit`), and it leaves no
//! loop to an edge, so S′ is not leaned on there. The surfaces' closed forms
//! cost far less than the faces' reading, and each of the two is a proof
//! whatever the other says, so there the faces are asked only before a march
//! would be run, and where the surfaces' reading refuses, short of a
//! certified loop (`ops::pair_verdict`).
//!
//! # The witnesses, per component
//!
//! - **W0, apart**: the section has no component: a closed form counts
//!   none, or the march, whose exhaustiveness receipt accounts every
//!   cell of the pose's ball, finds no branch.
//! - **W1, unbounded**: faces are compact, so `γ ⊄ F`.
//! - **W1′, reaching a chart's boundary**: `γ` reaches a side of the
//!   parameter rectangle of `X`'s surface in a channel the chart does
//!   not close. `X` is a region of its one rectangle chart bounded by its
//!   loops' pcurves (C4), and in an open channel no pcurve wraps past the
//!   side, so a point of that side lying in `X` lies on a pcurve, an edge
//!   of `X`, and one lying outside `X` puts `γ` partly outside it. Either
//!   way `γ ⊄ int X`. A side in a closed channel is a seam the face may
//!   lie across with no edge on it (a seamless band, or a patch across
//!   the seam whose loops lift closed), so reaching it clears nothing:
//!   this is read per surface from the chart the loop walk reads
//!   (`pcurves::chart_closed_channels`), never assumed of a kind. Nor
//!   does a collapsed side clear, one the chart maps to a point (a
//!   revolved dome's pole): no pcurve need run along it, so `X` may hold
//!   the point with no edge there and `γ` pass through it inside `X`. A
//!   side clears only where its net row is decided to span more than a
//!   point (`pcurves::chart_side_bounds`), whatever else refuses the
//!   pose first. A `Side` region is certified only to lie within its reach of the
//!   side; it is reported where the side lies within the band of the
//!   other face's plane, so the side's points in `X` lie on an edge of
//!   `X` within the band of that face, a contact the sweep records or
//!   refuses (S). That is all the crossings path needs. The no-crossings
//!   path needs `γ ∩ int F ∩ int G = ∅`, and it follows as under W4:
//!   `γ` reaches past `int X`, so were it to meet `int F ∩ int G` a walk
//!   along `γ` from that point would leave `F` (or `G`) at a point of an
//!   edge of one face lying on the other's carrier inside it. That edge
//!   crosses the other face, a crossing the sweep records or refuses
//!   (S), and the run would not be on the no-crossings path; where the
//!   carriers are tangent along `γ` the classification reads the pinch
//!   and refuses R-tan first. With a spline face on the pair this leans
//!   on S for the edges against a spline face, as W1 and W2 lean on it
//!   for the cylinder, cone and torus; it is what lets the containment
//!   fallback clear a spline wall flush on a plane by its `Side` region.
//! - **W2, essential**: `γ` is essential on the carrier of `X` (it winds
//!   about the axis, or around the tube) and `X` reads [`Sheet::One`]:
//!   every closed curve in `int X` lifts to a closed curve with zero
//!   winding in every periodic channel, read off `X`'s loop walk
//!   (`ops::ChartCache::describes`), so `γ ⊄ int X`. (A section curve
//!   that is not closed — a ruling — is not inside a compact face at
//!   all.) That is all the certificate needs: a `γ` that meets `F ∩ G`
//!   and is not inside `int F ∩ int G` carries an event (L1). This is
//!   checked per FACE, never assumed of a kind: a seamless periodic
//!   band — one face closing on itself with no meridian edge — has two
//!   loops that each wind, and loses W2. A face whose walk refuses
//!   reads [`Sheet::Unread`], and a component nothing else clears
//!   refuses R-unread rather than R-undec.
//! - **W3, a witness point `Out`**: one point of `γ`, certified outside
//!   `F` or outside `G` (by the face's region on a curved face, by
//!   `contfp` on a plane), so `γ ⊄ F ∩ G`. A closed form names the point
//!   on `γ`; a marched loop names its carrier's middle point, within the
//!   loop's pad of `γ` ([`Component::pad`]), and is read out of a face
//!   only past the band padded by twice that.
//! - **W4, a lone evented component**: `Σ` has exactly one component and
//!   the pair has an event. The event's vertex lies on `Σ` within the
//!   band, hence on `γ`, and on an edge of `F` or `G`, so
//!   `γ ⊄ int F ∩ int G`. That is all the crossings path needs, since
//!   the join cuts along every crossing. The no-crossings path needs
//!   more, `γ ∩ int F ∩ int G = ∅`, and it follows there: were `γ` to
//!   meet `int F ∩ int G` and not lie in it, a walk along `γ` from such
//!   a point would leave `F` (or `G`) at a point of an edge of `F` lying
//!   on `G`'s carrier inside `G`. Where the carriers are transverse that
//!   edge crosses `G`, a crossing the sweep records or refuses (S), and
//!   the path would not be the no-crossings one; where they are tangent
//!   along `γ` the classification reads the pinch first and refuses
//!   R-tan, before any witness.
//! - **The no-event decision**: with no event on the pair,
//!   `γ ∩ F ∩ G` has no relative boundary point, so it is empty or all
//!   of `γ`, and one point decides. A witness strictly inside both faces
//!   is a **definite interior loop** (R-loop). Anything else, a witness
//!   on a boundary or with no verdict, refuses undecided (R-undec).
//!
//! One witness point per component is complete on the arms below: a
//! lone component is cleared by W4 or decided by its point, and a
//! component essential or unbounded on a carrier is cleared by W1 or W2.
//! A component's essentiality is the arm's claim, and an arm that does
//! not read it claims none: such a component, like a null one, is
//! cleared only by its witness. A section with a component no claim
//! clears beside others clears each by its witness or, with an event on
//! the pair, refuses R-undec, since
//! the event may lie on another component: cone × sphere, where a ball
//! beside the apex can meet each nappe in one null loop (with the apex
//! outside the ball no nappe can carry essential curves while the other
//! carries a loop); a cone against an oblique cylinder or another cone
//! in general pose, whose section can hold several loops null on both
//! carriers; and torus × square cylinder, where a wall biting the tube's
//! inner side leaves a null loop beside two essential ones and one
//! cutting its top leaves two null loops; and torus × parallel-axis
//! torus, which claims no component essential, so every part it lists
//! is cleared by its witness or refuses (the lily's stem and arch walls
//! meet in two loops, mirror images across the plane of the axes).
//!
//! # The refusals
//!
//! - **R-reach**: a kind pair or pose with no arm (torus against a
//!   cylinder neither parallel nor square to its axis, a torus tilted
//!   to it; a cone whose apex lies on a torus off its axis, a node or a
//!   touch the march does not end at; a NURBS or approximated
//!   face paired with a cone or a spindle, or with a cylinder, sphere or
//!   torus in a pose its classification neither certifies apart nor
//!   reads loop-free, C3's whole reading being the plane's alone; and a
//!   spline pair the whole reading refused short of a tangency). Every
//!   pair with a face that is not a
//!   plane is examined; two planes meet in a line, which W1 clears.
//! - **R-tan**: a classification margin `Zero` or undecided — a
//!   tangency, where components pinch and the count is not certified;
//!   on a spline section, a tangency the march meets, or the section
//!   grazing or running along a side of the wall's rectangle (on two
//!   spline faces, one no shared row or corner handed in covers, or a
//!   handed-in row the walls are tangent along at a point).
//!   A margin decided `Zero` where the carriers touch at one point is a
//!   touch instead (below), and refuses R-tan only when it is not
//!   certified out of either face.
//! - **R-order**: a crossing of the carriers the closed form cannot
//!   place on either side of a line it reads the section by. On the
//!   square wall, a fold or a strip crossing within the band of the
//!   torus's top or bottom parallel, where the tube's sheets join: the
//!   carriers cross there, but which side it falls on decides how the
//!   folds pair. A side left undecided in the band's gap refuses alike.
//! - **R-loop** and **R-undec**: the no-event decision, above.
//! - **R-unread**: as R-undec, on a component W2 would have cleared had
//!   the face's walk read.
//! - **R-lane** and **R-march**: a pair whose components no closed form
//!   counts (a general cylinder × torus or torus × torus pose) is read
//!   from its march; at a scalar with no march it refuses R-lane, naming
//!   the scalar, and where the march or the reading of its loops refuses,
//!   R-march.
//! - **Lone-vertex loops** refuse per pair (below).
//!
//! # A touch
//!
//! A margin decided `Zero` on an arm that reads the carriers meeting at
//! one point `at` in the exact pose, C1's point touch, is a touch where
//! the arm also claims its **near band** `W` one piece: the points of
//! either carrier where the other stands within the decided margin `m`
//! (the zero band and the slack the arm's reading carries, at most
//! `2ε`), in every pose the margin admits, form one connected region
//! holding `at` and every component of the section.
//!
//! - Sphere × plane, sphere × sphere (outside one another, or inside with
//!   their centres decided apart), sphere × cylinder at its nearest
//!   ruling with the girdle decided (the ball clear of the axis), and
//!   skew cylinders outside one another: `W` is a small disc.
//! - A torus against a plane, a sphere centred off its core, or a wall
//!   parallel to its axis whose axis misses the tube, at a point extreme
//!   of the partner's **level function** over the torus (the plane's
//!   height, the distance from the sphere's centre or the wall's axis),
//!   on the tube's outer half or its inner. On these arms the function
//!   has only the critical points every function on a torus must have,
//!   one minimum, one maximum and two saddles, and its band about either
//!   extreme is one disc in every pose the margin admits whatever its
//!   other critical values do: each component of the band holds a local
//!   extreme or spans the band, and there are no local extremes but those
//!   two.
//!
//! A tangency at a saddle (C1's crossing touch), along a whole parallel
//! (a coaxial partner, a plane normal to the axis) or a meridian (a
//! sphere centred on the core), against a wall through the tube, with a
//! margin left undecided, or on a marched or general pose refuses R-tan,
//! as does every other pinch, where components meet or one becomes two.
//!
//! **The argument is L1 over `W`.** On a pair with no event, the touch
//! clears when `at` places `Out` of either face. Were a component `γ` of
//! the section inside `int F ∩ int G`, the set `P` of the points of `W`
//! that lie in `F` and over `G` would hold `γ` and not `at`, so, `W`
//! being connected, `P` would have a relative boundary point in `W`.
//! There an edge of `F` stands over `G`, or one of `G` over `F`, within
//! `m` of the other carrier: an edge the sweep records or refuses (S′,
//! below), and the pair would carry an event. So with no event `P` is
//! empty. A pair with an event refuses R-tan at a touch, since the
//! argument needs the pair's own silence.
//!
//! **`at` is the actual pose's deepest point**, never one read off the
//! exact pose a reading idealises: exactly for the plane's foot and the
//! sphere's nearest or farthest point, read off the partner as it stands;
//! to first order for the parallel wall's, read off its own axis rather
//! than the parallel reading's pivot, the residual second order in the
//! tilt the pose admits (at most the band over the lever), below 1e-18
//! at ε = 1e-9. In a pose where the carriers cross, the section bounds the cap
//! of the torus the partner reaches past, which holds `at`, so `P`'s
//! boundary lies in that cap, where the partner stands inside the torus
//! solid (a plane's height and a distance from a line the solid does not
//! reach take their range over the solid on its surface). An edge there
//! is a straight edge of the partner inside the solid, or a circle (a
//! torus face's parallel or meridian, a sphere's or a wall's rim), within
//! `m` of the other carrier. Read off an idealised pose instead, `at` can
//! stand outside the cap, where the partner's edges stand outside the
//! solid, which S′ does not cover.
//!
//! # Premises, each at its site
//!
//! - **S′**, the sweep at a touch: every edge within the touch's margin
//!   `m ≤ 2ε` of the other carrier, over the other face, on the side "A
//!   touch" places it, is recorded or refused. S covers the edges that
//!   meet the other face; a touch reads the ones that come near it. The
//!   doors the sweep reads such an edge by (`reduce.rs` `wall_crossing`)
//!   answer a tangency, escalate, or name a root within `2ε` of the
//!   carrier, and go silent only on a clearance decided past `Kε`: at a
//!   torus point touch, line × torus inside the solid (a plane's or a
//!   wall's straight edge), circle × torus on either side, and circle ×
//!   plane, sphere and wall (a torus face's circles); at the one-point
//!   touches of a sphere or a wall against a plane, a sphere or a wall,
//!   line × wall and line × sphere on either side (the reduction's belly
//!   branch, its miss a discriminant decided as a depth in metres; a
//!   segment whose ends are decided inside stands past `Kε` throughout,
//!   the residual being convex along a line) and the circle doors
//!   (`section_cert_touch_doors_rows`). Line × torus is silent
//!   within the band outside the solid
//!   (`work/germ/the-line-torus-door-misses-silently-within-the-band.md`),
//!   the side a touch at a saddle or along a parallel leans on; and a
//!   segment inside the solid whose shallowest point stands 4ε–9ε deep
//!   reads as no event
//!   (`work/germ/a-segment-just-inside-a-torus-reads-no-event.md`), past
//!   the `2ε` a point touch needs.
//! - **S′, at the end of an implicit face against a spline one** (F1): an
//!   edge of the implicit face that a closed loop of the section inside
//!   both faces stays within the band of is recorded or refused, and so is
//!   one with a touch or a tangency of the surfaces within ε of it. The rim's
//!   read against the wall finds it within the band all along the loop, and
//!   refuses to the band's far edge, where F1 leaves a loop to the rim to
//!   ε alone (`geom_brep`'s `faces/rows.rs` holds the two side by side).
//! - **S**, sweep completeness. It holds with the conic × plane lane
//!   (`reduce.rs` `sweep_direction`) examining every root, not only the
//!   first, and giving a conic that lies in the face's plane the line
//!   lane's endpoint treatment: its endpoints are recorded or
//!   certified `Out`, and its interior is evidenced through the
//!   neighbour faces as a coplanar line's is.
//! - **The ring torus**, `R > r > 0`, which a torus holds
//!   ([`geom::RingTorus`]): the component counts of the torus arms need
//!   genus 1.
//! - **Event vertices lie on `Σ` within the band**, the posture every
//!   contact record takes.
//! - **Witness points are within rounding of `Σ`** on `f64` — of their
//!   own distance from each carrier's anchor, not of a form that squares
//!   it — and enclosures of it on the interval lane; containment is
//!   decided on the band, and a point it cannot decide is not a witness.
//!   A spline section's witness is the wall's point at the middle of
//!   the branch's pcurve, with a point of the section bracketed within a
//!   certified metre bound of it inside the branch's own tube window
//!   (`geom_brep::pair_section::spline_implicit`), so the bracketed point
//!   is `γ`'s; that bound is its pad ([`Component::pad`]).
//! - **Lone-vertex loops.** The sweep is edge-driven, so a vertex of a
//!   `LoopBoundary::Empty` loop is never examined. That does not break
//!   L1 on its own: `F` surrounds its lone vertex on every side, so the
//!   vertex is a relative boundary point of `γ ∩ F ∩ G` only where it
//!   also lies on `∂G`, whose edges the sweep does examine; and
//!   W2 reads the face's region as its cycles bound it, so it covers
//!   the vertex too. What the sweep cannot see is a component
//!   in `F ∩ G` whose only boundary point is the lone vertex. That is an
//!   interior loop to every witness here except that it touches a
//!   vertex; the no-event decision would refuse it anyway, but nothing
//!   builds such a face at rest (tier 2 bans empty loops), so a pair
//!   whose face carries one refuses outright rather than resting an
//!   answer on that argument.
//!
//! # The angular margins (the lever and its pivot)
//!
//! Two margins are angles: the tilt between two axes, decided before a
//! parallel or coaxial reading is taken. `decide` meters in metres, so
//! each is levered by the distance over which the tilt can act on the
//! section. The section matters only inside the pair's **reach**
//! ([`Reach`]): the ball where the two faces' covers meet, widened by
//! the band's sweep tolerance (`cover::meet_within`).
//!
//! - **The pivot.** An offset between two nearly parallel axes is read
//!   at the partner axis's point nearest the reach's centre, never at
//!   the axis's stored origin: the stored origin can stand anywhere on
//!   the line (a kilometre away), and an axis tilted by `ε` drifts by
//!   `ε` times that distance. Read at the pivot, the same carrier line
//!   classifies the same way whatever origin stores it.
//! - **The lever** is the farthest the reach stands from the pivot,
//!   `|centre − pivot| + radius`, doubled: a tilt decided `Zero` there
//!   routes the pair to the parallel and coaxial readings having moved
//!   the partner by at most half the band across the reach, which leaves
//!   the other half to an offset a coaxial reading can still serve.
//!   Between two walls, whose tilt needs no pivot, the lever is the
//!   reach's diameter.
//! - **The sum.** Routed there, the partner is read as its image under
//!   the turn about the pivot onto the other axis's direction, which
//!   moves it by at most the chord between the axes times
//!   `|centre − pivot| + radius` anywhere the section can matter: the
//!   swing, plus how far the turn moves a point other than the pivot
//!   that the arm reads (a torus's centre, a cone's apex). Between two
//!   walls only a point's station along the turned axis moves it off the
//!   wall at first order, so their swing is the sine times the reach's
//!   radius, plus the radius times the sine squared. The offset at the
//!   pivot, and every row an arm serves on the parallel or coaxial
//!   reading, is decided across the reach beside that swing: the zero
//!   side on `|datum| + swing`, a definite side on the datum shrunk
//!   toward zero by it (the row's `_floor`). Never the two terms one at a
//!   time: each just inside the band would sum to nearly twice it. A
//!   straddle, or an undecided row, refuses R-tan naming it.
//!
//! A LOOSER box widens the reach and lengthens the lever, so a tilt
//! decides `Zero` less readily — the tilted arm, or a refusal on reach,
//! takes more pairs — and a parallel reading that does survive is
//! bounded by the band over a region at least as large as the one the
//! section occupies. A box TIGHTER than its face would be the unsound
//! direction: its reach could miss where the section is.
//!
//! # What the arms say (component structure per kind pair)
//!
//! - **Torus × plane, torus × sphere** (one classification, the
//!   sphere's read in the section value, [`geom_brep::SphereTorusPose`],
//!   the plane's here). In the
//!   meridian plane `Π` holding the axis and the plane's normal (or the
//!   sphere's centre), let `T₊`, `T₋` be the tube circles at the near
//!   and far core points. The section has roots at `u' = 0` iff the
//!   partner cuts `T₊`, and at `u' = π` iff it cuts `T₋`. Both cut: two
//!   `(1,0)` curves (essential on the torus). One cut: a single null
//!   oval, the scrape, whose points on `Π` are the partner's crossings
//!   with that tube circle (one square root). Neither: two `(0,1)` curves
//!   when the partner separates `T₊` from `T₋`, else none. A
//!   two-component section is therefore always essential.
//! - **Torus × coaxial {cylinder, torus}**: parallels, essential on both.
//!
//! Every torus pair but the plane is the section value's
//! ([`geom_brep::pair_section()`]), the coaxial cone's count read here
//! on the value's pose ([`geom_brep::ConeTorusPose`]) across its slack:
//! its pose decided once, the critical
//! gap read before any count, and its components classified by these
//! arms there, read here by [`of_pair_section`]. The parallel- and
//! square-axis cylinder, the parallel-axis torus and the sphere below
//! are those arms.
//! - **Torus × parallel-axis torus** (axis offset `e`): mirror-symmetric
//!   across the plane `Π` of the axes. Each loop of the curve matching
//!   the two meridian circles' heights meets `Π` in `2k` points, the
//!   crossings of the tori's meridian circles there, and carries `k`
//!   components, each witnessed at one of them; a loop meeting `Π`
//!   nowhere carries two mirror components or none, read at one height
//!   (the section value's arm, read through [`geom_brep::TorusTorusPose`]).
//!   Tube tops or bottoms level with each other are R-tan.
//! - **Torus × parallel-axis cylinder** (axis offset `e`): with
//!   `ρ ∈ [|e − ρc|, e + ρc]` against `[R − r, R + r]`, inside gives two
//!   loops encircling the cylinder, across one bound a single null loop
//!   (witness at the extreme ruling), across both two `(0,1)` loops.
//! - **Torus × square cylinder** (the wall's axis square to the torus
//!   axis: a radial hole through the tube, or one off the axis). In the
//!   meridian plane `Π` normal to the wall's axis, the wall's trace `K`
//!   is a circle, met by the tube circles `T±` and the strip `|z| ≤ r`
//!   in closed form. Each component of the section is the lift of a run
//!   of `K` (on the torus's outer or inner sheet over it) between two
//!   points of `K` on `T±`, through `Π` there: null on the wall, and
//!   winding about the torus axis iff those points lie on different
//!   tube circles. Or it is one of a mirror pair over a run with no such
//!   point: essential on the wall for `K` inside the strip, else null
//!   there and winding about the tube iff the run crosses the strip.
//!   Every component carries a witness (the section value's arm, read
//!   through [`geom_brep::CylinderTorusPose`]).
//! - **Cylinder × cylinder** (common-perpendicular offset `δ₀`):
//!   `|δ₀| + r_min < r_max` gives two loops encircling the thinner
//!   axis; `|r₁ − r₂| < |δ₀| < r₁ + r₂` a single null saddle loop,
//!   witnessed on the arc's middle ruling; parallel axes give rulings
//!   (lines). Equal radii with meeting axes (`δ₀` and `r₁ − r₂` both
//!   `Zero`) give the two bisector-plane ellipses, which cross at two
//!   nodes: one component, essential on both walls, witnessed at a node.
//! - **Cylinder × plane** (the section value's, over the region): one
//!   ellipse or rim circle encircling the wall, certified single, or two
//!   rulings the region cuts, each unbounded. Either way the section
//!   cannot lie in a wall that describes.
//! - **Sphere × {plane, sphere}** (the section value's): one circle. **Sphere × cylinder**
//!   (axis offset `e`): one loop when `|e − ρc| < ρs < e + ρc`,
//!   two loops encircling the cylinder when `e + ρc < ρs`, each loop
//!   witnessed by the ruling sweep.
//! - **NURBS × plane** (an approximated face read as its fit): the
//!   pair's classification in the section value
//!   ([`geom_brep::pair_section()`], C5), read and never re-decided. Its
//!   hull is W0: the control net's every point decided strictly on one
//!   side of the plane, the patch lying in the net's convex hull (its
//!   weights are positive); a net within the zero band everywhere is
//!   coincident (R-tan, named) and one in band escalates (R-tan). A
//!   collapsed side not decided clear of the plane refuses at the door
//!   (R-reach). Through the march door the boundary pass refuses a graze
//!   or a side held tangent (R-tan, named), whatever the plane face
//!   reaches (F1 has declined by here), and the regularity sweep reads
//!   the surfaces loop-free: the wall's normal bounded off the
//!   plane's, so no component closes in the wall's chart, each ending
//!   on a side the pass found an end on; it clears by W1′ where every
//!   such side bounds the wall, and is otherwise read whole. Any other
//!   pose is the whole reading (C3's `all()`, at `f64`; with no door,
//!   R-lane): a closed branch is a loop, read by W3, W4 or the no-event
//!   decision; an open branch, a `Side` region and a `Corner` region
//!   reach the wall's chart boundary (W1′). The reading accounts every
//!   cell of the wall's rectangle, so the count is certified.
//! - **Cone × plane**: an ellipse on one nappe (essential, one
//!   component), a hyperbola or two lines through the apex (unbounded),
//!   or near the parabola either (essential, no witness), decided on
//!   the aperture margin alone.
//! - **Cone × sphere**: per nappe, two essential curves, one null loop
//!   (the arc of generators that meet the ball) or none; the apex inside
//!   the ball, one essential curve per nappe; the apex on the sphere,
//!   R-tan.
//! - **Cone × coaxial torus**: parallels, essential on both.
//! - **Cone × cylinder, cone × cone** (every pose the value builds): the
//!   section value's ([`geom_brep::pair_section()`], C5), read by
//!   [`of_pair_section`] over the operation's region, or the face pair's
//!   overlap ball where there is none ([`cone_ruled`]). The value sweeps
//!   the cone's rulings, and claims each loop's winding about both
//!   carriers; a crossing tangency, or the apex on the partner where the
//!   cone's form is indefinite there, is a node its arcs end at; the apex
//!   on the partner where the form is definite is a touch at the apex, a
//!   component of its own beside the others, cleared as the vertex the
//!   cone's face holds there ([`Component::apex_touch`]). A component the region cuts is
//!   unbounded (W1). Two cones through one apex, and two of one aperture
//!   on parallel axes, the value reads elsewhere, and so does the arm
//!   here: the lines through the apex both double cones hold, or a touch
//!   there; the coaxial pair's parallels, essential on both; and the
//!   plane conic of the parallel pair, classified as cone × plane is: an
//!   ellipse essential on both, or unbounded branches.
//!
//! Cone components are listed on the DOUBLE cone: one on the other
//! nappe from the face carries a witness the face's trim places `Out`.
//!
//! # What this replaced
//!
//! The no-crossings path's two blanket gates refused a torus face, and
//! a pair of cylinder walls, whose boxes overlapped a partner's. Their
//! arguments are these arms: a plane section of a wall is essential or
//! unbounded (the plane exemption the wall gate made, which rested on
//! every wall carrying a meridian edge — now checked per face by W2); a
//! torus meets a plane in a scrape oval interior to both faces, which a
//! blanket gate could only refuse. The conservative refusal they were
//! known for — a cube standing in a donut's hole — is W0 or W2 here.

use crate::boolean::fan::FanRead;
use geom_core::UnitVec3;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};

use crate::contain::FaceContainment;
use crate::validate::decide;
use geom_brep::pair_section::{Pinch, signs_across, signs_as};
use geom_brep::{AxisPose, ExtentBall, Reach, axis_pose};

geom_core::decisions! {
    /// Which section two carriers have, and whether it is transverse.
    pub enum SectionCertRead {
        /// A coaxial cone's opening nappe is off the tube.
        TorusConeOpening,
        /// That side's two readings disagree.
        TorusConeOpeningFloor,
        /// A coaxial cone's mirror nappe is off the tube.
        TorusConeMirror,
        /// That side's two readings disagree.
        TorusConeMirrorFloor,
        /// Two coaxial cones' apexes stand apart.
        ConeApexes,
        /// That distance's two readings disagree.
        ConeApexesFloor,
        /// An apex is off the other cone.
        ConePairApex,
        /// Two cones' openings differ.
        ConePairAperture,
        /// Two cones share a ruling's direction.
        ConePairCommonRulings,
        /// Two cones' axes stand apart.
        ConePairAxes,
        /// Two cones are not tangent elsewhere.
        ConePairElsewhere,
        /// A plane is off a cone's ruling.
        ConePlaneAperture,
        /// A plane faces a cone's axis.
        ConePlaneFacing,
        /// A plane is off a cone's apex.
        ConePlaneMeridian,
        /// A cone's apex is off a sphere.
        ConeSphereApex,
        /// A sphere's centre is off a cone's axis.
        ConeSphereAxis,
        /// A cone's extreme ruling meets a sphere.
        ConeSphereGenerator,
        /// Which side of the apex a ruling meets a sphere on.
        ConeSphereSide,
        /// A guard is in the band's zero over the region.
        ConeAtTheBand,
        /// Two carriers are one.
        PairCoincident,
    }
}

/// Which face of the pair a statement is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The pair's first face.
    F,
    /// The pair's second face.
    G,
}

/// One connected component of a pair's section.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Component<T: Real> {
    /// The component is unbounded (a line).
    pub unbounded: bool,
    /// It cannot lie inside `F` if `F` describes: essential on `F`'s
    /// carrier (or, on a cylinder × plane pair, essential or unbounded).
    pub essential_f: bool,
    /// The same for `G`.
    pub essential_g: bool,
    /// One point of the component, in closed form, on a marched loop's
    /// carrier, or a spline section's wall point, within `pad` of the
    /// component. A place, on the value channel: the certificate reads where
    /// it lies, and hands it to no one.
    pub witness: Option<Point3<T::Value>>,
    /// It reaches a side of the named face's chart rectangle in a
    /// channel that chart does not close, and no collapsed side (W1′);
    /// `F` where it reaches both faces' (one is enough).
    pub reaches: Option<Side>,
    /// **How far the witness may stand from the component**, in metres:
    /// a marched loop's reach ([`geom_brep::CarriedComponent::reach`]:
    /// a box of its narrow chain holds both the witness and a piece of
    /// the component), zero for a closed form. W3
    /// reads the witness `w` against the band padded by twice it
    /// (`certify_section_pair`): a face's placement margins are lengths read at a
    /// point's foot on the face's surface, and for the point `c` of the
    /// component nearest `w`, which lies on the surface (its own foot),
    /// `|foot(w) − c| ≤ |foot(w) − w| + |w − c| ≤ 2·|w − c| ≤ 2·pad`:
    /// `foot(w)` is the surface point nearest `w`, no farther than `c`.
    /// So a margin at `c` is within twice `pad` of the one read at `w`.
    pub pad: f64,
    /// **It is a cone's apex on the partner, an isolated point of the
    /// section** (C5's touch, the cone's form definite on the partner's
    /// tangent plane there), its row the predicate: a vertex of the cone's
    /// face, whose neighbourhood the vertex lanes read
    /// ([`Cleared::TouchAtVertex`]). `None` for every other component.
    pub apex_touch: Option<geom_core::Predicate>,
}

impl<T: Real> Component<T> {
    /// A component a closed form reads: unbounded or not, essential on
    /// `[F, G]` or not, its witness on it, reaching no chart boundary.
    pub(crate) fn closed_form(
        unbounded: bool,
        [essential_f, essential_g]: [bool; 2],
        witness: Option<Point3<T>>,
    ) -> Self {
        Self {
            unbounded,
            essential_f,
            essential_g,
            witness: witness.map(|w| w.map(T::without_tangent)),
            reaches: None,
            pad: 0.0,
            apex_touch: None,
        }
    }
}

/// A pair's section, classified.
#[derive(Clone, Debug)]
pub(crate) enum Section<T: Real> {
    /// The components, and whether their count is CERTIFIED to be one
    /// (`single`), which W4 needs.
    Components {
        /// Every component.
        parts: Vec<Component<T>>,
        /// The section has exactly one component.
        single: bool,
    },
    /// A classification margin is `Zero` or undecided: R-tan, naming the
    /// predicate ([`geom_core::UNNAMED_PREDICATE`] for an escalation that
    /// named none).
    Tangent(geom_core::Predicate),
    /// A crossing of the carriers the classification cannot place on
    /// either side of a line it reads the section by: R-order, naming the
    /// predicate.
    Unordered(geom_core::Predicate),
    /// A classification margin decided `Zero` where the carriers touch
    /// at one point and the arm claims the near band about it one piece
    /// (module docs, "A touch").
    Touch(Touch<T>),
    /// No arm for the kind pair or the pose: R-reach.
    Intractable,
    /// The components are the march's, and the scalar, named, has no
    /// march: R-lane.
    NoLane(&'static str),
    /// The components are the march's, and the march, or the reading of
    /// a marched loop, refused: R-march.
    Unmarched,
    /// The section's reading ran out of a cap of the kernel's: R-spent.
    Spent(geom_core::work::RanOut),
}

/// **A touch of two carriers**: a margin decided `Zero` on an arm whose
/// tangent pose meets in one point, the near band about it one piece
/// (module docs, "A touch").
#[derive(Clone, Copy, Debug)]
pub(crate) struct Touch<T: Real> {
    /// The margin decided `Zero`.
    pub name: geom_core::Predicate,
    /// The touch: the actual pose's deepest point, on both carriers
    /// within the margin, on the value channel as a witness is. Each arm
    /// says which point it reads.
    pub at: Point3<T::Value>,
    /// Whether it is two cones' touch at their common apex, which
    /// [`certify_section_pair`] clears as the vertex pair's ([`Cleared::TouchAtVertex`]).
    pub apex: bool,
}

/// Why a component was cleared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cleared {
    /// F1, the pair whole: no component of the section lies inside both
    /// faces ("The two faces asked first").
    Faces,
    /// W1.
    Unbounded,
    /// W1′: the component reaches the named face's chart boundary.
    Reaches(Side),
    /// W2, on the named face.
    Essential(Side),
    /// W3, on the named face.
    Out(Side),
    /// W4.
    LoneEvented,
    /// A touch on a pair with no event, its centre placed `Out` of the
    /// named face.
    TouchOut(Side),
    /// Two cones' touch at their common apex ([`Touch::apex`]), a vertex
    /// of both faces, or a cone's apex touching a curved partner
    /// ([`Component::apex_touch`]), a vertex of the cone's: the touch is
    /// that vertex's, whose contact is the pair's event there and whose
    /// neighbourhood the vertex lanes read with their fan arms.
    TouchAtVertex,
}

/// Why a pair refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
// The roster the refusal censuses read (test builds only).
pub(crate) enum Refusal {
    /// R-reach: no arm.
    Reach,
    /// R-tan, with the margin's predicate.
    Tangent(geom_core::Predicate),
    /// R-order, with the margin's predicate.
    Unordered(geom_core::Predicate),
    /// R-loop: a component certified inside both faces, no event.
    Loop,
    /// R-undec: no witness cleared a component and none proved it
    /// interior.
    Undecided,
    /// A face of the pair carries a lone-vertex loop.
    LoneVertex,
    /// R-unread: a component essential on a face whose loop walk
    /// refused for a numerical or unbuilt reason ([`Sheet::Unread`]),
    /// and no other witness cleared it.
    Unread,
    /// R-lane: the pair's components are the march's, and the scalar,
    /// named, has none.
    NoLane(&'static str),
    /// R-march: the pair's components are the march's, and the march or
    /// the reading of its loops refused.
    Unmarched,
    /// R-spent: the reading that counts the components ran out of a cap of
    /// the kernel's, which reads no margin in the band. Both paths raise it
    /// as the section's own refusal ([`super::ops::spent_section`]).
    Spent(geom_core::work::RanOut),
}

/// **W2's answer about one face**: whether every closed curve in its
/// interior lifts to a closed curve with zero winding
/// (`ops::ChartCache::describes`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sheet {
    /// It does: W2 clears a component essential on the face.
    One,
    /// The walk read the face and cannot certify it: a loop winds, two
    /// loops meet the apex, or a cone face spans both nappes. W2 does
    /// not clear.
    Not,
    /// The walk refused before reading it, for a numerical or unbuilt
    /// reason. W2 does not clear, and a component nothing else clears
    /// refuses [`Refusal::Unread`].
    Unread,
}

impl Refusal {
    /// The sentence the no-crossings path's refusal carries, or the cap
    /// that ran out, which carries none of its own: the section's refusal
    /// of it does ([`geom_brep::SectionError::Spent`]).
    ///
    /// # Errors
    ///
    /// [`Self::Spent`]'s cap.
    pub(crate) fn what(self) -> Result<&'static str, geom_core::work::RanOut> {
        Ok(match self {
            Self::Reach => {
                "a curved face's box overlaps a face of the other solid, no crossing layer saw \
                 an event, and the pair has no section classification (an oblique or \
                 non-coaxial pose, or a spline face against a curved face it cannot read \
                 whole) to prove the two faces do not meet in a closed loop interior to both"
            }
            Self::Tangent(_) => {
                "a curved face and a face of the other solid have tangent or near-tangent \
                 carriers and no crossing layer saw an event; the section's component count is \
                 not certified there"
            }
            Self::Unordered(_) => {
                "a curved face and a face of the other solid cross where the section's closed \
                 form cannot place the crossing on either side of a line it reads the section \
                 by, and no crossing layer saw an event; the section's component count is not \
                 certified there"
            }
            Self::Loop => {
                "a curved face meets a face of the other solid in a closed loop interior to \
                 both faces, which no edge event and no vertex probe can see; the loop is \
                 certified, and cutting it in is not built"
            }
            Self::Undecided => {
                "a curved face's section with a face of the other solid has a component no \
                 witness could place in or out of both faces, and no crossing layer saw an \
                 event on it"
            }
            Self::LoneVertex => {
                "a face of the pair carries a lone-vertex loop, which the crossing layer does \
                 not examine"
            }
            Self::Unread => {
                "a curved face's section with a face of the other solid has a component that \
                 winds about the face's surface, and no crossing layer saw an event on it; the \
                 face's boundary, which would show the component leaves it, could not be read, \
                 most often because a vertex of it stands too near the surface's axis or apex \
                 (moving that vertex away lets it be read)"
            }
            Self::NoLane(_) => {
                "a curved face's section with a face of the other solid has components no \
                 closed form counts, and the march that lists them is written at f64, not at \
                 this scalar; run the operation at f64"
            }
            Self::Unmarched => {
                "a curved face's section with a face of the other solid has components no \
                 closed form counts, and the march that lists them refused, so no crossing \
                 layer's silence can be read against them"
            }
            Self::Spent(cap) => return Err(cap),
        })
    }
}

use geom_brep::square_part as perp_to;

/// A margin's sign, `None` when undecided.
fn sign_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    m: Margin<T>,
    band: Band,
) -> Option<Sign> {
    decide(name, m, band).ok()
}

impl<T: Real> From<Pinch> for Section<T> {
    fn from(p: Pinch) -> Self {
        Section::Tangent(p.name)
    }
}

impl<T: Real> Section<T> {
    /// **A touch**, the one way the arms build one: the margin decided
    /// `Zero` that names it, its point, and whether it is two cones'
    /// common apex ([`Touch`]).
    fn touch(name: geom_core::Predicate, at: Point3<T::Value>, apex: bool) -> Self {
        Section::Touch(Touch { name, at, apex })
    }
}

fn none<T: Real>() -> Section<T> {
    Section::Components {
        parts: Vec::new(),
        single: false,
    }
}

fn lone<T: Real>(witness: Point3<T>) -> Section<T> {
    Section::Components {
        parts: vec![Component::closed_form(false, [false, false], Some(witness))],
        single: true,
    }
}

fn essential_pair<T: Real>(on_f: bool, on_g: bool) -> Section<T> {
    let c = Component::closed_form(false, [on_f, on_g], None);
    Section::Components {
        parts: vec![c, c],
        single: false,
    }
}

/// The same classification with the roles of `F` and `G` exchanged.
fn swapped<T: Real>(s: Section<T>) -> Section<T> {
    match s {
        Section::Components { parts, single } => Section::Components {
            parts: parts
                .into_iter()
                .map(|c| Component {
                    essential_f: c.essential_g,
                    essential_g: c.essential_f,
                    ..c
                })
                .collect(),
            single,
        },
        other => other,
    }
}

/// **The classifier: two carriers in, the section's components out.**
/// Pure: surfaces, the pair's reach (module docs), the operation's
/// region, which the section value reads a pair with no bounded side
/// over (two cylinders), and the band.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn classify<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    reach: &Reach<T>,
    region: Option<ExtentBall<T>>,
    lane: Option<T::SsiLane>,
    band: Band,
) -> Section<T> {
    classify_known(
        f,
        g,
        reach,
        region,
        lane,
        band,
        geom_brep::KnownPair::default(),
        &|| false,
    )
}

/// **The faces before a march**: `marched`, but where `cleared` holds. The
/// two faces then clear the pair already, and its section is left unmarched
/// for the caller to answer (`ops::pair_verdict`).
pub(super) fn unless_cleared<T: Real>(
    cleared: &dyn Fn() -> bool,
    marched: impl FnOnce() -> Section<T>,
) -> Section<T> {
    if cleared() {
        Section::Unmarched
    } else {
        marched()
    }
}

/// [`classify`] with what the boolean knows of a spline pair handed in
/// (`known`, read by the spline pair's arm alone), and `cleared`, asked
/// before an implicit pair is marched ([`unless_cleared`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn classify_known<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    reach: &Reach<T>,
    region: Option<ExtentBall<T>>,
    lane: Option<T::SsiLane>,
    band: Band,
    known: geom_brep::KnownPair<T>,
    cleared: &dyn Fn() -> bool,
) -> Section<T> {
    use geom::Surface as S;
    let marched = move |s: &geom_brep::PairSection<T>| {
        unless_cleared(cleared, || of_carried(s.carry(lane, band).as_ref()))
    };
    match (f, g) {
        // Served, its coaxial pose read here on the value's pose.
        (S::Torus { .. }, S::Cone { .. }) | (S::Cone { .. }, S::Torus { .. }) => {
            cone_torus(f, g, band, marched)
        }
        // A pair the section table does not hold (a sweep-only door's,
        // or a row's), read on the certificate's own plane rows; a held
        // one is read on its section (`ops::pair_verdict`).
        (S::Torus { .. }, S::Plane { .. }) => torus_pair(f, g, band),
        (S::Plane { .. }, S::Torus { .. }) => swapped(torus_pair(g, f, band)),
        (S::Cone { .. }, S::Cylinder { .. } | S::Cone { .. })
        | (S::Cylinder { .. }, S::Cone { .. }) => cone_ruled(f, g, reach, region, band, marched),
        // A cone against a plane or a sphere: the value serves both and
        // the join carries them, and the certificate still reads both on
        // its own classifier (a held plane × cone too, `ops::pair_verdict`).
        (S::Cone { .. }, S::Plane { .. } | S::Sphere { .. }) => cone_pair(f, g, reach, band),
        (S::Plane { .. } | S::Sphere { .. }, S::Cone { .. }) => {
            swapped(cone_pair(g, f, reach, band))
        }
        _ if geom_brep::pair_section::serves(f.kind(), g.kind()) => {
            match geom_brep::pair_section(f, g, region, None::<geom_core::NoLane>, band) {
                Ok(geom_brep::SectionRead::Built(section)) => {
                    of_pair_section(&Ok(section), band, marched)
                }
                Ok(geom_brep::SectionRead::Elsewhere(_)) => Section::Intractable,
                Err(e) => of_pair_section(&Err(e), band, marched),
            }
        }
        (
            S::Nurbs(_) | S::Approx(_),
            S::Plane { .. }
            | S::Cylinder { .. }
            | S::Cone { .. }
            | S::Sphere { .. }
            | S::Torus { .. },
        )
        | (
            S::Plane { .. }
            | S::Cylinder { .. }
            | S::Cone { .. }
            | S::Sphere { .. }
            | S::Torus { .. },
            S::Nurbs(_) | S::Approx(_),
        ) => spline_implicit(f, g, lane, band),
        (S::Nurbs(_) | S::Approx(_), S::Nurbs(_) | S::Approx(_)) => {
            spline_pair(f, g, known, lane, band)
        }
        _ => Section::Intractable,
    }
}

/// **Two spline faces, read whole** ([`geom_brep::spline_pair_section`]
/// through `lane`, module docs): C3's reading of the pair with the rows
/// and corners the faces share handed in, its components listed (a closed
/// branch a loop with its witness; an open branch, a `Side` region and a
/// `Corner` region reaching the sides they end on, cleared by W1′ where
/// one bounds its face), its refusals mapped by name. With no lane it is
/// R-lane.
fn spline_pair<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    known: geom_brep::KnownPair<T>,
    lane: Option<T::SsiLane>,
    band: Band,
) -> Section<T> {
    let read = geom_brep::spline_pair_section(f, g, known, lane, band);
    of_pair_section(&read, band, |_| Section::Unmarched)
}

/// **A spline face against an implicit one (a plane, cylinder, cone,
/// sphere or torus), read off the pair's classification**
/// ([`geom_brep::pair_section()`] through `lane`, module docs): the
/// hull's apart is W0 and its coincidence R-tan; the door's and the
/// boundary pass's refusals map by name; the regularity sweep's
/// loop-free verdict ([`geom_brep::Components::Reaching`]) clears by W1′
/// where every side it names bounds the wall, and is otherwise read
/// whole; any other pose is C3's whole reading, which a curved partner
/// does not have (intractable). With no lane a plane's pose the hull
/// does not decide, and every curved partner's, is R-lane.
fn spline_implicit<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    lane: Option<T::SsiLane>,
    band: Band,
) -> Section<T> {
    let whole = |s: &geom_brep::PairSection<T>| Some(s.read_whole(lane, band));
    match geom_brep::pair_section(f, g, None, lane, band) {
        Ok(geom_brep::SectionRead::Built(section)) => of_listed(&Ok(section), band, whole),
        Ok(geom_brep::SectionRead::Elsewhere(_)) => Section::Intractable,
        Err(e) => of_listed(&Err(e), band, whole),
    }
}

/// **A spline × implicit section read off its listing**: its
/// classification, and where that is the march's to list (a reaching
/// verdict whose sides do not all bound their faces), its whole reading
/// `whole` lists, each read by [`of_pair_section`]. The one reading of
/// such a pair, by the certificate's own door ([`spline_implicit`]) and
/// by the guard on a pair the section table holds
/// (`ops::pair_verdict`), whose whole reading is the table's: never its
/// carry, which reads every component's ends as unbounded.
pub(super) fn of_listed<
    T: Decide,
    W: core::borrow::Borrow<Result<geom_brep::PairSection<T>, geom_brep::SectionError>>,
>(
    read: &Result<geom_brep::PairSection<T>, geom_brep::SectionError>,
    band: Band,
    whole: impl FnOnce(&geom_brep::PairSection<T>) -> Option<W>,
) -> Section<T> {
    of_pair_section(read, band, |s| match whole(s) {
        Some(listed) => of_pair_section(listed.borrow(), band, |_| Section::Unmarched),
        None => Section::Unmarched,
    })
}

/// The plane × torus arm, read on [`torus_plane`]'s margins: `t` is a
/// torus, `p` a plane.
fn torus_pair<T: Decide>(t: &geom::Surface<T>, p: &geom::Surface<T>, band: Band) -> Section<T> {
    let &geom::Surface::Torus {
        frame: carrier_frame,
        ring,
        ..
    } = t
    else {
        return Section::Intractable;
    };
    let (big_r, r) = (ring.major_radius(), ring.minor_radius());
    let (c, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let a = UnitVec3::squared(axis);
    match *p {
        geom::Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            torus_plane(
                geom::Line { origin: c, dir: a },
                big_r,
                r,
                (origin, normal.normalize()),
                || geom_brep::plane_torus_axis_normal(p, t, band),
                band,
            )
        }
        _ => Section::Intractable,
    }
}

/// **Cone × torus**, read on the section value's pose
/// ([`geom_brep::ConeTorusPose`]): the coaxial pose here in closed form,
/// across the pose's own slack, every other one the section value's.
fn cone_torus<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    band: Band,
    marched: impl FnOnce(&geom_brep::PairSection<T>) -> Section<T>,
) -> Section<T> {
    let pose = match geom_brep::ConeTorusPose::decide(f, g, band) {
        Some(Ok(pose)) => pose,
        Some(Err(e)) => return of_pair_section(&Err(e.into()), band, marched),
        None => unreachable!("`classify_known` routes a cone and a torus here alone"),
    };
    let geom_brep::KtStance::Coaxial { slack, .. } = pose.stance() else {
        return of_pair_section(
            &geom_brep::pair_section::cone_torus::cone_torus(pose),
            band,
            marched,
        );
    };
    let (&geom::Surface::Cone { frame, slope, .. }, ring) = (pose.cone(), pose.ring()) else {
        unreachable!("a cone × torus pose holds its cone as a cone")
    };
    let [big_r, r] = ring.radii();
    // In the meridian half-plane about the apex, each nappe's generator
    // is a line through it at `α` from the axis; the tube circle, centred
    // `(R, z)`, lies in `ρ > 0`, which only the nappe's own half of the
    // line reaches.
    let (s, co) = slope.sin_cos();
    let z = (ring.center() - frame.origin()).dot(frame.axis().normalize());
    match signs_across(
        [
            (
                SectionCertRead::TorusConeOpening,
                SectionCertRead::TorusConeOpeningFloor,
                r - (big_r * co - z * s).abs(),
            ),
            (
                SectionCertRead::TorusConeMirror,
                SectionCertRead::TorusConeMirrorFloor,
                r - (big_r * co + z * s).abs(),
            ),
        ],
        slack,
        band,
    ) {
        Ok([false, false]) => none(),
        Ok(_) => essential_pair(true, true),
        Err(tan) => tan.into(),
    }
}

/// **Torus × plane**, the plane through `p0` with unit normal `n`, read
/// in the meridian half-plane through the normal by the section value's
/// own reading ([`geom_brep::PlaneTorusMeridian`]): its rows count the
/// loops, a null loop carries its witness, and a tangency on a tube
/// circle is a touch at its foot where the height has an extreme there, off a
/// plane normal to the axis (`axis_normal`, geom-brep's reading of it as
/// normal, [`geom_brep::plane_torus_axis_normal`], read at a tangency
/// only: tangent along a parallel there), and a tangency otherwise.
fn torus_plane<T: Decide>(
    axis: geom::Line<T>,
    big_r: T,
    r: T,
    (p0, n): (Point3<T>, Vec3<T>),
    axis_normal: impl FnOnce()
        -> Result<Option<geom_brep::PlaneTorusSection<T>>, geom_brep::SectionError>,
    band: Band,
) -> Section<T> {
    let meridian = geom_brep::PlaneTorusMeridian::new(
        (axis.origin, axis.dir.get(), [big_r, r]),
        geom_brep::PlaneSite::new(p0, geom_core::UnitVec3::squared(n)),
    );
    match meridian.cut(band) {
        Ok(geom_brep::PtCut::AroundAxis | geom_brep::PtCut::AroundTube) => {
            essential_pair(true, false)
        }
        Ok(geom_brep::PtCut::Empty) => none(),
        Ok(geom_brep::PtCut::Null { near }) => match meridian.null_witness(near) {
            Some(witness) => lone(witness),
            None => Section::Components {
                parts: vec![Component::closed_form(false, [false, false], None)],
                single: true,
            },
        },
        Err(geom_brep::PtPinch::Zero {
            row,
            near: Some(near),
            ..
        }) => match matches!(axis_normal(), Ok(None))
            .then(|| meridian.touch(near, band))
            .flatten()
        {
            Some(at) => Section::touch(row, at.map(T::without_tangent), false),
            None => Section::Tangent(row),
        },
        Err(geom_brep::PtPinch::Zero {
            row, near: None, ..
        }) => Section::Tangent(row),
        Err(geom_brep::PtPinch::Undecided(diag)) => {
            Section::Tangent(diag.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE))
        }
    }
}

/// **A cone against a cylinder or a cone**, read on the section value
/// ([`geom_brep::pair_section()`]) over the operation's `region`, or,
/// where there is none (a sweep-only door's), over the face pair's overlap
/// ball, `reach`'s: every point of the section the pair can use lies in
/// both. The value classifies every pose but two cones through one apex
/// and two of one aperture on parallel axes, which it reads elsewhere;
/// those are this module's closed forms ([`cone_pair`]).
fn cone_ruled<T: crate::props::AtRestPolicy>(
    f: &geom::Surface<T>,
    g: &geom::Surface<T>,
    reach: &Reach<T>,
    region: Option<ExtentBall<T>>,
    band: Band,
    marched: impl FnOnce(&geom_brep::PairSection<T>) -> Section<T>,
) -> Section<T> {
    if ruled_second(f, g) {
        return swapped(cone_ruled(g, f, reach, region, band, marched));
    }
    let region = region.unwrap_or_else(|| reach.ball());
    match geom_brep::pair_section(f, g, Some(region), None::<geom_core::NoLane>, band) {
        Ok(geom_brep::SectionRead::Built(section)) => of_pair_section(&Ok(section), band, marched),
        // Only two cones are read elsewhere, so `f` is a cone.
        Ok(geom_brep::SectionRead::Elsewhere(_)) => cone_pair(f, g, reach, band),
        Err(e) => of_pair_section(&Err(e), band, marched),
    }
}

/// **Whether two cones are read the other way round**: the value sweeps
/// the first cone's rulings where neither apex lies on the other cone,
/// and a section read both ways is one reading. The narrower cone is
/// swept: the loops round it are whole turns of its rulings, which claim
/// their winding about it outright, where the wider cone's sweep meets a
/// narrow loop round the needle in a sliver of its turn. Equal apertures
/// go by the apexes' coordinates, so the choice is the pair's, not the
/// order asked in.
fn ruled_second<T: Decide>(f: &geom::Surface<T>, g: &geom::Surface<T>) -> bool {
    let (
        &geom::Surface::Cone {
            frame: one,
            slope: slope_one,
        },
        &geom::Surface::Cone {
            frame: two,
            slope: slope_two,
        },
    ) = (f, g)
    else {
        return false;
    };
    // A selection, not a decision: any order the pair fixes serves, so
    // each value is read as the point it states.
    let key = |k: T, apex: Point3<T>| {
        [k, apex.x, apex.y, apex.z].map(geom_core::spline::SpanLocate::point_value)
    };
    key(slope_two.get(), two.origin()) < key(slope_one.get(), one.origin())
}

/// **The cone arms the section value does not build**: `k` is a cone,
/// `p` a plane, a sphere, or a cone the value reads elsewhere (through
/// `k`'s apex, or of `k`'s aperture on a parallel axis). Components are
/// listed on the DOUBLE cone: one on the other nappe from the face has a
/// witness the face's trim places `Out`, so `classify` never needs the
/// face's nappe.
fn cone_pair<T: Decide>(
    k: &geom::Surface<T>,
    p: &geom::Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Section<T> {
    let &geom::Surface::Cone {
        frame: carrier_frame,
        slope,
    } = k
    else {
        return Section::Intractable;
    };
    let apex = carrier_frame.origin();
    let cone = Cone::new(&carrier_frame, slope);
    match *p {
        geom::Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            cone_plane(&cone, origin, normal.normalize(), reach, band)
        }
        geom::Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            cone_sphere(&cone, center, radius.get(), band)
        }
        geom::Surface::Cone {
            frame,
            slope: slope2,
        } => {
            let (apex2, d) = (frame.origin(), frame.axis());
            match axis_pose(
                geom::Line {
                    origin: apex,
                    dir: cone.a,
                },
                geom::Line {
                    origin: apex2,
                    dir: UnitVec3::squared(d),
                },
                // The apexes' gap is read off `apex2` itself, which the turn
                // onto the first axis moves along it by its station from the
                // pivot times `1 − cos`, at most `sin²`.
                |t| (apex2 - t.at).dot(d.normalize()).abs() * t.tilt.powi(2),
                reach.ball(),
                band,
            ) {
                // The meridians `ρ = |h|τ₁` and `ρ = |h − d|τ₂` meet in one or
                // two parallels, each essential on both. Apexes decided one
                // (Zero) are a touch at the apex: the forms differ by
                // `(cos²α₂ − cos²α₁)·|X − A|²` up to the apexes' gap, so the
                // carriers meet within the band of the apex, about that one
                // point (or are one double cone, whose faces' overlap is the
                // glue door's). Undecided, it stays R-tan.
                AxisPose::Coaxial { slack, .. } => match signs_across(
                    [(
                        SectionCertRead::ConeApexes,
                        SectionCertRead::ConeApexesFloor,
                        (apex2 - apex).dot(cone.a.get()).abs(),
                    )],
                    slack,
                    band,
                ) {
                    Ok(_) => essential_pair(true, true),
                    Err(tan)
                        if tan.undecided.is_none()
                            && tan.name == SectionCertRead::ConeApexes.erased() =>
                    {
                        Section::touch(tan.name, apex.map(T::without_tangent), true)
                    }
                    Err(tan) => tan.into(),
                },
                AxisPose::Parallel { .. } => {
                    let other = Cone::new(&frame, slope2);
                    cone_cone(&cone, &other, true, reach, band)
                }
                // The value read the pose elsewhere: only the common apex
                // or one aperture is claimed here (`cone_cone`).
                AxisPose::Undecided(_) | AxisPose::Other => {
                    let other = Cone::new(&frame, slope2);
                    cone_cone(&cone, &other, false, reach, band)
                }
            }
        }
        _ => Section::Intractable,
    }
}

/// A cone's carrier, read once: apex, unit axis, slope `tan α` and
/// `(sin α, cos α)`, and the unit seam direction square to the axis.
struct Cone<T: Real> {
    apex: Point3<T>,
    a: UnitVec3<T>,
    slope: geom::ConeSlope<T>,
    sc: (T, T),
    u_ref: Vec3<T>,
}

impl<T: geom_core::spline::SpanLocate> Cone<T> {
    /// The cone on `frame` of slope `slope`, read off the cone's own
    /// frame.
    fn new(frame: &geom::Frame<T>, slope: geom::ConeSlope<T>) -> Self {
        Self {
            apex: frame.origin(),
            a: frame.axis_unit(),
            slope,
            sc: slope.sin_cos(),
            u_ref: frame.u_ref(),
        }
    }

    /// The unit direction of the generator line at the radial direction
    /// `r` (unit, `⊥ a`): `t > 0` along it is the `v > 0` nappe.
    fn generator(&self, r: Vec3<T>) -> Vec3<T> {
        let (s, c) = self.sc;
        self.a.get() * c + r * s
    }

    /// A point's signed distance from the double carrier, in metres.
    fn elevation(&self, p: Point3<T>) -> T {
        geom_brep::cone_elevation(
            geom::Line {
                origin: self.apex,
                dir: self.a,
            },
            self.slope,
            None,
            p,
        )
    }
}

/// **Two cones the section value reads elsewhere**, in any pose but
/// coaxial; `parallel`, their axes are parallel. Through one apex, the
/// lines both double cones hold, or a touch there. Parallel axes and one
/// aperture (`cos²α₁ − cos²α₂`, levered by the longer lever from either
/// apex over the reach, in the band's zero) give the two forms one
/// quadratic part, so the section is a plane conic ([`cone_plane_pair`]).
/// Each apex is decided off the other carrier before that. Any other
/// pose is the value's, and one it read elsewhere refuses here.
fn cone_cone<T: Decide>(
    one: &Cone<T>,
    two: &Cone<T>,
    parallel: bool,
    reach: &Reach<T>,
    band: Band,
) -> Section<T> {
    // One apex, axes apart (parallel ones through one apex are the
    // coaxial arm's): both forms are homogeneous about the apex, so the
    // section is the lines through it both double cones hold, each a
    // ruling `d` with `d·a₁ = ±cos α₁` and `d·a₂ = ±cos α₂`
    // ([`geom_brep::cone_cone_apex_meeting`] for each pairing of
    // nappes). None: the cones touch at the apex alone. Otherwise each
    // line is an unbounded component, as the plane's line pair through an
    // apex is ([`cone_plane`]). A pairing that touches along a ruling is
    // R-tan.
    if !parallel
        && super::fan::cones_share_apex(FanRead::ShareApex, one.apex, two.apex, band) == Ok(true)
    {
        let lever = reach.lever_from(one.apex).max(reach.lever_from(two.apex));
        // The pairings divide by the axes' sine: posed first, coaxial or
        // undecided is a pose no closed form here claims.
        let axes = match geom_brep::ApartAxes::posed(
            SectionCertRead::ConePairAxes,
            (one.a.get(), two.a.get()),
            lever,
            band,
        ) {
            Ok(geom_brep::AxesPose::Apart(axes)) => axes,
            Ok(geom_brep::AxesPose::Coaxial(_)) | Err(_) => {
                return Section::Tangent(SectionCertRead::ConePairAxes.erased());
            }
        };
        let mut lines = 0;
        for axes in [axes, axes.second_turned()] {
            let m = geom_brep::cone_cone_apex_meeting(axes, (one.slope, two.slope));
            match sign_as(
                SectionCertRead::ConePairCommonRulings,
                Margin::levered(m.disc, lever),
                band,
            ) {
                Some(Sign::Positive) => lines += 2,
                Some(Sign::Negative) => {}
                Some(Sign::Zero) | None => {
                    return Section::Tangent(SectionCertRead::ConePairCommonRulings.erased());
                }
            }
        }
        if lines == 0 {
            let at = one.apex.map(T::without_tangent);
            return Section::touch(FanRead::ShareApex.erased(), at, true);
        }
        let c = Component::closed_form(true, [false, false], None);
        return Section::Components {
            parts: vec![c; lines],
            single: false,
        };
    }
    if let Err(tan) = signs_as(
        [
            (SectionCertRead::ConePairApex, two.elevation(one.apex)),
            (SectionCertRead::ConePairApex, one.elevation(two.apex)),
        ],
        band,
    ) {
        return tan.into();
    }
    if parallel {
        let ball = reach.ball();
        let lever = ball
            .twice_lever_from(one.apex)
            .max(ball.twice_lever_from(two.apex));
        let gap = one.slope.cosine_squares_less(two.slope);
        match sign_as(
            SectionCertRead::ConePairAperture,
            Margin::levered(gap, lever),
            band,
        ) {
            Some(Sign::Zero) => return cone_plane_pair(one, two, reach, band),
            Some(Sign::Positive | Sign::Negative) => {}
            None => return Section::Tangent(SectionCertRead::ConePairAperture.erased()),
        }
    }
    // The value reads every other pose itself; one it read elsewhere that
    // no closed form here claims is a pose the two readings place apart.
    Section::Tangent(SectionCertRead::ConePairElsewhere.erased())
}

/// **Two cones of one aperture on parallel axes.** With `M = ââᵀ −
/// cos²α I` their forms `(X − Aᵢ)ᵀM(X − Aᵢ)` differ by the linear
/// `−2w·(X − m)`, `w = M(A₁ − A₂)` and `m` the apexes' midpoint, so the
/// section is either cone's section by the plane `w·(X − m) = 0`
/// ([`cone_plane`] on the first). `w` is not zero: `M` is invertible and
/// the apexes are apart. The plane misses both apexes (it meets `A₁`
/// exactly where `(A₁ − A₂)ᵀM(A₁ − A₂) = 0`, the other apex on the
/// cone), and its aperture margin `|n·â| − sin α` is the same against
/// both cones, so each component is essential on both or on neither.
fn cone_plane_pair<T: Decide>(
    one: &Cone<T>,
    two: &Cone<T>,
    reach: &Reach<T>,
    band: Band,
) -> Section<T> {
    let delta = one.apex - two.apex;
    let w = one.a.get() * one.a.get().dot(delta) - delta * one.slope.squares().1;
    let mid = two.apex + delta * T::from_f64(0.5);
    match cone_plane(one, mid, w.normalize(), reach, band) {
        Section::Components { parts, single } => Section::Components {
            parts: parts
                .into_iter()
                .map(|p| Component {
                    essential_g: p.essential_f,
                    ..p
                })
                .collect(),
            single,
        },
        other => other,
    }
}

/// **Cone × plane**, the plane through `p0` with unit normal `n`.
///
/// The aperture margin `μ = |n·a| − sin α` decides the conic: Positive,
/// the plane's directions miss the cone's asymptotic ones and it meets
/// one nappe in a closed curve, met once by every generator of that
/// nappe, so essential (an ellipse, or at the apex a point); Negative,
/// a hyperbola or two lines through the apex, every component
/// unbounded; Zero, a parabola or anything near one, each component
/// unbounded or essential. The apex's offset from the plane is never
/// read: every class holds at any offset, the ellipse's witness
/// included, and a small offset does not bound the ellipse (near the
/// parabola it runs `m_A / sin γ` along a generator).
///
/// `μ` is levered by how far a tilt can act within the pair's reach:
/// the reach's farthest distance from the apex (the generator's pivot)
/// plus its farthest distance from the plane (the plane's pivot is its
/// point nearest the reach's centre).
fn cone_plane<T: Decide>(
    cone: &Cone<T>,
    p0: Point3<T>,
    n: Vec3<T>,
    reach: &Reach<T>,
    band: Band,
) -> Section<T> {
    let (s, _) = cone.sc;
    let lever = reach.ball().lever_from_point_and_plane(cone.apex, (p0, n));
    let na = n.dot(cone.a.get());
    match sign_as(
        SectionCertRead::ConePlaneAperture,
        Margin::levered(na.abs() - s, lever),
        band,
    ) {
        Some(Sign::Negative) => {
            let c = Component::closed_form(true, [false, false], None);
            Section::Components {
                parts: vec![c, c],
                single: false,
            }
        }
        Some(Sign::Zero) => Section::Components {
            parts: vec![Component::closed_form(false, [true, false], None)],
            single: false,
        },
        None => Section::Tangent(SectionCertRead::ConePlaneAperture.erased()),
        Some(Sign::Positive) => {
            // The witness is the vertex nearer the apex: the generator in
            // the meridian plane of `n` that leans toward it, which the
            // frame facing `a` names. Any generator meets the plane on the
            // ellipse's own nappe or its line's other half; this one does
            // at `g·n = cos(α − β)`, the largest over the meridian, which
            // on the ellipse's range `0 ≤ β < π/2 − α` is at least
            // `min(cos α, sin 2α)`. Only the witness's position divides
            // by it; no margin does.
            let facing = match sign_as(
                SectionCertRead::ConePlaneFacing,
                Margin::levered(na, lever),
                band,
            ) {
                Some(Sign::Positive) => n,
                Some(Sign::Negative) => -n,
                _ => return Section::Tangent(SectionCertRead::ConePlaneFacing.erased()),
            };
            let (across, width) = perp_to(facing, cone.a.get());
            let r = match sign_as(
                SectionCertRead::ConePlaneMeridian,
                Margin::levered(width, lever),
                band,
            ) {
                Some(Sign::Positive) => across / width,
                Some(Sign::Zero) => cone.u_ref,
                _ => return Section::Tangent(SectionCertRead::ConePlaneMeridian.erased()),
            };
            let g = cone.generator(r);
            let t = (p0 - cone.apex).dot(facing) / g.dot(facing);
            Section::Components {
                parts: vec![Component::closed_form(
                    false,
                    [true, false],
                    Some(cone.apex + g * t),
                )],
                single: true,
            }
        }
    }
}

/// **Cone × sphere**, the ball `(cs, rho)`.
///
/// With `δ = A − c_s`, the generator line `A + t·w` meets the sphere at
/// `t² + 2bt + k = 0`, `b = w·δ`, `k = |δ|² − ρ²`; `t > 0` is the `v > 0`
/// nappe. Over the azimuth `b` is extreme on the two generators in the
/// meridian plane of the centre, `w₊` (largest `b`) and `w₋`.
///
/// - The apex inside the ball: every generator line crosses it once on
///   each side of the apex, so each nappe carries one essential
///   component.
/// - The apex outside: a line's two roots share `sign(−b)`. Nappe `+`
///   is met on the generators with `b < −√k`: all of them (two essential
///   curves) when `w₊`'s line meets the ball with `b₊ < 0`, an arc of
///   them — ONE null loop — when only `w₋`'s does, none otherwise; nappe
///   `−` alike with the signs and the two lines exchanged.
///
/// Each margin is a length: the apex's distance to the sphere, and each
/// extreme line's distance to the centre against the radius (Zero is a
/// generator tangent to the ball, where an arc ends in a pinch). Every
/// component carries a witness on its extreme line.
fn cone_sphere<T: Decide>(cone: &Cone<T>, cs: Point3<T>, rho: T, band: Band) -> Section<T> {
    let delta = cone.apex - cs;
    let apex_out = match signs_as(
        [(SectionCertRead::ConeSphereApex, delta.norm() - rho)],
        band,
    ) {
        Ok([out]) => out,
        Err(tan) => return tan.into(),
    };
    let (across, offset) = perp_to(delta, cone.a.get());
    let r = match sign_as(SectionCertRead::ConeSphereAxis, Margin::of(offset), band) {
        Some(Sign::Positive) => across / offset,
        Some(Sign::Zero) => cone.u_ref,
        _ => return Section::Tangent(SectionCertRead::ConeSphereAxis.erased()),
    };
    let (hi, lo) = (cone.generator(r), cone.generator(-r));
    // The line `w`'s `b`, and its roots `−b ± √(ρ² − d²)` with `d` the
    // line's distance from the centre.
    let roots = |w: Vec3<T>| {
        let b = delta.dot(w);
        let d = (delta - w * b).norm();
        let half = ((rho - d) * (rho + d)).sqrt();
        (b, d, [-b - half, -b + half])
    };
    let part = |w: Vec3<T>, t: T, essential: bool| {
        Component::closed_form(false, [essential, false], Some(cone.apex + w * t))
    };
    let (b_hi, d_hi, t_hi) = roots(hi);
    let (b_lo, d_lo, t_lo) = roots(lo);
    if !apex_out {
        return Section::Components {
            parts: vec![part(hi, t_hi[1], true), part(hi, t_hi[0], true)],
            single: false,
        };
    }
    // Whether each extreme line meets the ball, and on which side of the
    // apex: its roots' side is `−b`'s, and `|b| > √k > 0` wherever it
    // meets.
    let meets = |b: T, d: T, name: SectionCertRead| -> Result<Option<bool>, Section<T>> {
        match signs_as([(SectionCertRead::ConeSphereGenerator, rho - d)], band)? {
            [false] => Ok(None),
            [true] => match signs_as([(name, b)], band)? {
                [up] => Ok(Some(!up)),
            },
        }
    };
    let (on_hi, on_lo) = match (
        meets(b_hi, d_hi, SectionCertRead::ConeSphereSide),
        meets(b_lo, d_lo, SectionCertRead::ConeSphereSide),
    ) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(tan), _) | (_, Err(tan)) => return tan,
    };
    let mut parts = Vec::new();
    // Nappe `+`: `w₊` on it means every generator is; `w₋` alone, an arc.
    match (on_hi == Some(true), on_lo == Some(true)) {
        (true, true) => {
            parts.extend([part(hi, t_hi[0], true), part(hi, t_hi[1], true)]);
        }
        (false, true) => parts.push(part(lo, t_lo[1], false)),
        (false, false) => {}
        (true, false) => return Section::Tangent(SectionCertRead::ConeSphereGenerator.erased()),
    }
    // Nappe `−`: `w₋`'s line meets it (roots negative) only if every
    // generator line does; `w₊`'s alone, an arc.
    match (on_lo == Some(false), on_hi == Some(false)) {
        (true, true) => {
            parts.extend([part(lo, t_lo[0], true), part(lo, t_lo[1], true)]);
        }
        (false, true) => parts.push(part(hi, t_hi[0], false)),
        (false, false) => {}
        (true, false) => return Section::Tangent(SectionCertRead::ConeSphereGenerator.erased()),
    }
    let single = parts.len() == 1;
    Section::Components { parts, single }
}

/// **A pair the section value builds** ([`geom_brep::pair_section()`]),
/// classified from it, its first surface `F`: a tangency it decided is a
/// [`Touch`] at the point where the section is one point and R-tan
/// otherwise; a count whose sweep ran out of its cap, R-spent; a pose
/// question undecided, a closed-form count that
/// pinches, and two tori decided one, R-tan, named by the decision; a
/// crossing the closed form cannot order R-order; a radius not definitely
/// positive, decided or not, R-reach: an operand's size is no tangency, and the pair has no arm
/// for it. A section a closed form counts is its components, each with
/// whether it winds about each carrier and its witness, certified single
/// when there is one, and the face whose chart boundary it reaches in a
/// channel the chart does not close, on a side that is not collapsed
/// (W1′, `pcurves::chart_side_bounds`), read at `band` as the loop walk
/// reads it; one no closed form counts is the march's, read by
/// `marched` ([`of_carried`]).
///
/// A component is a connected set of the section: arcs that end at a
/// shared node are one component (D2: a branch may end at a node), which
/// winds as its arcs claim; a component the region cuts is unbounded,
/// since a cut end lies past every face the operation holds (W1).
pub(super) fn of_pair_section<T: Decide>(
    read: &Result<geom_brep::PairSection<T>, geom_brep::SectionError>,
    band: Band,
    marched: impl FnOnce(&geom_brep::PairSection<T>) -> Section<T>,
) -> Section<T> {
    use geom_brep::{ClassCarrier, ComponentShape, Components, SectionError};
    let section = match read {
        Ok(section) => section,
        // Two parallel walls whose gap or nest reads in band meet in
        // rulings, a tangent ruling or nothing: every component is a line,
        // which W1 clears whatever the count. Whether the faces touch
        // along the ruling is the tangent locus's question (C7).
        Err(e) if e.parallel_walls_undecided() => {
            return Section::Components {
                parts: vec![Component::closed_form(true, [false, false], None)],
                single: false,
            };
        }
        // A crossing's side, undecided or decided `Zero`: the carriers
        // cross there, so it is no tangency.
        Err(e) if let Some(predicate) = e.crossing_side_undecided() => {
            return Section::Unordered(predicate);
        }
        &Err(SectionError::Unordered { predicate }) => return Section::Unordered(predicate),
        Err(SectionError::Escalated(margin)) => {
            let predicate = margin.reading().predicate;
            return Section::Tangent(predicate.unwrap_or(geom_core::UNNAMED_PREDICATE));
        }
        Err(SectionError::ApexStandOff(diag)) => {
            return Section::Tangent(diag.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE));
        }
        &Err(SectionError::Spent(cap)) => return Section::Spent(cap),
        &Err(SectionError::Pinched { predicate }) => return Section::Tangent(predicate),
        // A cone's aperture guard decided `Zero` over the region:
        // a margin in the band's zero, which a tighter band may part.
        Err(SectionError::ConeAtTheBand { .. }) => {
            return Section::Tangent(SectionCertRead::ConeAtTheBand.erased());
        }
        // Two surfaces decided one share a carrier: no component count
        // is certified, as at a tangency. Two tori (`TorusCoincidenceRead::Coincident`), two
        // cylinders, and a spline wall on a plane
        // (`geom_brep::NurbsSectionRead::PlaneCoincident`) or on a cylinder, cone,
        // sphere or torus (`geom_brep::CurvedPartnerRead::Coincident`) are decided one; the
        // refusal carries no pose, so it is named by the value.
        Err(SectionError::CoincidentSurfaces) => {
            return Section::Tangent(SectionCertRead::PairCoincident.erased());
        }
        // A kind pair the value serves refuses these on no arm of its
        // own: an operand's size (decided or not), and the refusals of
        // the arms it does not build.
        Err(
            SectionError::DegenerateOperand { .. }
            | SectionError::WrongLane { .. }
            | SectionError::RoutesToGeneralRung { .. }
            | SectionError::NoRegion { .. }
            | SectionError::Carrier(_)
            | SectionError::Size { .. }
            | SectionError::Spiric(_)
            | SectionError::Unaccounted { .. },
        ) => return Section::Intractable,
        Err(SectionError::NoMarch { scalar }) => return Section::NoLane(scalar),
    };
    let (f, g) = section.pose().operands();
    let components = match section.components() {
        Components::Counted(components) => components,
        Components::Marched => return marched(section),
        // Every component is open, ending on some of these sides (some
        // side, by the variant's contract): each clears by W1′ where
        // every side listed bounds its surface; otherwise the list is the
        // reader's to take.
        &Components::Reaching(reached) => {
            let [on_f, on_g] = reached.rims();
            if !(bounding(on_f, f, band).all(|b| b) && bounding(on_g, g, band).all(|b| b)) {
                return marched(section);
            }
            let side = if on_f.any() { Side::F } else { Side::G };
            return Section::Components {
                parts: vec![Component {
                    unbounded: false,
                    essential_f: false,
                    essential_g: false,
                    witness: None,
                    reaches: Some(side),
                    pad: 0.0,
                    apex_touch: None,
                }],
                single: false,
            };
        }
    };
    let ends = |c: &geom_brep::SectionComponent<T>| match c.shape {
        ComponentShape::Open { ends } => ends,
        ComponentShape::Loop | ComponentShape::Point => geom_brep::ComponentEnds::default(),
    };
    // A tangency the section still crosses is read through its
    // components: a node whose arcs all have carriers, and a tangent
    // ruling the region cuts, an unbounded component W1 clears however it
    // touches. Any other tangency is R-tan, or a touch at one point: the
    // pinch among them, whose node the value does not list while its
    // lobes mint no carrier.
    let pinched = matches!(
        section.pose(),
        geom_brep::PairPose::CylinderCylinder(pose) if pose.pinched()
    );
    let crossed =
        !section.nodes().is_empty() && components.iter().all(|c| c.carrier.unminted().is_none());
    let unbounded = section.nodes().is_empty()
        && !pinched
        && !components.is_empty()
        && components.iter().all(|c| ends(c).cut);
    if let (Some(zero), false) = (
        section.tangency().map(|z| z.decision.name()),
        crossed || unbounded,
    ) {
        return match components.as_slice() {
            [c] if c.shape == ComponentShape::Point => match c.witness {
                Some(at) => Section::touch(zero, at, false),
                None => Section::Tangent(zero),
            },
            _ => Section::Tangent(zero),
        };
    }
    // A cone's apex on its partner where the cone's form is definite there
    // is a touch at the apex (C5), decided a coincidence, not a tangency:
    // a component of its own beside the others, named by the row the
    // section decided it on (`kc_apex_on_partner`, or a coaxial partner's
    // root station at the apex).
    let apex_row = || {
        use geom_brep::Coincident as C;
        section
            .coincidences()
            .map(|(c, _)| c)
            .find(|c| matches!(c, C::SphereThroughApex | C::TorusThroughApex))
            .unwrap_or(C::ConeApex)
            .name()
    };
    // Each component's node-joined set, the value's own ([`geom_brep::NodeSet`]),
    // which claims the set's winding: an arc of it claims none.
    let sets = section.node_sets();
    let set_of = |i: usize| sets.iter().position(|set| set.arcs.contains(&i));
    let mut parts: Vec<(Option<usize>, Component<T>)> = Vec::new();
    for (i, c) in components.iter().enumerate() {
        let ends = ends(c);
        let [on_f, on_g] = ends.rims;
        let set = set_of(i);
        let winds = set.map_or(c.winds, |k| sets[k].winds);
        let part = Component {
            unbounded: ends.cut,
            essential_f: winds[0],
            essential_g: winds[1],
            witness: c.witness,
            // Only rim ends reach a chart side; a cut end or a node end
            // clears nothing here.
            reaches: if bounding(on_f, f, band).any(|b| b) {
                Some(Side::F)
            } else if bounding(on_g, g, band).any(|b| b) {
                Some(Side::G)
            } else {
                None
            },
            pad: c.pad,
            apex_touch: matches!(
                c.carrier,
                ClassCarrier::Unminted(geom_brep::NoCarrier::ApexTouch)
            )
            .then(apex_row),
        };
        match parts.iter_mut().find(|(s, _)| set.is_some() && *s == set) {
            Some((_, joined)) => {
                joined.unbounded |= part.unbounded;
                joined.essential_f |= part.essential_f;
                joined.essential_g |= part.essential_g;
                joined.reaches = joined.reaches.or(part.reaches);
            }
            None => parts.push((set, part)),
        }
    }
    Section::Components {
        single: parts.len() == 1,
        parts: parts.into_iter().map(|(_, c)| c).collect(),
    }
}

/// **Whether the value reads the pair's carriers tangent along one
/// parallel and meeting nowhere else**: the held section's own pose
/// decided the two carriers coaxial and tangent along one parallel
/// ([`geom_brep::PairPose::tangent_parallel`]). The section's count is
/// no claim on its own: a tangent pose lists its tangency as one stand-in
/// component whatever the rest of the section is (two tori whose rings
/// touch off a common axis also cross along two curves through the shared
/// meridian's poles).
///
/// Coaxial surfaces of revolution meet in parallels, one for each point
/// where their meridians meet in a half-plane bounded by the axis. On
/// the poses the claim reads, each meridian there is a line or a circle:
/// the cylinder's wall line, the sphere's circle about a point of the
/// axis, and a ring torus's tube circle, which lies wholly in the
/// half-plane. Two of them meet in at most two points counted with
/// multiplicity, and a tangency counts two, so the tangent parallel is
/// the whole section.
///
/// It covers a cylinder and a sphere of one radius, and a sphere or a
/// cylinder coaxial with a ring torus and tangent to its tube. It does
/// not cover two tori (coaxial or not), a cone and a torus, a plane and a
/// torus (the table holds its tangent circle, but its pose names no
/// tangent parallel, [`geom_brep::PairPose::tangent_parallel`]), a
/// spindle torus (whose tube crosses the axis), or a touch at a point;
/// each of these reads no claim here and stays R-tan.
///
/// On each arm that answers, the section lists exactly that parallel:
/// the tangency decided `Zero`, no node, one loop. That is asserted in
/// debug builds, not read.
///
/// [`of_pair_section`] refuses such a section R-tan, since its count is
/// not certified across the poses the margin admits. A rim junction
/// glued on the parallel answers it by its own arm
/// (`ops::Exempt::NoCrossings`).
pub(in crate::boolean) fn lone_tangent_parallel<T: Decide>(
    read: &Result<geom_brep::PairSection<T>, geom_brep::SectionError>,
) -> bool {
    let Ok(section) = read else {
        return false;
    };
    let tangent = matches!(section.pose().tangent_parallel(), Ok(Some(_)));
    debug_assert!(
        !tangent
            || (section.tangency().is_some()
                && section.nodes().is_empty()
                && matches!(
                    section.components(),
                    geom_brep::Components::Counted(c)
                        if matches!(c.as_slice(), [one] if one.shape == geom_brep::ComponentShape::Loop)
                )),
        "a pose tangent along one parallel lists that parallel alone"
    );
    tangent
}

/// **Whether each side of `surface`'s chart `reach` names bounds a face
/// on it** (W1′, [`crate::pcurves::chart_side_bounds`]), side by side.
pub(super) fn bounding<'a, T: Decide>(
    reach: geom_brep::ChartReach,
    surface: &'a geom::Surface<T>,
    band: Band,
) -> impl Iterator<Item = bool> + 'a {
    reach
        .sides()
        .map(move |side| crate::pcurves::chart_side_bounds(surface, side, band))
}

/// **A section no closed form counts, read from its march** (W0 to W4
/// on the march's components): no branch is W0, its receipt being the
/// march's exhaustiveness; each loop winds as its turns about each
/// surface's axis and core read over its narrow chain do (W2,
/// `geom_brep::pair_section::winds`); its witness is its carrier's
/// middle point, within its reach of the component, so W3 places it with
/// that pad ([`Component::pad`]); and the march's count is certified, so
/// a lone loop is W4's. At
/// a scalar with no march it is R-lane; one whose reading ran out of a
/// cap of the kernel's is R-spent ([`geom_brep::CarryError::ran_out`]); a
/// march or loop reading that refused otherwise is R-march.
pub(super) fn of_carried<T: Decide>(
    carried: Result<&geom_brep::CarriedSection<T>, &geom_brep::CarryError>,
) -> Section<T> {
    use geom_brep::{CarryError, CarryRefusal};
    let section = match carried {
        Ok(section) => section,
        Err(e) if let Some(cap) = e.ran_out() => return Section::Spent(cap),
        Err(CarryError::Refused(CarryRefusal::NoLane { scalar })) => {
            return Section::NoLane(scalar);
        }
        Err(
            CarryError::Refused(CarryRefusal::Unminted(_))
            | CarryError::Refused(CarryRefusal::OpenArc { .. })
            | CarryError::Refused(CarryRefusal::March(_))
            | CarryError::Refused(CarryRefusal::SideRow(_))
            | CarryError::Refused(CarryRefusal::Winds(_))
            | CarryError::Refused(CarryRefusal::PadShort { .. })
            | CarryError::Refused(CarryRefusal::TubeUnread(_))
            | CarryError::Refused(CarryRefusal::PadsMeet { .. })
            | CarryError::Refused(CarryRefusal::CutEndsOnTwoArcs { .. })
            | CarryError::Escalated(_)
            | CarryError::Desync(_)
            | CarryError::Refused(CarryRefusal::Unwalked(_)),
        ) => return Section::Unmarched,
    };
    let components = section.components();
    Section::Components {
        parts: components
            .iter()
            .map(|c| Component {
                unbounded: !c.closed(),
                essential_f: c.winds[0],
                essential_g: c.winds[1],
                witness: Some(c.witness.map(T::without_tangent)),
                reaches: None,
                pad: c.reach,
                apex_touch: None,
            })
            .collect(),
        single: components.len() == 1,
    }
}

/// **The per-pair rule** over a classified section.
///
/// `evented` says whether the reduction recorded an event on this pair;
/// `describes` asks W2's question of a face (cached by the caller);
/// `place` places a witness point in `[F, G]` against the band it is
/// handed, `None` for no verdict: `band` itself for a closed-form point,
/// and `band` padded by twice a marched witness's pad
/// ([`Component::pad`]).
///
/// # Errors
///
/// The pair's [`Refusal`].
pub(crate) fn certify_section_pair<T: Decide>(
    section: &Section<T>,
    evented: bool,
    band: Band,
    mut describes: impl FnMut(Side) -> Sheet,
    mut place: impl FnMut(Point3<T::Value>, Band) -> [Option<FaceContainment>; 2],
) -> Result<Vec<Cleared>, Refusal> {
    let (parts, single) = match section {
        Section::Components { parts, single } => (parts, *single),
        &Section::Tangent(name) => return Err(Refusal::Tangent(name)),
        &Section::Unordered(name) => return Err(Refusal::Unordered(name)),
        // Two cones' touch at their common apex, a vertex both faces hold,
        // is that vertex pair's, whose contact is the pair's event there:
        // the vertex lanes read the touch's neighbourhood with their fan
        // arms, so it clears evented or not. Only an apex touch: any other
        // touch at a vertex keeps the rules below, which no vertex lane
        // has been shown to stand in for.
        Section::Touch(t) => {
            let placed = place(t.at, band);
            if t.apex
                && let [
                    Some(FaceContainment::OnVertex(_)),
                    Some(FaceContainment::OnVertex(_)),
                ] = placed
            {
                return Ok(vec![Cleared::TouchAtVertex]);
            }
            if evented {
                return Err(Refusal::Tangent(t.name));
            }
            return [Side::F, Side::G]
                .into_iter()
                .zip(placed)
                .find(|&(_, at)| at == Some(FaceContainment::Out))
                .map(|(side, _)| vec![Cleared::TouchOut(side)])
                .ok_or(Refusal::Tangent(t.name));
        }
        Section::Intractable => return Err(Refusal::Reach),
        Section::NoLane(scalar) => return Err(Refusal::NoLane(scalar)),
        Section::Unmarched => return Err(Refusal::Unmarched),
        &Section::Spent(cap) => return Err(Refusal::Spent(cap)),
    };
    let mut out = Vec::with_capacity(parts.len());
    for c in parts {
        // The apex is a vertex of the cone's face wherever the face holds
        // it, and the pierce there, or the vertex pair, reads which side of
        // the partner each of its rulings leaves on; anywhere else it is no
        // point of the face.
        if let Some(name) = c.apex_touch {
            let placed = c.witness.map_or([None, None], |at| place(at, band));
            out.push(match placed {
                [Some(FaceContainment::Out), _] => Cleared::Out(Side::F),
                [_, Some(FaceContainment::Out)] => Cleared::Out(Side::G),
                [Some(FaceContainment::OnVertex(_)), Some(_)]
                | [Some(_), Some(FaceContainment::OnVertex(_))] => Cleared::TouchAtVertex,
                _ => return Err(Refusal::Tangent(name)),
            });
            continue;
        }
        if c.unbounded {
            out.push(Cleared::Unbounded);
            continue;
        }
        if let Some(side) = c.reaches {
            out.push(Cleared::Reaches(side));
            continue;
        }
        let mut unread = false;
        let mut essential = |on: bool, side: Side| {
            on && match describes(side) {
                Sheet::One => true,
                Sheet::Not => false,
                Sheet::Unread => {
                    unread = true;
                    false
                }
            }
        };
        if essential(c.essential_f, Side::F) {
            out.push(Cleared::Essential(Side::F));
            continue;
        }
        if essential(c.essential_g, Side::G) {
            out.push(Cleared::Essential(Side::G));
            continue;
        }
        let undecided = if unread {
            Refusal::Unread
        } else {
            Refusal::Undecided
        };
        if single && evented {
            out.push(Cleared::LoneEvented);
            continue;
        }
        let Some(p) = c.witness else {
            return Err(undecided);
        };
        let [at_f, at_g] = match band.padded(2.0 * c.pad) {
            Ok(padded) => place(p, padded),
            Err(_) => [None, None],
        };
        if at_f == Some(FaceContainment::Out) {
            out.push(Cleared::Out(Side::F));
            continue;
        }
        if at_g == Some(FaceContainment::Out) {
            out.push(Cleared::Out(Side::G));
            continue;
        }
        if !evented && at_f == Some(FaceContainment::In) && at_g == Some(FaceContainment::In) {
            return Err(Refusal::Loop);
        }
        return Err(undecided);
    }
    Ok(out)
}

#[cfg(test)]
mod cone_pair_search;
#[cfg(test)]
mod cone_search;
#[cfg(test)]
pub(super) mod search_kit;
#[cfg(test)]
#[path = "section_cert_axis_pose_rows.rs"]
mod section_cert_axis_pose_rows;
#[cfg(test)]
#[path = "section_cert_cone_pair_rows.rs"]
mod section_cert_cone_pair_rows;
#[cfg(test)]
#[path = "section_cert_cone_rows.rs"]
mod section_cert_cone_rows;
#[cfg(test)]
#[path = "section_cert_parallel_tori_rows.rs"]
mod section_cert_parallel_tori_rows;
#[cfg(test)]
#[path = "section_cert_rows.rs"]
pub(crate) mod section_cert_rows;
#[cfg(test)]
#[path = "section_cert_spline_pair_rows.rs"]
mod section_cert_spline_pair_rows;
#[cfg(test)]
#[path = "section_cert_spline_rows.rs"]
pub(super) mod section_cert_spline_rows;
#[cfg(test)]
#[path = "section_cert_square_rows.rs"]
mod section_cert_square_rows;
#[cfg(test)]
#[path = "section_cert_tangency_clear_rows.rs"]
mod section_cert_tangency_clear_rows;
#[cfg(test)]
#[path = "section_cert_touch_doors_rows.rs"]
mod section_cert_touch_doors_rows;
#[cfg(test)]
mod square_search;
