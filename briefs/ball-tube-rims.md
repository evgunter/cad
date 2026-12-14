# Lane: ball-tube-rims — ball less an inside tube builds its two or three solids touching along the rims (one P1 row)

Read first:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md`;
- `briefs/common.md`;
- `crates/topo/README.md` tier 3 and tier 3′;
- `[topology.conventions]` in `docs/DESIGN.md`, Ev's PR 5967 ruling on solids that touch.

The row: `work/heldrecords/a-ball-less-a-tube-touching-it-from-inside-refuses-parts-touch-or-pocket-at-its-rims.md` (P1, M). Also read its refs:
- `work/inside/a-tube-touching-a-ball-from-inside-along-its-rim-refuses-the-extent-scan.md` (parked on this row);
- `work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`;
- `work/parting/the-boolean-parting-refuses-its-rarer-configurations.md`.

**The answer is ratified.** `ball ∖ tube` with one or both rims on the sphere is two or three solids touching along the rims. It holds one edge–edge record per rim arc, at the ball's volume less the tube's. This is not a design question.

The row's "first question" is a code question: does the parting's `EdgeInFaceGap::PartsTouch` refusal (`crates/topo/src/boolean/slit.rs`) need the census's curved-seat reading (a surface contact), or are the rims' edge–edge records, which the parting already writes, enough (a curve contact)?
- Answer it from the code and the census's tier 3′ reading, and say which in the PR body.
- If the honest answer is that the census must first read curved faces of two pieces touching at a curve, stop. Report to me before building that reader.

**Task**:
1. **PartsTouch.** Build the division where the rims split the sphere face between pieces that touch only along the rims. The touch is recorded as the arcs' edge–edge records.
   - Covers the five PartsTouch poses: both rims at a = 1 and 0.7, one rim upright at a = 1 and 0.7, one rim tilted at a = 1.
   - Refuse typed wherever the pieces touch anything but along the rims. Don't widen the gap's acceptance past what the records cover.
2. **Pocket.** On the thinner tube tilted (one rim, a = 0.7), both ends of an edge lie on one hole of the face.
   - Nest it if that is a direct consequence of the same reading.
   - Otherwise leave it refusing and say why. Its P2 row is the parting's rarer-configurations row: add a dated note there.
3. **Pins.** Move `a_tube_touching_the_ball_from_inside_builds_every_op_but_the_ball_less_the_tube` (`crates/sweep/tests/a_tube_ending_on_a_ball.rs`) from the refusals to the answer, pose by pose, at every ε. Pin:
   - the solid count (2 or 3);
   - the edge–edge records;
   - tiers 1, 3 and 3′;
   - the volume against the closed form the test already computes (`ball_volume`, `cap_volume`).

   Show each pin goes red with the fix reverted. Rename the test once it no longer excepts the ball less the tube.

**Measure.** Run a hosted `probe.yml` per-test diff, base main vs head, over topo / sweep / editor-core at ε default, 1e-6 and 1e-12, with the slow set on. Split sweep if it hits the 180-minute cap.
- Explain every moved verdict.
- built→refused must be none, or each one explained as more honest and pinned.
- refused→built must each be shown valid, with tier 3′ and a volume or oracle.

Branch: `heldrecords/ball-tube-rims` off main.

Open a non-draft PR. Its body holds the clause citation, the answer to the first question, what changed, and the measurement table.

The state-sync is the last commit:
- close the row, and the parked INSIDE row if it is now answered (a dated note in each), or leave them open with a dated note;
- append a line to `work/heldrecords/log.md`.

Wait for `gate ok` to go green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop.

Review tier: a single FULL review (Fable). The reason: it changes what the parting builds.

Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.

Scratch refs go to `heldrecords/ball-tube-rims-{base,measure}-*`.

No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Live lanes:
- `heldrecords/glued-meet` (PR 8724) touches the glue door's tangency table (`contact_verify`, `GluedPairs::build`).
- `heldrecords/census-log` (PR 8751) touches `census.rs`/`census/curved.rs` (`meet_unlogged`, `interior_meeting`) and `k_stats`.

If you touch the same functions, merge main often and say so in your report.
