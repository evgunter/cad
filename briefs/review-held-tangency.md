# Review: PR 8476 (`heldrecords/held-tangency`), frozen head `2ca5ebca3`, base `main` — single FULL review

Read first:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md` IN FULL.
- The lane's brief, `briefs/held-tangency.md` on `origin/heldrecords/briefs`.
- The row `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`, including its new dated section.
- `crates/topo/README.md`, tier 3 / 3′ ("the census confirms every record"; "reads each record where it lies").
- `crates/topo/src/census/confirm_only.rs` and `census/point.rs`.

Review `git diff origin/main...2ca5ebca3` and the PR body.

**What it claims:**
1. **At-rest reach.** `tangent_pair_at_rest` reads a face pair's carriers across both faces first. Where that reads no line, it retries across the ball of the two covers' meet (`Cover::meet`), and keeps the retry only if it decides. The TRUE record over editor-core's 298-long merged face now confirms (Tier3Prime in every order). The lane took this, "a certifier whose set holds it", as settled by ratified text, not as a fork. **Judge that.** Does the README's "reads each record where it lies" admit reading over the meet's ball? Or does it ask for the extent the op decided at (`[ev]` PR 4951: "read where it is minted and carried by lineage")?
2. A plane across a cylinder's axis (`Crossed::Tilted`) → `ContactContradicted { NotTangent { apart: false } }`.
3. Skew cylinders → a point-touch lane, `census::point::skew_cylinders`: the touch on the common perpendicular at r1+r2, with κ_rel ≥ sin²φ/(r1+r2), and the point in both faces. Otherwise the record is stale.
4. An edge lying on a face's carrier is stale where it is apart from every boundary edge and a point of it is placed Out. Otherwise it stays NoLane, with the reason at the site.

**Claims to falsify:**
1. **Soundness of each new verdict.** Build poses where each lane might be wrong:
   - a TRUE tangency read stale or contradicted (skew cylinders exactly tangent at the band's edge, near-parallel axes as φ→0, a touch point on a face's trim boundary, a cylinder face that is a partial arc not holding the perpendicular's foot);
   - a FALSE record confirmed (the meet's ball holding a line the faces themselves do not; covers that meet only at a corner).
   Check the curvature inequality's direction and its limit at φ=0, and that `Tilted` is read definitely nonzero, never on a sample.
2. **The retry order.** "Keep the retry only if it decides" must not let an escalation on the first read be masked by a decision on the wider ball. Is a wider-ball decision ever reached where the first read was InBand rather than no line? Compare f64 and Interval on `revolves_on_one_axis` and on your own near-band poses (the lane fixed one such regression in `m10_di_dual_corpus`).
3. **Glue unchanged.** `tangent_line` takes the reach and the glue door passes None. Confirm no Boolean verdict moved.
4. **What stays held.** Is every remaining `NoLane` / `Bar::Tier3`-on-a-held-record site given a true reason? Is any of them reachable by a production door (not only `Built::recording`)? Name any that is.
5. **Pins can fail.** Revert each lane (Tilted, skew, lies-in-face, common reach) one at a time, and see its rows go red.
6. **Evidence:** built→refused and refused→built over topo, editor-core and sweep (ci profile) against the merge base. Note that the lane's base is 1fbb4577f; take the PR's real merge base. Run the 1e-12 row for the touched sweep and editor-core files, which the lane did not run.

Own `CARGO_TARGET_DIR` outside the checkout. Foreground rule: never end your turn with background work running; poll in the foreground; launch anything over 600 s `setsid`-detached. Probe commits go to `heldrecords/review-held-tangency-<6 hex>`, never to the PR branch. No experiment row; no model names (commit trailers included); no email or personal identifier anywhere.

Report ≤150 lines, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. The report gives:
- a verdict: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- each claim, including a ruling on the fork question in claim 1;
- findings as MAJOR/MINOR/NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section with sure/likely/unsure, naming the questions exercised;
- the probe rows.
