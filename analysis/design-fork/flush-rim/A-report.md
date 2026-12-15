## For Ev

**Recommendation: read a side's distance before its sign (likely).** Here a *side* means an edge of the spline wall's parameter rectangle, for example the rim of a lofted cylinder. The change: if a side's distance from the plane face is decided Zero (certified ≤ ε), the side counts as lying on the plane whichever side of the plane it stands on.
- The boundary pass reports it as a `Side` region whenever the side's *cover* holds. The cover is the certified bound on how far any intersection point can lie from the side. Your rule from PR 3862, "a region exactly where the locus is certified within ε", is unchanged.
- Limb 3's *side arm* (the part of the C2 certificate that accepts a stretch of a wall side as the carried branch) holds that stretch without reading the clear test.
- The *clear test* is the check that φ is certified one-signed along the side and the wall moves further away inward, so the exact intersection is empty. It keeps two jobs: it decides sides that are in band but not Zero (ε < distance ≤ Kε), and it excludes empty cells for the completeness sweep.
- With this, a flush rim a few ulps off exact builds at its closed form on both sides of the plane. Between ε and Kε it escalates typed at the join's `EdgeOnPlane` reading, as it does today.

**Premise correction.** The fork is not "the clear test against the band". The kernel answers one question, "does this rim lie on this face?", with two rules:
- The join's `EdgeOnPlane` reads it the D4 way. A margin of 1e-10 is Zero, and Zero glues ([coincidence]).
- The section reads it by sign. A one-signed side is empty, even when it sits 1e-10 off the plane.

That is why the measured outcome flips with the *sign* of a sub-ε offset: below the plane it builds, above it refuses. In PR 3862 that flip was named as a defect, and its fix was cited as a gain.

**Ratified text this changes.**
- C2's side arm: strike "with no piece of it clear" and "and not clear".
- C3's clause "nothing where the strip is clear of the plane": limit it to a side not decided within ε.
- The carry paragraph PR 9303 adds, from its sentence on `CarryRefusal::SideRow` onward.

Where the text came from:
- **Your own approved C3** (PR 3862, "sounds good!") says "a side either lies in the plane (`Side`) … in the band the pass does not pick a side". C3 still says that today, and clear-first contradicts it: picking by sign is picking a side.
- **The clear-first order** was written by an agent in that PR's fix pass. You approved it in passing ("cool"), on an explanation that presented it only as reusing an exclusion proof.
- **PR 4012** applied the same test to the side arm and called it "#3862's rule". Its lane said it would come back to you if the answer turned on how D4 treats a plane 0.4ε off a side. It did not come back; you approved the final text ("this is good!") without that question being put.

**What PR 4012's soundness work actually protected (sure, measured).** All three "phantoms" it refuses are sub-ε: the plane ½ε off the side, a fold of height ½ε, and an overrun up to 0.6ε. Under D4 each is a coincidence: the carrier lies within ε of both surfaces. With distance-first applied in a test-only switch (`PROTO_ZERO_FIRST`, on the PR 9303 commit; nothing pushed or committed), `ssi_limb3_one_arc` gave:
- **Go red:** those 3 fixtures, plus the overrun row and the two loose-hull rows, all of which pin clear-first.
- **Still refuse (8 rows):** the rows that guard against real errors. These are a locus wandering 450ε from the side, a cross slope dipping to a 500ε cover, a carrier joining a fold's two arcs, and a carrier overrunning its arc.
- **Search and at-rest still agree:** the search door would answer the phantom walls with a `Side` region, so the two doors give the same answer.

The soundness that PR 4012's reviews defended was exact-set soundness below ε, which D4 never promises.

**Measured on the PR 9303 commit** (plane `z = 0`, unit-slope wall, default ε):

| bottom row | today | distance first |
|---|---|---|
| flat +1e-10 (the face-below-rim pose) | Clear, no component | Side region, row certifies |
| tilted 0 → +1e-10 | `TubeNotOneArc{Short}` after 20 rungs, 38 s (debug) | certifies, 0.2 s |
| crossing ±0.5e-10 | `Short` | certifies |
| flat +5e-10 | Clear | certifies |
| flat −1e-10 | certifies | certifies |
| flat +3e-9 | Clear | Clear (the join escalates there) |

**Residual, not closed by this (likely).** On a shallow wall, cross slope 0.1:
- the cover reads about 1.4ε, so neither ±1e-10 row is a region under either rule;
- the join still reads the rim as Zero, so above the plane the `JoinDesync` survives.

This is the open D4-placement question: an edge within ε of both surfaces but more than ε from the exact intersection (`d4-placement-carrier-to-locus-within-eps`, P2). Until that is ruled, I recommend a second piece:
- the section records a side it read within the band but did not report as a region;
- a site the section holds on no component, within reach of such a side, refuses typed as an in-band coincidence with that side's margin as its lever, never `JoinDesync`.

Today the section has no way to say "empty, but in band", and the join needs that fact.

**Alternatives.**
- **(B) Keep exact semantics and only type the refusal.** The rim 1e-10 above the face refuses typed instead of `JoinDesync`. Smallest change, but a sub-ε offset still decides build or refuse, against "Zero glues". Easy to reverse. I lean against.
- **(C) The join's verdict owns the coincidence.** An edge the join decided lies on the face rides its own curve, and the section is never asked about it: one reading, no residual. But a branch that leaves the rim partway needs a node there, and the containment fallback in PR 9319 reads `Side` regions separately in any case, so it would keep a second reading anyway. Worth it only if the residual proves common.

**General class.** A trim edge in the interior of a surface's parameter rectangle keeps its exact intersection inside the surface, so the join finds a foot on it. Only a parameter-rectangle side loses it, because the intersection falls off the surface. That is why this rule belongs in the boundary pass, which serves every partner (plane, cylinder, sphere, torus).

**PR 9319 is unaffected (likely).** Its W1′ clearance already clears a `Side` region; with distance-first, far-side rims reach it as `Side` regions too.

Confidence: recommendation likely; provenance sure; measurements sure (SSI level only; the sweep census was not run under the switch).

## For the orchestrator

- **Not measured:** the body-level outcome under distance-first (the brick 1e-10 below the rim, the brick turned 3e-13 rad). It is inferred from the SSI rows above. The build lane should run `spline_subtract_intersect_census`, plus `implicit_chart::a_side_regions_row_certifies_only_where_no_stretch_of_it_clears` and `carry_rows::a_rim_partly_clear_of_the_plane_carries_its_rows_refusal`, which flip by design.
- **The probe:** two env-guarded short-circuits, both in `ssi/boundary.rs`. In `side_region`, the clear test is skipped when `sup <= band.zero()`. In `stretch_by`, it returns `Within(sup)` after the `Beyond` check. A real build should delete the side arm's clear loop and its `Refused`-on-sign path, which become dead, not guard them.
- **Shallow wall on its own side:** the exact branch lies about 1e-9 inside the rim while the join reads the rim as Zero. Whether the site's foot reads on that branch is not measured; it may be a second desync source. It is worth one census row.
- **Brief error:** "Ev's clear-test rule" is agent-framed text that Ev approved in passing; Ev's own words say the opposite ("does not pick a side"). Evidence: the PR 3862 comment thread, commits `7d218ff1f` and `e66fd2f8cf`, and the PR 4012 thread.
- **Cleanup:** worktree and target removed. Build logs are left at /tmp/claude-0/s/865177834966/scratchpad/fork-flush/A/build.log and /tmp/claude-0/s/865177834966/scratchpad/fork-flush/A/build2.log.
