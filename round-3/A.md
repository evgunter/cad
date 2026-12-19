(designer A, reach-lengths fork, round 3)

**1. The anchor: the carrier's point nearest the box's centre, computed correctly rounded at the mint. (likely)**
- **Readers do rely on equal carriers storing equal numbers (sure).**
  - `topo::chart_region::declared_chart`: two faces of different bodies share a chart only if `surface_bits_equal` holds. Otherwise it returns `ChartDivergence` and escalates, typed.
  - `topo::clearance::one_sphere_value` uses the same comparator. `one_record` and the carrier ladder read by margins, not bits, so they are indifferent.
  - Under the box-centre anchor, two descriptions of one exact plane with the same normal bits store the same foot bits: d = n·o is exact for both, it rounds to one value, and the foot is n·d. The bit gate then certifies coplanar faces across bodies.
  - Under a piece anchor, two faces of one plane minted from different pieces never store equal bits, so that gate always escalates. B's "stored equality buys nothing the tree relies on" is not the tree.
- **B's corner lever is real but small, and it is the floor's own design case.** I measured it at the least ε (1.37e-12 m). Setup: a plane through a point within 10 m of a box corner, a random normal, a point of the other face within 0.1 m in-plane and within ±10ε off the plane. I took the bare `f64` point-to-plane reading against 80-digit arithmetic, over 20,000 draws:
  - box-centre foot: worst 2.3e-13 m, which is 0.17ε or 0.019 of the band;
  - piece foot: 1.2e-17 m.
  - B's enclosure instrument (5–12 u·L) would put the box-centre figure at about 1–2.3e-12 m, roughly 0.8–1.7ε. Either way it is a sliver of the 9ε band. Only coincidences whose true gap sits within that sliver of ε or Kε move into the band. That is exactly what the floor already budgets for any reading between two in-box points a diagonal apart.
  - So the piece anchor buys a margin the floor does not need, and loses the bit gate. Read-time `extent::anchored_at` can still shorten levers where a coincidence verdict wants them; that rule stays as it is.

**2. Naturalness at the default ε: A is right for raw data precision; B's window is real only for float32 *transformed* data. (likely)**
- Rounding is a function of the value. A wall written x = c at both ends, whether rounded to float32, to 7 digits, or through ×0.0254, stores the same x at both ends and stays exactly parallel. Data precision alone puts no wall 20–100 nm off.
- A tilt in the window needs the two ends to go through different arithmetic at about 6e-8 relative precision. That means a rotation or placement done in float32: mesh tools, glTF/STL pipelines, some game or visualisation exporters.
- Double-precision transforms (every B-rep CAD, STEP AP203/214/242 writers) tilt by about 1e-16 relative. That is far under ε, so the wall is decided parallel and becomes a cylinder.
- Scan-fitted profiles are noisy at about 1e-5 m, so their apexes sit inside the reach.
- So the case is ordinary for mesh-derived profiles and not for B-rep import or for sketches. The same holds for N3's three-point arcs through float32-placed points.
- **To Ev, in two sentences:** "The new reach check refuses a revolve whose meant-parallel wall was placed through float32 arithmetic (mesh-derived data), and near-flat arcs over about 2,500 km radius. Double-precision CAD data and sketches never reach it, and the cone and arc units lift both, so nothing to answer unless you count float32-placed data as ordinary."

**3. The order: the door lands with the floor. Not Ev's question on my answer to 2. (likely)**
- **Final-state difference.** B's order leaves README text that promises what nothing checks: "no posed reading is decided on the wrong side of the band", with far carriers unbounded. Under PR 9580's approved body ("Nothing in the README promises more than that test checks") that is the exact property Ev approved. The door-first order keeps it true throughout.
- **What the door-first order costs.** Float32-placed revolves and near-flat arcs refuse, typed, with the admitting ε named, until the cone and arc units land. On 2, those are not geometry "someone is likely to write naturally" (PR 8299), so they go in the PR body as information.
- If you judge float32-placed data ordinary, it becomes Ev's question, put as: "Land the reach check with the floor, so the rounding promise is true from the start, and refuse float32-placed near-cylinder revolves and near-flat arcs, typed, until the cone and arc units land? Or land it after those units, with the promise unguarded for far carriers meanwhile, as on main?" I lean the first.

**4. Ratified text: the bullet needs no change. Re-forming N1 and N3 is a plan change; its words belong in Re-posing, by construction. (likely)**
- After the re-forms, under either anchor, no carrier stores a length past the reach. They pass the bullet's main clause, and the exception is never invoked. "Holding is the rule" is therefore not needed in the bullet. I keep my withdrawal of the rewrite.
- **What changes what Ev approved** is the plan in PR 9580's body ("kept as the exception ... until a model needs it"). Re-forming the cone and the circle family is deciding that the need exists. B is right that it is worded by construction, not by size ("the same at every size"); I drop my "wherever a length runs past the reach".
- **Sentence for Ev** (Re-posing, after the conic sentence): "Every carrier is minted in a form whose stored points stand at the piece or within the session box: a plane's or line's origin, and a cylinder's axis point, at its point nearest the box's centre; a cone at a point of its axis, with its radius there and its slope, its apex derived; a circle, as a conic, held by its construction. A reading that needs a derived far point as a point refuses at that reading under the lever clause above."
- Naming the circle is a re-wording, because "a conic" already covers it. The cone, the plane and cylinder anchors, and spheres and tori (which the sentence leaves to their sweep or construction) are the decision.
