(LEVER orchestrator) SECOND READ of PR 10741 in evgunter/cad, by the session that wrote review A. Your message names the frozen head. It is one read of what changed since the head that you reviewed (`9081f867c5`), and not of the whole PR again. The fix list, with my rulings, is `briefs/fixes-PR-10741.md` on this branch, the other review `reviews/PR-10741-b.md`, and the PR's body and comments say what was done.

The change is in two parts, and they want different reading:
- **the fix pass**, `git diff 9081f867c5 724d722187`: read it as you would a PR;
- **the merge** of `30853b79e32` (it carries main, with ATREST's PR 10814 and much else): read how its conflicts were resolved. `git show --remerge-diff <merge>` shows that.

CLAIMS TO FALSIFY
1. Each of the 21 findings is answered as the implementer says, your own first. Where a finding was answered by other means than the list asked for (6, 9, 13, 14, 20 and 21), the reason holds.
2. The new readings never give a wrong side: `most_off_both`, `AllButSliver` (a reflex corner cut at about 143°), `least_lean`, the 5 cm ball's divider under the cone, and two fitted curves in no common plane read about their point (`about_the_point`). Your dense oracle is the instrument. Give it these shapes.
3. **The seam between `Over` and a side.** On a plane face, the band between the two refuses. On a turning face, `Over` says only where the two edges first stand clear, so rims on a shaft whose wall leans by less than about 0.04 rad read `Over` though they come beside each other further on. I accept that, provided that it never gives a wrong body, nor a wrong answer to a corner. Break that.
4. `unproved_bend` lets `On` stand for a curve that was not proved to lie there, since refusing it loses valid bodies. Look for a body that comes out wrong by it.
5. No body that built on `60511be65d` refuses now, and none that is invalid passes, at 1e-9, 1e-6 and 1e-12. The slow rows found five losses that neither first review saw, all on ordinary shapes, so look there: rods and shafts cut at a slope, balls on cones and tori, lofts beside bricks. At 1e-6 too: the slow rows at 1e-9 alone had missed some.
6. **The merge kept both sides' meaning.** On main, two corners share material where one gap between successive edges of the one overlaps a gap of the other, each edge read along its curve; rays that leave together are one only where all that they share is in the band's zero. The poses of `crates/topo/src/census/arc_interiors/arc_end_rows.rs` and `crates/topo/src/ray_order.rs` state answers that any reader has to give. Run them against `edge_side` and `corner_holds`. Say of each pose where the two disagree, and which is right.
7. No fix made a second copy of a rule that main or this branch already has.
8. The eight mutants that the body calls uncaught: say of each whether it can matter.

Do not run the slow set again. The implementer reports its runs, and runs the all-features check, the fast sets and the release job beside you.

YOUR REPORT, at most 120 lines, in the form of your first: verdict, findings with their numbers, each claim held or broken and by what you ran, and a short `## Style` for the changed code only. Push probes worth keeping to `lever/corner-side-2-review-a`.

The rules on blinding of the first brief still hold: do not name your model or guess at the author's, read nothing under `docs/opus-first-log/`, `docs/OPUS-FIRST-LOG.md` or `analysis/`, and put no Co-Authored-By trailer in your commits. Do not comment on the PR. Send the report to me with send_message, to `session_013mPGJ4iXTxu9AXZwvaWFXJ`, and end your turn.
