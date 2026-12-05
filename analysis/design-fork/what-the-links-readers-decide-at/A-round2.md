## For Ev

**Position now (likely).** Unchanged in substance: a cone of directions holds unit directions, each bound ray keeps its departure (direction and reach at both bounds), no reader forms a point from a lever, and each decision is levered at the lesser extent of the two things it compares, at both bounds, through `link::metric`. No sentence of "Float rounding" changes.

**What changed.**

- **Withdrawn:** my claim that one least lever is on the wrong side for the Boolean because `Material::On` feeds the coincidence lump. I read the consumers (list below). `recl` sends `On` to a relation the glue door already recorded, or refuses; `boolean::unglued_corner`'s doc says it: "an unglued Zero acts over no extent". The least lever is not unsound there. It refuses or relabels more.
- **Taken from the other report:** the cone's sectors stand on different apices, within the tie. Its third-sentence point is real. It bites a cone that *holds* a lever; mine holds none (each departure is one point, one extent), so the sentence stands as written.
- **Sharpened:** the two answers differ less than they looked. What a ray holds is one question. Which lever a decision reads is one function at the door. "The least of all" is that function's coarsest value, and it can be computed from rays that hold their reaches; the reverse cannot. So rays should hold their reaches whichever lever wins.
- **Narrowed:** "no positions" means no position formed from a lever. One reader needs a real point (`rest::on_carrier`, a line edge's point against a cylinder); it takes the line's far vertex from the departure.

**The three points of difference, each by a named test.**

*One lever or one per decision.* Test: can the Boolean's cone be read at one lever at all? No (sure). `Cone::reads_given` takes each plane side as given by the bound-side reading (`sectors::given_side`), which reads the edge at its own reach, to the order the face's curvature needs; the cone's own reading only defers to it or contradicts it. So that verdict is already a chain at several levers, and stays one unless the bound-side reading is shortened to the cone's least, which is a reading "of the whole bound" by its own doc. Second test: where does the tree say a Zero is read? `rest::judge`: "a Zero read at a far point is a Zero at every nearer one, so that is where the fewest coincidences are taken", and the README: a Zero from above, a lever never shorter than the region its verdict governs. The least lever takes the most coincidences, not the fewest. For the census's verdict alone the least lever is sound (likely) and I would accept it there as a fallback.

*Positions at the lever, or none.* Test: PR 7634's own sentence, "a length that places or sizes geometry is a read of that geometry, not of a lever", and the departure record's doc, "no vector scaled by a lever is made from it". Positions drawn at the lever are that. Second test: the other report's own gap. A midpoint of two points at `L` lies nearer than `L`, so its Zero is read at a shorter lever by a factor that is not an extent (README: "a dimensionless factor belongs to the reading, not the arm"). With unit directions the probe is normalized and read at the full arm; the gap cannot be written. Third: its objection that directions break the door's rule against levered margins. `link::metric` already admits exactly this form, a unit direction against a plane at an arm, in metres (`Distance::departure`'s `Rise`, `Distance::facing`).

*Whether ratified text changes.* Mine: none. The other answer needs three: the first sentence widened to n directions, a clause that several directions read at one lever, and a clause that points within a charged slack count as one.

**1. Every consumer of a Zero out of a cone of directions.**

- `recl::resolve_edge_edge`, `On(sector)`: to `coplanar`, which lumps on a declared junction or tangency, else `require_same`: the glue door's recorded relation, else refusal. Never acted on alone.
- Same, `On(held face)` and `Boundary`: refusals (`AlongFace::Flush`, `LineUnread::Along`).
- `vtxfac::cone_classes`, `On` and `Boundary`: `SideCode::On` in an `EdgePieceClass` row, published in `BooleanNaming::edge_classes`. `boolean/mod.rs` says these rows are "a measurement of their own", not what the classification decided. editor-core reads `class != Out` as "in the closed body" for a named edge's sense at a vertex. A label of the piece beside the vertex; no geometry is built on it. This is the one consumer that acts on the Zero, and a Zero taken at the least lever relabels a piece that is outside along its own run.
- `Cone::reads_given`, a plane read Zero where a side was given: takes the given side. The Zero defers; it is not acted on.
- Census, `rest::sectors_material`: a probe on another sector (`on_sector`) refuses (`Degenerate`, `Unreadable`, `InBand`). A ray on two sectors' planes strictly inside both is a `Crossing`, confirmed in the ball.
- Census, `rest::first_order`: a bound on another's plane is kept only by structure (the same edge, two lines, one circle read Zero one order down, a ruling), else goes one order down with its residue charged (`second_order::parts`), else refuses.
- Census, `Cone::closes`, `on_ray` (lens pairing), `Place::Bound`: two bounds read as one ray by geometry alone. These feed a rest.
- Census, `thorns`, `lensed`, `at_apex`: `On` or `Boundary` round a thorn, a lens or a nappe refuses.
- A rest: no error at the point. A claim about the germ.

None builds on a Zero over a region longer than the least extent. The third census item is the one to watch: under the least lever two bounds that part by `ε × (their run / the least extent)` pair as one ray. I did not find a body where that gives a wrong rest.

**2. What a verdict claims.**

- *One lever `L`.* A Zero: within the band at radius `L`. A definite sign: apart by the escalation already at radius `L`. The verdict is the cone as the band resolves it at the least extent.
- *Per decision.* A Zero: the two stay within the band out to where the shorter ends. A definite sign: apart by the escalation where the shorter ends. The verdict is the exact cone's, given those coincidences and signs.
- *A combination no single scale yields:* yes. A direction `1e-6` off a ray of reach `1e-4` reads Zero, and `1e-8` off a plane with arm `1` reads definite, at ε `1e-9`; at either single scale both read alike. Only different, not unsound (likely): each is true of its pair. The contradictory case, on a sector's bound yet strictly off its plane, is excluded because a sector's arm is never longer than its bounds' reaches. Today's code already reads this way (`within` per ray, a plane at the point's own radius).
- *Newly refusing or newly Zero under the least lever.* Smallest: a corner with one edge a thousand times shorter than the rest, at a self-touch on a curved face or paired with another solid's vertex. At ε `1e-6` and a `1 mm` edge, every sheet within about `0.2°` of another refuses or reads `On`, including pairs the short edge has no part in. In `recl` the new `On` becomes an unglued-corner refusal.
- *Under per-decision levers.* The same corner, but only readings against the two faces that hold the short edge. Plus, under either answer: a tangent whole plane read from below (a point near its face's boundary), and curved edges whose two bounds straddle.

**3. The shared readers.** `pieces`, `place`, `misses`, `crossing`, `winds`, `reads_given`, `closes` and `rest::one_material` become one implementation, generic over the ray: a real point, or a unit direction with its arm. The picture supplies a few primitives: a ray between two, where an arc meets a plane, the draw-in (for points, `within`; for directions, the lesser arm: the same idea), and the four distances. Ball confirmation and `ArcReach`'s second reach exist for points only. Nothing is kept in step by hand. Under positions at the lever the readers stay as they are, but the picture must exist at both bounds (two sets of points, in step), and `ball`, `near`, `within` and `ArcReach` remain in the path as no-ops or as branches on "is this a germ".

**4. Text.** None needed. If you want the rule written rather than derived, one sentence after "…or the face the direction lies in.": "A reading that combines directions out of one point is taken on unit directions, never on points placed at their levers, and is levered at the lesser extent of the two things it compares."

**5. The line against part B.** At `BoolSector`. The link's unit owns `Cone`, its readers, `Fan`'s shape, the census feed, and the Boolean's four call sites (`sectors::fans`, `line_fans`, `cone_classes`, `resolve_edge_edge`). Part B owns what `BoolSector` holds (`start_reach`, `end_reach`, `arm`), which is where the Boolean's reaches come from.

**Confidence.** Directions, no points from levers: sure. Per-decision over least: likely for the Boolean, a preference for the census. No text change: likely.

## For the orchestrator

- **A way to settle the lever without another round.** With rays holding reaches, the lever is one function at the door. The unit can run both (lesser of operands, least of all) on the same decisions and report, per verdict, what each newly refuses and newly reads Zero, at the three ε. That is the evidence Ev would want, and neither designer can supply it by reading.
- **What I read for the list.** `recl::resolve_edge_edge` through `coplanar` and `require_same`; `boolean::unglued_corner`'s doc; `vtxfac::cone_classes` and both of its callers in `boolean/mod.rs`; `EdgePieceClass`'s doc; editor-core's two readers (`names/emit_union.rs`, `names/emit_topo.rs`), where `class != Out` is all that is read; `sectors::given_side`. Not read: the rest of `recl` (`recl_sectors`, `recl_edges`), `fan::nappe_classes`, `boolean::fate`, `insert.rs`'s uses of `SideCode::On` (those codes come from pair records, not from a cone, as far as I saw).
- **Not shown:** that the generic readers are in fact one implementation. I listed the primitives from reading; `reads_given`'s reference construction (a centroid, then a bisector of normalized rays) and `crossing`'s widened stretch (`zero / (zero + ow)`, a ratio of metres) each need a look. The second mixes the band's zero with a distance, so in a direction picture it needs the arm inside the ratio.
- **Part B's ground that this touches.** Until `BoolSector` holds departures, `fans` and `line_fans` can only hand the cone `BoundSupport::lever()`, one bound. If the link's unit lands first, that is a seam to name on part B's row, and the acceptance line "no site of the link reads one bound" is true of the census and not yet of the Boolean; say so in the unit. If part B lands first there is no seam. I would not put `BoolSector`'s fields in the link's unit: part B's row lists about 300 fixture sites on them.
- **A sector's arm for a plane side.** I take it as the corner's arm (the lesser of its two bounds), as the departure unit settled for a divider. For a planar face that is shorter than the face runs; it is the settled type and I did not reopen it.
- **The other report's off-question notes** stand as far as I checked: `fan`'s `1.01` is also `chord`'s and `cleared`'s (both pictures of points). I did not check `judge`'s `own.reach.max(other.reach)`.
- **Still open from round 1:** the first-order sign between two curved edges' tangents, levered at their reach with no bend charged. Neither report settles it and neither answer depends on it.
