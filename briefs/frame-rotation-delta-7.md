# PR 9031, delta read 7

Read what the fix pass did with your delta read 6, on `951a206348` (`oneround/frame-rotation-wip2`; the PR's own branch gets the same head). The lane's list is `briefs/frame-rotation-fix-6.md`.

**Read:** the lane's own commits since `df09918427`, and what the merge of main `951a206348` decided (`git show --remerge-diff 951a206348`, less what is only main's text). Not the whole unit again.

**Claims to falsify:**

1. No held axis panics, at any length a caller can hand over, `f64` and `Interval`; and every repair ends in the one squaring that passes the keep (9u). Your `ring_path::parallel` axis and `m.turn(d)` have rows that red with the last squaring dropped.
2. An axis that passes the keep is stored bit for bit. One that does not is read over its length, and no caller goes on reading its own copy where the frame's `w` differs from it. The lane lists ten production callers, two of them changed.
3. geom-brep's `within_band` census at 3 km moved because the new answer is right.
4. `relabelled`'s assertion, the walk row and the roster line are each what the list asks.
5. The merge kept both sides' rules in `rigid_motion.rs`, `pcurve_cache/mutants.rs`, geom-brep's README and `band_open_mixed_chain_shapes.rs`.

**Also** `docs/prompts/reviewer-style-lane.md`, on the same delta.

**Runs:** probes and mutants as you need. The lane runs the suites, so do not repeat them.

**Report:** `review/PR-9031/delta-7.md` on your review branch: the ladder verdict, MAJOR / MINOR / NOTE each DEMONSTRATED or BY-INSPECTION, then Style. Do not name your model, and put no co-author trailer in your commits. Send me the head and the counts, and end the turn.
