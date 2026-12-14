# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).** A crossing a search found leaves `OnSurface::meet` as a point *with its reach*: the length in metres within which the door proved the model's crossing lies. The region path then decides every question about where the crossing stands along a leg with that reach as an allowance of the margin. That covers ahead of the start, short of the end, and before or after another crossing. The point-in-solid ray already works this way: it carries each crossing with a slack and orders crossings as spans. Where the allowance leaves the answer open, the path gives no verdict, the refusal names the edge, and the walk tries its next path.

**Terms.**
- *Leg*: one line or circle of a region path, from its start to an optional end. A corner is a *closed* end and a cone's apex an *open* one.
- *Candidate*: the one number the search proposes for a crossing.
- *Enclosure*: what the search proved holds the model's crossing. At `f64` it is two adjacent scalars (steep) or a band bracket about `2Kε ÷ sine` long (shallow). At `Interval` it is a few ulps.
- *Reach*: the edge's length over the enclosure (`Along`'s `arc`, which exists today).
- *Landing*: a kept crossing as `region.rs` receives it. Today that is a bare point.

**Premise check: three corrections to the question as asked.**

1. *The flaw is the type at the crate boundary, not the leg's reader.* `CoMeeting::point` and `Landing` hand `region.rs` the candidate's point with the enclosure dropped. The "value channel" removes a tangent (DL5.3). It does not make the point the crossing's, and DL5.2 asks for that. So every reader after that boundary reads the candidate alone by construction: the leg's start, its end, `off_leg`, the order in `Crossings`, and the heading and face side of the closest hit. PR 9176 fixed one such reader, this issue is the next, and `departure` is filed as a third. Fixing them one at a time is the patch. The fix is that a searched crossing's point cannot be had without its reach. (sure)

2. *"Read at every scalar the place holds" is the wrong tool for a reader that stores nothing.* `Place::decide_each` lists the scalars a crossing could be *stored* at. A region path stores none. It asks where the model's crossing is, and that is somewhere in the real bracket. Two limits follow:
   - a few scalars cover only the steep `f64` case, so every shallow crossing and every `Interval` crossing is a "stretch" and is refused outright;
   - the order of two crossings is pairwise and needs a product of readings.
   
   A reach has neither limit. It is one number, it means the same at all three scalars, and two reaches add (`Along::with` exists for this). DL5.2 names it: the reader "carries the check's bound as an allowance". (likely)

3. *The leg's start is not protected by the boundary pre-pass.* The pre-pass puts the query more than the band from the edge, measured across it. A shallow crossing's reach along the leg is that same distance divided by the sine. So a crossing just ahead of the start can have its candidate behind it. The start takes the same rule as the end. (likely; argued, not measured)

**No ratified text changes.** DL5.2 already allows a reader either route and says to refuse where neither decides.

**The final state I recommend.**
- **Layer.** `geom-brep` owns the enclosure and states it: `CoMeeting` holds the point and its reach together. The reach is zero for a crossing in closed form or at an edge's own end. `topo` owns the leg, its ends and the fold over all edges, and it asks and answers every "where along the leg" question. `meet` cannot answer them, because the order of two crossings spans two edges and `meet` sees one. Once the reach is in `topo` for the order, the end is the same decision and belongs to the same owner.
- **Place along a leg** is a span: the candidate's place plus or minus the reach, scaled by the course's own bound on how far a place moves per metre of point. That bound is 1 along a line; a circle states its own.
- **Short of the end / ahead of the start**: decided only where the whole span is. `Leg::place` then answers one of three things: on the leg (with its span), off the leg, or not read.
- **Order**: `Crossings::push_span` already takes a span, and `first_count_as` already orders by spans. `closest`, the fold the region uses, ignores them. It should certify the closest by spans, and then `Crossings::push` with a bare point is no longer what a searched crossing can reach.
- **Long enclosure (shallow).** The place is known to plus or minus the reach, about `2·10⁻⁵` m at a sine of `10⁻³` in PR 9176's rows. A leg end or another crossing inside that distance leaves the path unread. Farther away, it is decided. This is the same trade the shallow bracket already makes at trim edges.
- **Straddling an end.** The crossing may be on either side, so the path reads nothing there. This holds at a closed and at an open end.
- **Not decided.** The path is set aside under the refusal PR 9176 added for the same fact: the crossing's enclosure does not decide this path (`CrossingUnread`, naming loop and edge). The walk goes on to its other paths, and the refusal surfaces only if none settles. It must not be a silent graze, because an exhausted walk would then tell the user to move the point when the cause is one spline edge. (likely)
- **Leaves possible:** the closest hit's heading and face side are still read at the candidate's point. I believe the door's proof that the residual has one slope sign across the bracket already fixes that sign, but the code does not read it from there. (unsure)
- **Reversible:** yes. The reach is one field, and the span fold exists.

**Worked example (the measured case).** The candidate's place is `0.5`. The closed end is `1.2·10⁻⁷` past it. The reach is `2.4·10⁻⁷`. The span `0.5 ± 2.4·10⁻⁷` holds the end, so the path is not read and the next aimed path is tried. Today it answers "short of the end" on the candidate alone. With the end `1·10⁻⁶` past the candidate, the span is short of it and the path reads as now.

**The alternative, and why I do not lean to it.** Hand the `Place` on to `topo` and read each leg question at every scalar (`decide_each`), with a product for the order.
- It is exact for steep `f64`, where the span is at most twice as wide. That difference is `10⁻¹⁶` m on ordinary parts.
- It keeps a second mechanism beside the reach.
- It refuses every shallow and every `Interval` crossing, however far from an end.
- It lets a proposal's number out of `geom-brep`, which `keep` is written to prevent.

A third shape passes the leg's end into `meet` as a closure. It cannot answer the order at all.

**What follows from the same decision (likely).** The section side that PR 9176 reads at every scalar is the same question in a third direction. Read on the reach, with the section's distance to its bound as the margin, it would stop refusing every `Interval` and every shallow crossing (the filed P2 row). `decide_each` then remains for readers that store, where the scalars are the question.

## For the orchestrator

**Checked at the checkout (`7a3fd5cdae8`), by reading. No probe was run and nothing was built.**
- `region.rs`: `landings`, `offer`, `Leg::place`, `Leg::short_of_end`, `Places::place`, `side_at_closest_as`.
- `ray_walk.rs`: `Crossings::{push, push_span, closest, first_count_as}`, and `RayFault`.
- `on_surface.rs`: `meet`, `keep`, `CoMeeting`.
- `cross.rs`: `Along`, `Along::decide_every`, `Along::metres`, `Place::{point, value, decide, decide_each}`, `Each::shared`, `clear_of_ends`.
- `geom-core/src/solved.rs`: `Reach`, `decide_reaching`.
- `solid_contain.rs`: `spline_crossings`, `ray_crossings`.
- `gh` worked for PR bodies 9176 and 9181. I did not read 9147's body; what I say of the steep and shallow brackets is from 9181's and 9176's.

**Precedents the recommendation rests on.**
- `solid_contain.rs` `spline_crossings` hands each searched crossing on as `(candidate, half its bracket)`, and `ray_crossings` offers it by `push_span`. That is the same reader in 3-D.
- `cross.rs` `clear_of_ends` / `every_candidates` decide a searched root inside or past the *edge's* span ends by `Along::decide_every`, and refuse `PlaceWhy::Reach` otherwise. The leg's end is the same question on the pair's other curve. Today it is answered in another crate by another mechanism, on the candidate.

**Mechanics I assumed and did not check.**
- `decide_reaching` takes a length that is never negative. A leg's advance is signed, so the leg needs the signed analogue: the sign shared by `m − r` and `m + r`, and otherwise the straddle. I did not look for an existing one. `cover.rs` has an `allowance.metres()` that may be it.
- `Along::metres` is bounded `T: Bounds`, and `region.rs` is generic over `ScalarLanes`. The reach should cross as the margin's `f64` allowance (DL5.2 table, row 1; a DL5.1 read that is only compared), taken on the value channel. I did not check the bound resolves at a dual.
- A round leg's place wraps at the start (`arc` in `[0, 2π·radius)`). A span that straddles the start must read "not read" and must not become two far-apart places. The course's per-metre bound for a circle near its axis is not 1. I did not work it out.
- Whether `Blocked(CrossingUnread)` or `InBand` is the right `RayFault` for a reach straddle. A shallow bracket narrows with ε, which `RayFault`'s doc sorts as `InBand`. A steep two-scalar one does not, which it sorts as `Blocked`. I chose one spelling, PR 9176's, for one fact. A margin-with-allowance decision would return an `Indeterminate` straddle as `decide_reaching` does, and `short_of_end` maps that to `InBand` with no new code. Either keeps evidence and tries other paths. Worth one sentence in the PR to Ev if lanes differ.

**Errors or gaps in the brief.**
- "A ruling with no end has only its start, which the boundary pre-pass is argued to protect": see premise 3. By the brief's own numbers a shallow bracket is `2Kε ÷ sine` along, against a pre-pass clearance of the band across. I did not build a fixture.
- The brief lists the downstream readers as place, end, `off_leg` and order. The `Hit` (`heading(y)`, `outward_value(y) × traversal_value(t)`) is a fifth read of the candidate. It feeds the verdict's sine.
- Under PR 9176 only steep `f64` crossings (and a dual's) reach `offer` kept. Stretches are blocked at the section side first. So the alternative above is enough for what is reachable today, and the recommendation matters most once the section side reads by reach.

**Defects off the question (by inspection, not filed: this lane is read-only).**
1. `landings`, the `Read::EdgeOverLeg` / `MeetFault::Escalated` window arm, reads a window at its middle (`edge.at(mid_param(w.window))`) for `off_leg(..) || !on_leg(..)`. That is one point standing for a stretch of the edge, the same class. Belongs in `work/scalar/` beside the kept-crossing row.
2. `solid_contain.rs` `spline_crossings` charges "half its bracket" about the candidate. `Proposal`'s doc says an `f64` candidate is "an end, or the middle" of its bracket. About an end, candidate ± half does not hold the bracket. Whether the line × spline-chart door (`line_patch::Advance`) ever proposes an end, I did not check. If it can, the span should be the bracket's own ends, or the candidate ± the whole of it.
3. `Crossings::closest` ignores `spans`, which its own field doc describes as each crossing's extent. `region.rs` is its only non-test caller and pushes points, so nothing is wrong today. It becomes load-bearing under the recommendation.
4. `Place::point()` and `Place::value()` are public and bare. PR 9176's sweep names its own blind spot as readers that take these and decide later. Returning the pair (value and reach) would turn that sweep into a type query. Non-test callers found: `on_surface.rs` `keep`, `carrier_distance.rs` (near `OnSpan::Inside => (m.place.value(), m.place.value())`), `plane_crossing.rs`, `spiric_plane.rs`, `conic_oracle.rs`, `splitting/classify.rs`. I did not classify which of them decide.
