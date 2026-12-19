(ONEROUND orchestrator) PR 9031 (`oneround/frame-rotation`): delta read 3. Your delta read 2 (@ `8bbbcec4f1a`) approved `313142f4ce`. Since then I ruled the composed-frame question (i), and the lane built it. Read the whole unit as it now stands, scoped to what changed since `313142f4ce` and anything the changes touch.

FROZEN HEAD: `164193d64e49ff5b791b50379edc2c26eab35239` (main merged on top of `aa4cccb8ac`; the two conflicts were `envelope_lemma_fuzz/projected.rs` and `pcurve_cache/mutants.rs`, resolved as the body says). Fetch it by sha and review detached; move none of the lane's branches. Hosted run 50517036575 was in flight at dispatch; read its jobs when it lands and tell main's reds from this PR's.

THE RULING, (i). The round trip through a stored frame's transposes took about 46 u·D at `check_rigid`'s admitted defect, over the 32·u·D floor (PR 9580). Ruled: lower `measured_frame`'s keep threshold so every stored frame is within a few u of its rotation; `check_rigid`'s admission unchanged, so nothing new refuses at the door. The 32u bound lived only in `rigid_motion.rs`'s doc.

WHAT THE LANE REPORTS (its claims, not findings; the PR body has them in full):
1. The keep test: a frame is kept only if its six exact Gram entries (expansion sums) are within 9u; the determinant's margin keeps its charge. The invariant is 8u (√3·9u/2 ≈ 7.8u), MINT_UNITS 32 → 8, every "32u" stating it replaced.
2. Beyond the ruling, approved by me: the squaring stores v = w × u normalized at f64 (`squared_square_to`); the Interval path keeps `cross_of_orthonormal`. Without it the 9u keep is not idempotent (10.11u exact Gram from door-style inputs; a frame at 9.17u re-squared by compose(identity)); with it ≤ 5.35u over 2M draws.
3. Measured: every mint ≤ 6.21u; the round-trip total 20.6 u·lever ≤ 32 (72.6 before). New rows, each said to be red at the old threshold: `a_frame_the_door_admits_at_its_edge_is_stored_within_the_bound`, `a_point_read_through_a_stored_frame_and_placed_back_is_within_the_floor`, `a_stored_frame_measured_again_keeps_its_bits`, the chain and every-mint rows.
4. Re-pins: two `swept_elbow` mesh digests (positions moved ≤ 1.11e-16 m) and 15 STEP points by 1–2 ulps; nothing else moved over the fast set at three ε and 258 slow pin/digest/census rows.
5. The d3 verdict-class re-check grew rather than shrank: at Interval, 92 (1e-9) and 168 (1e-12) decided→refused per 96,672 sections, every one on a decision's own zero (coaxial at exactly ±ε or ±10ε; a plane exactly parallel to the cone's axis). I accepted it as bit-sensitivity at band edges, disclosed, since the earlier d3 run moved the same family the other way.
6. Filed: a STEP round trip re-squares every placement, so a stored frame does not come back bit for bit (94% of draws, on main too).

CLAIMS TO FALSIFY.
- C1. The keep test is sound and idempotent: no stored frame is more than 8u from its rotation in u and v (and w), and measuring a stored frame again keeps its bits, at f64 on every path that mints a frame (squaring mints, compose, to_affine → check_rigid, import's from_axis_and_reference). Try to find a mint path that stores a frame past 8u, or one the idempotence row does not reach.
- C2. The normalized v is right at f64 and changes nothing at Interval that a reader relies on; no Interval/f64 disagreement on which frame is stored.
- C3. The round trip's 20.6 u·lever is the worst over the inputs the door admits, and the new rows are red at the old threshold (plant the old keep and see).
- C4. The re-pins are each forced by this change (re-derive one) and nothing else moved that should have.
- C5. My reading of the d3 moves: every Interval decided→refused move is on a decision's zero. Find one that is not, or a natural body that newly refuses.
- C6. The main merge's resolutions lose nothing from either side.
Point at `docs/prompts/reviewer-style-lane.md` for style.

DELIVERABLE: `review/PR-9031/delta-3.md` on your review branch (`oneround/review-frame-rotation-9d26fa2c`), verdict on the ladder, MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION, with what you executed and what you only read. Then send me the sha by message. No report names a model. Foreground rule: never arm waiters; anything past 600 s goes setsid-detached and is polled.
