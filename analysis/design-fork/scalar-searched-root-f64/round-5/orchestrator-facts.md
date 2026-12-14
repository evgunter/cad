# Facts checked by the orchestrator before reconciling round 5

A read-only search on main at `1b831db5cf4`, about 05:58Z. These are A's three "to check" items.

1. **No reader asks the curve against the trim edge for a strict crossing.**
   - A crossing inside the span is placed as a point. `face_reading.rs:324-372` calls `contain::placed_within_reach` (`contain.rs:745-772`). `OnEdge` and `OnVertex` hold only where the reach is inside the band's zero; otherwise `BeyondReach` becomes `Unsettled::Reach`. The spline-face interior arm is the same (`reduce.rs:4309-4321`).
   - **The machinery exists, but is wired elsewhere.** The boundary pass reads the span against each boundary edge through `curve_pair::meet` (`curve_face.rs:314-341`), which covers every carrier pair (`curve_pair.rs:103-117`). It is wired only into SPLICE's stretch reading (`stretch_reading.rs:232-276`): windows, touch arcs and joined ends.
   - The stretch reading's carrier distance exists only for the plane, sphere, cylinder and ring torus (`carrier_distance.rs:34-49`). Other carriers are `Held`.
   - The edge-against-edge reading for a strict crossing is named only as the alternative in the open P1 `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (line 19). It is unbuilt and no row builds it.
   - `work/splice/a-stretch-near-a-faces-boundary-…` is closed (PR 8039). Its scope is in-band runs and joined ends, not strict crossings.
2. **`sign_change`** (`piece.rs:53`, reached from `walk.rs:879`) bisects on `prove` alone on the steep path (`walk.rs:826`, `k_stats.rs:1015-1019`). So the steep bracket's two adjacent floats do not depend on ε. The shallow path decides against the band (`walk.rs:820`), and `root_lever` reads ε to choose the path (`walk.rs:1024`).
3. **`near_end`** reads the end against the band first (`walk.rs:257-261`, `322-341`). Its own test takes a root as the end's meeting within ε of arc, not within ε ÷ sine (`walk.rs:1246-1249`). The ε ÷ sine case is handled by the shallow joined bracket (`Closing::Joined`, `walk.rs:797-803`) and the end rule's run (`span.rs:840-851`). A's "span end holds by `near_end`" is therefore only partly right: under no-test, the steep path has no ε ÷ sine end window of its own.
