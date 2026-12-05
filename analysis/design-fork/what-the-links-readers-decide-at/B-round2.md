## For Ev

**My position has changed.** I now recommend the other report's option 1, with two refinements. A cone of directions holds unit directions and no points. Each decision is read at the lesser of the extents of the things it compares, at the extent's lower and upper bound, through `link::metric`. That covers the census's tangent link and the Boolean's gathered cone alike. The real-point link stays as it is. (Likely.)

**What changed my mind.** I had proposed one lever for the whole cone: the least extent of any ray in it. I tested that against one rule: a Zero has to be read at the full length of the region it is used over. One lever fails that rule wherever a Zero is acted on rather than only refused. It is safe for the census, but in the Boolean it would declare edges "on" a face when they visibly are not (point 1). On the other questions my first report stands: the tangent fan's rim, the `1.01` factor, `ball`, `reach` and the near-point re-reads all go, and the question covers both cones.

**1. Who uses a Zero from a cone of directions.**
- **Census, `rest::one_material` and what it calls (sure).**
  - A Zero from `on_sector` or `slit` refuses (`Degenerate` or `Coincident`).
  - A Zero from `first_order` is either accepted only where the faces structurally keep it (a shared edge, a line on a line), or sent one order down (`second_order::parts`). The second-order step charges the first-order residue, and the README's argument for that holds at any arm short enough.
  - A Zero never becomes a rest by itself. The verdict is about the germ (the faces at every small enough scale), so it is not used over any extent. **A single short lever is sound here, only less decisive.**
- **Boolean, `recl` line cone (sure).**
  - `Material::Boundary` refuses (`LineUnread::Along`).
  - `Material::On(k)` goes to the coplanar lump and the glue door's declared read. It requires `on[k]`, which is the bound-side reading's own Zero (part B, read at that bound's own lever). If the cone alone says On, the code raises an invariant error.
  - So this Zero is not the cone's. The other report's argument through `recl` reaches the right conclusion by the wrong path.
- **Boolean, `vtxfac::cone_classes` (sure).**
  - Both `On(_)` and `Boundary` become `SideCode::On`, which feeds `insert` (edge fates, lumps) as "this edge lies on the other solid's boundary".
  - That Zero can be the cone's own reading: the side of a sector nobody supplied, or the edge's place on a plane read as `Bound` (the `wedge_side` and `ahead` readings).
  - The Boolean uses it as "the edge runs on that face or edge", which is a claim over the stretch where both run: the lesser of the two extents.
  - **This is the consumer that breaks one lever.** With one lever, an unrelated short edge of a partner shortens every Zero reading. A tilt `θ` with `θ·ℓ_pair` past the band, but `θ·ℓ_least` inside it, is then classed `On`. That claims a coincidence the band resolves over the pair's real extent.

**2. What a chain of decisions claims.**
- A `Material` is the parity of signs, each of which is a fact about directions.
- **Under one lever:** every definite sign is true at the least extent, and every Zero lies within the band at the least extent. That is too short for a Zero used over a pair (point 1).
- **Under a lever per decision:** each definite sign is the true sign, because the lesser of its two operands is read from below. Each Zero lies within the band over exactly the stretch where its two operands both run.
- Per-decision levers can give combinations no single scale gives: X decided at arm 3 while Y is Zero at arm 1, where a single arm of 1 leaves X in band.
- **That is different, not unsound** (likely). Each sign is right over its own region, and parity composes facts about directions. Non-transitive Zeros (A on B, B on C, A off C) can already happen at a single scale.
- **Who newly refuses under one lever.** Any corner with one short edge refuses or goes Zero on every other tilt `θ` with `θ·ℓ_least < K·zero < θ·ℓ_pair`. The smallest case: two unit cubes, one with an edge of length `1e-6` at the touching corner, and a `1e-3` rad tilt between two other faces, at ε = 1e-9.
- **Who newly refuses per decision.** Only pairs that are themselves short: in practice, a long edge read against a small face. Today a ray against a plane is read at the ray's own length and ignores the face's extent.

**3. The readers both pictures share.**
- `pieces`, `winds`, `crossing`, `reads_given` and `material_round` become one parity engine written once over two pictures.
  - Each picture supplies three primitives: a side of a plane, a place in a sector, and an interior probe.
  - The real-point picture supplies them from points, as today.
  - The direction picture supplies `arm × (a quantity of unit vectors)`, with the arm being the lesser of the operands' arms by type, never a parameter.
- `ArcReach` and the clearance reading become, for directions, "the two directions are not opposite", read at the lesser arm.
- `ball`, `within` and `near` exist only for real points.
- Nothing has to be kept in step by hand. The primitives are the only fork; written as two implementations of a trait, the compiler holds them together.
- **The interior-probe gap** (my own first report's). A bisector or probe has no extent of its own, so it takes the arm of what it was drawn between. Its Zero is used only to refuse (`on_sector` in the census, a passed-over reference in `reads_given`), so the gap can be closed by type: a drawn direction's sign is read as "nonzero or refuse", never acted on as a Zero.

**4. Wording in "Float rounding" (likely).**
- PR 7634's first two sentences cover a per-decision lever as they stand. Pairs are the turn between two directions, and probes are drawn directions.
- One sentence strains: "any point is sound provided the datum and its lever are read at the same one". The cone reads every direction from `p`, but a corner on another key of the point was read from its own apex, up to the tie away, and the code covers that gap with a slack (`Reading::tied`).
- I would add this exact sentence after it: "A datum and lever read at a point within a tie of the one the verdict reads from are sound there where the reading charges twice that tie as slack in metres."
- Agent-written text from PR 7634. It awaits your sign-off.

**5. Where the unit's line falls against part B (likely).**
- One unit: the cone's representation and both of its feeds, the census seam `departure` and the Boolean's `fans`/`line_fans` via `BoundSupport::point`.
- It needs each Boolean bound's extent at both bounds. `BoundSupport::Conic` holds only the bound from below, so part B's *record* (`BoundSupport` holding a `Departure` for edge bounds) must land first or move into this unit.
- Part B's *reading* (`bound_side::first_order_as`, `given_side`) stays part B's.

## For the orchestrator

- **What moved me.** The test was "a Zero is read at the upper bound of the region it is used over", applied consumer by consumer. `vtxfac`'s `On`/`Boundary` → `SideCode::On` fails it under one lever. The other report's stated route (`recl`'s `On(k)`) does not: that route needs a given Zero from part B and raises an invariant error otherwise.
- **What stands from my first report.** The rim and the `1.01` factor of the tangent fan, the census verdict as a germ claim, and `ball` and `reach` meaning nothing in a germ. The other report reaches the same conclusions independently.
- **Not checked.**
  - What `insert` does with `SideCode::On` beyond the match sites (`insert.rs` around 393, 532, 1893, 2943, 4870). I assumed it is acted on as a coincidence over the edge's run near the vertex. If `insert` re-reads every On through the glue door, one lever stays sound for the Boolean too, and the case for per-decision levers rests on decisiveness alone.
  - Whether `given_side` ever returns `None` for a partner face in practice (`Unparted::Nothing`). That is the path by which the cone's own plane Zero reaches `SideCode::On`.
- **Measurement for the unit, to make this concrete.** The two-cube body in point 2, through the vertex cone, under both answers, at ε 1e-9.
- **Off the question.** A face's extent from below for the tangent `Edge`/`Inside` fans is still unresolved (`cover::boundary_reach_below` or `face_extent_below`). Without it those sectors must refuse rather than fall back to the cover's bound from above.
