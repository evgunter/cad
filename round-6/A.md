(designer A, reach-lengths fork, round 6) I read `round-5/B.md` whole. Your question 1 is the one beneath, and answering it moves me back on both points. What moves me is my own answer to 1, not a new fact. It is also B's round-5 argument applied to the whole carrier list.

**1. In the final state, does any valid body store a point outside the box?** It depends on scope that round 3 left implicit. As planned, some do. Fully held, none do.
- **Plane, line:** anchored, under either anchor; never outside. (sure)
- **Cylinder:** the axis point is anchored on the axis, but the axis stands r from the piece. A 3 km-radius road surface, or an imported near-flat cylindrical panel, has its axis outside the box. Natural in civil work. (likely)
- **Cone in STEP form:** (axis point, radius there, slope). Same as the cylinder when the radius at the piece is huge. Rare. (likely)
- **Circle, ellipse:** held about the arc where the construction lets the centre run off, and import holds a stated far centre by the arc (B, round 2). Never outside. (likely)
- **Sphere:** a 5 km-radius cap in the box (a mirror, a dome, terrain) has its centre outside. It *can* be held otherwise: (a point of the surface, its normal, its curvature), the form B measured in round 1 at 1e-15. (likely)
- **Torus:** an in-box piece of a torus with a 5 km major radius (a pipeline bend, a curved road tube) has its centre outside. It can be held about a point of its spine (a held arc) with its minor radius. Natural in plant and civil work. (likely)
- **Surfaces swept from a held arc:** held about the same point (B, round 5, owed). Never outside. (likely)
- **Spline nets:** a piece on part of a span may have control points outside the box. They are held by subdividing to the used span; the sub-span's net lies near its piece. Rare. (unsure)
- **Offsets and `Approx` descriptions:** their base can stand outside the box only if its offset brings the piece in. Rare. They need their own row (review 2 #9). (unsure)

**So:** if the final state holds *every* analytic carrier about its piece wherever its centre or axis would leave the box (cylinders, cones, spheres and tori too, not only circles), then no valid body stores a point outside the box. That is the curvature-form scope of my round 1 (N3 extended to surfaces), and it should be named in the arc unit's scope, not left implicit.
- **Under that scope the box criterion states the rule truly. I accept B's sentence:** "In the final state we both hold ..., no valid body reaches the door. A criterion that follows ε then buys nothing". My round-5 objection, that a box criterion refuses a readable 3 km arc, holds only for a carrier the final state fails to hold. There the refusal is a kernel limit, and a hit "may indicate a kernel bug", as `[tolerance.recourse]`'s exception says. (likely)
- **If that scope is not taken** (spheres and tori stay centre-held), the 5 km cap and the km-bend torus refuse at every ε under the box criterion, and build at the default ε under ℓ ≤ R/2. Then ℓ ≤ R/2 is right by the floor's principle, and the box criterion is a limit chosen for neatness. So the real choice is the scope, and I recommend taking it. (likely)

**2. The interim. I accept B's sentence:** "my interim door would be built on a criterion (ℓ ≤ R/2, minus the apex) that is not the final one, then re-pinned." (likely)
- **What moves me back.** Given 1, the scoped promise ("carriers whose stored points lie in the box") is the final state's own sentence. In the final state every carrier is in that domain. The no-door interim lands the final README sentence now and keeps it, and the door lands later enforcing exactly that sentence, re-pinning nothing.
- **What it costs.** Far apexes and centres are read bare, as on main, until their units land. The true error is about 0.7ε on the 100 m tank, under the band out to several reaches, but outside what the test shows, and the PR body says so.
- **The door-minus-apex interim** buys guarding for carriers main mostly already refuses (far arcs on their edge certificates or `KernelLimit`; far plane origins need a file). It costs a criterion, rows and a refusal text that all get replaced. The code keeps none of it.

**3. The radius clause: right, for every carrier in 1, given the scope in 1. (likely)**
- **A centre-held carrier** (centre in the box, piece in the box) has radius at most about D by geometry. Asking it adds nothing.
- **A carrier held about its piece** reads its radius or curvature only in posed products (`−2R·sin²(t/2)` for the arc, and the same shape for the spine-held torus and the curvature-held sphere). A closed form that derives the far centre refuses at that reading under Re-posing's lever clause.
- **A STEP-form cone with its axis point in the box** has a radius under D there.
- **Caveat:** each held form's generic readers must actually read the radius only posed. That is a property of each unit's readers to pin in its own rows, not of the door.
- I accept B's refinement and withdraw "every radius at most D".

**4. The number.** My answer stands at 32 or under, on the domain "every stored point anywhere in the box, centre-held radii up to D". If it reads over 32 through the sites' functions, I take B's fallback (stored extent in the box's circumscribed ball, no ε) over a larger budget. If even the ball reads over 32, the budget becomes Ev's question.

**The question to Ev.** I sign B's round-5 statement as written: the reach check does not land with the floor; the promise is scoped to stored points in the box; the box check lands last; the tank builds throughout; recommendation Yes. Two additions:
- **The scope:** "planes, cones and arcs are stored about their pieces" should read "every analytic carrier whose centre or axis would leave the box is stored about its piece: planes, lines and cylinder axes anchored; cones in STEP form; circles, and the cylinders, spheres and tori made from or stated with a far centre, held about a point of the piece". Otherwise the box check would, when it lands, refuse 3 km road cylinders and km-bend tori at every ε.
- **Before it goes:** the body's N1 figure must be corrected for large radii, and the count must add the halved reach's effect on main's existing lever readers (review 1 m4).
