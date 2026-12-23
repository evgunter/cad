# Fix list: PR 9799, from both reviews of `a52814f0f6a`

Both reviews are in: one says approve with fixes, the other not mergeable as it is. They agree that the order of the reading is the ruling's. The reviewers' rows are on `scalar/review-trim-side-p` (`e0ce5f479ef`) and `scalar/review-trim-side-q` (`77df317f9`). Your branch is unfrozen.

## Must land

**1. A trim meeting is the crossing's only if the curve has not left the surface's band between them.**

What is wrong: `Stored::near` gives a run that holds everything it must and may hold more. That is right for step 3, which only skips members. Step 2 reads the same run as if everything in it belonged to the crossing, so a crossing is answered at the curve's *next* crossing, on the trim edge. Two rows show it:
- `a_crossing_is_told_apart_from_the_curves_next_crossing_on_the_trim` (a circle cresting 12, 15 or 19 zero bands over a plane);
- `a_crossing_is_not_read_as_a_meeting_past_a_dip_the_probes_step_over` (a line 2.1 escalations deep in the wall, the probes stepping over the dip).

Stopping the run at one escalation is not the fix. It turns the first row green, and a dip just past the escalation with the probes tuned to it would still be stepped over.

The principle: the meeting at `s` and the crossing at `t` are one meeting only if `s` lies on the crossing's own stretch, the part of the curve about it nowhere decided off the surface.

The means I recommend, because it rests on something already proved:
- `cross` lists every meeting of the span with this surface outside the windows it could not read. So a curve that leaves the surface's band and comes back has another meeting or a window there.
- If no other meeting or window of that answer lies on the side of `s`, up to and including `s`'s own stretch, `s` is the crossing's.
- If one does, look between the two for a point decided off the surface. A search may propose it, since the point is read and not believed. Found: the crossing's part ends there, and `s` beyond it is not the crossing's. Not found: refuse, unresolved at the band.
- The same question is asked of a point the fallback finds.

Check the premise first, on each door `cross` routes to. **Stop and report** if a door can return a curve to the surface's band with neither a meeting nor a window, or if this needs a new type outside `topo` and geom-brep's `curve_face`/`curve_pair`.

Then re-word `near_surface`'s and `Stored::near`'s docs and the README's "is one meeting with the crossing", so each says which direction it promises. The sentence in `Stored::near` that a point outside the run "is farther than the escalation from any feature" is false for a curve that comes back; correct it.

**2. The fallback makes the two-places check too.** At `Interval`, a straight spline within half a zero band of two opposite edges answers the first one; `f64` refuses. Take both reviewers' rows as one. The clean shape is one list of the points that stand on a member, from the pass and from the fallback, and one check over it.

**3. The doc gate.** `geom-core/src/solved.rs:19` links the deleted `Reach::bands`, and `geom-brep/src/curve_face/cross.rs:262` cites it. Fix both, and run `scripts/doc-gate.sh`.

**4. A member's kernel fault is read first.** `trim_side` returns on a meeting before it looks at `located.fault()`.

**5. The words the user reads.** The new refusals reach `CurvedPierceUnsupported`: "touches or crosses a curved face of the other operand away from that face's edges". On a flat face at its rim both halves are false. Give the trim side's refusal words that are true, and carry the pose text (`TWO_MEETINGS_OF_THE_TRIM` and the others) as far as that variant can.

**6. The split parameter `beside` finds.** `polish::pair_held`'s iterate now becomes a stored split parameter, with a zero tangent at a dual. Run `Dual<f64>` through a step 2 answer and a fallback answer.
- If the stored parameter's tangent is the model's, say how, at the site.
- If it is zero where the model's is not, refuse typed at a dual. A body must not hold a silent wrong derivative.
- `spline_face`'s `Meets` arm did this before you. If it is wrong there too, do not fix it here: file it P1 with the measurement.
- `work/scalar/places-held-at-t-re-enter-through-from-computed.md` says of `pair_held` that "none stores it". Correct that.

**7. One contradiction, one standing.** Where the pass finds a point on the boundary and the trim's own reading does not, `spline_face` answers a kernel fault (`reduce.rs:4245`) and `trim_side` a refusal (`MEETING_OFF_THE_TRIM`). Decide which is right from whether the two readings can differ on a sound model, and use it at both.

## Rows

**8. Each guarantee gets a row or goes.** These mutants stay green. For each, add a row that goes red, or delete the branch and say why nothing reaches it:
- the run is the whole span (item 1's rows should catch it: confirm);
- `Stored::near` ignores `over`;
- `boundary_near`'s ball is not widened by the escalation;
- `boundary_near` drops every isolated vertex;
- `near_surface`'s cone arm is removed;
- the vertex-before-edge order in `met` is removed;
- `Hit::End` meetings are taken instead of ignored;
- the fallback's `Place::Inside` check is removed;
- `runs_along` / `RUN_ALONG_THE_TRIM` is removed. Both reviewers think nothing reaches it, since `beside` normally finds a point on the shared run first.

**9.** `beside_the_trim` allows the meeting a whole escalation from the edge. Tighten it to what the reading promises.

**10. The fragments after a split.** #8145's example on the straight cubic splits at the trim meeting, 500 zero bands from the root. One fragment then refuses `Unsettled(Tangency)` when read against the same face. Put that body through the public Boolean, on your head and on main, and report what each gives. PR 9771 changes how an edge's end within the band is read, so measure again once it lands. If your head refuses a body main builds, say so in the PR body and file it.

## The body and the filings

**11.** Name the two moved answers the body leaves out: `a_far_line_crossing_a_plane_at_a_small_tilt...` on its original ±0.5 m face at ε 1e-6 (the PR widened the face to ±40 m), and `a_root_beside_an_arc_end...`, whose pose went from a refusal to `OnVertex`. If the original face's refusal is the ruling's, keep it as a row of its own.

**12.** Correct the last sentence of the `cpair` filing: SCALAR's row no longer waits on it, and the two scalars do not read alike in the band's gap.

**13.** One edge met at 0.5 zero bands and the opposite one in the band's gap reads the first. That stands. Say why at the code: the crossing is one meeting with the edge the curve comes within the band of, and the fragments are read again, so the second edge is theirs to answer.

**14.** `speed_range` is no bound for a rational spline at extreme weights (`geom/src/carrier_speed.rs` says so), and the prefilter now rests on it. Say so at the prefilter and in whichever row holds that caveat, or file one.

**15. Style.** `trim_side` is about 140 lines with four exits that build `Placed`; items 1, 2 and 4 are the moment to split it. The `// bounds: driver — 2026-07-29 (M5 PR 8)` markers are copied onto two functions that do not call `Walk`: state their own reason. Say at `on_member` why a flat face's boundary is read through `curved_boundary_containment` there and through the planar door in `place_meeting`.

**16.** Item 1's class is "a set that may hold too much, used as if it were exact". Look at every other reader of `Stretch::reach`, `Stretch::within` or a window that credits what it finds there to the meeting it started from, `walk_joined` first. Report what you find. `walk_joined` is SPLICE's, so file there and do not edit it.

## Not yours

`every_withdrawn_tolerance_stays_withdrawn` is main's red, with a row under `work/green/`. Change nothing for it.

## Verify, then report

- Merge main once, after your last code change. PR 9771 touches `curve_face` and may land first.
- Verify locally and do not wait for hosted CI: fmt, clippy, `scripts/run-gates.sh`, the doc gate, the fast sets of the crates you touch at ε 1e-9, 1e-6 and 1e-12, the slow tests in files you edit, and the dependents the change can reach. List in the PR body what ran and on which head.
- Your four measurements (the refusal zone, the wall time against main in release, the 1 km oracle, the tour) are owed on the fixed head. Item 1 can only make a crossing read at its own point more often, so say whether the numbers you already have still stand before you run them again.
- Report in chat, at most 80 lines: each item, what changed, what you ran. The PR stays a draft. Do not merge.
