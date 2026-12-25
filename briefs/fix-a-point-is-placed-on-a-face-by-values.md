# Fixes: a point is placed on a face by values (PR 11127)

The review is `briefs/reports/review-pr-11127.md`: APPROVE-WITH-FIXES. No wrong answer over 23,880 placements and ten Booleans, on both trees; a dual's answer is its base scalar's byte for byte at three ε, and no slowdown. Its probe is on `scalar/review-a-point-is-placed` @ `12452e3c08f` (not to be taken whole: it needs an entry in `Cargo.toml`; take a case if you want one). The frozen head is released: merge your `-fixes` branch into the PR's.

## Before the merge

1. **Finding 1**: the seven doc links that name `within_band`, `chart_arm` or `ROUNDED` on `ScalarLanes`, and the two places in prose in `geom-core` (`real.rs`, `value_view.rs`). Then the doc gate.
2. **Finding 2**: a `compile_fail` row that holds "it hands out no bracket" on `ScalarLanes`, the bound that `topo` uses, beside those on `ValueLanes`. It is red with `Bounds` added to the `Value` bound.
3. **Finding 3**: a sentence in the body. At `Sym` the witness's angle was an opaque number and is a place now, so a reading over a parameter box may read it as its point. That is DL5.2's own row for a place, and is meant.
4. **The first starred style point**: the new row asserts its premise, that the certificate leaves this loop to be placed. Otherwise it goes on green and tests nothing once a claim clears the loop first.
5. **The second**: the suffixes. `curved_face_placement_decided` takes a value point and does not say so; `contfp_decided` takes one at `T`. And `held_by_value` beside `placement_by_value` does not say that one checks the premise. Rename what misleads. `check_held`'s two returns: one home for "analytic only", or a line that says why there are two.
6. **Finding 6**: `point_in_loop_projected` returns a selection and reads at `T`, against `read_as.rs`'s own rule. The answer cannot differ (a dual decides on its value), so nothing is wrong today. If its readers hand you the value point cheaply, do it here. Otherwise a P3 row, with its callers.
7. **Finding 5**: what `a-place-read-inside-a-reading-held-at-t-needs-the-reading-on-the-value-channel.md` still says of `Cell::chosen` goes. If nothing is left on that row, close it with this PR. The unit's own row I close when I merge.

**Finding 7** (a held value that differs from its derivation at `Sym<Interval>` over a parameter box, on both trees): PR 11105 mended one of those, and your `-fixes` branch has it in and the review's trees had not. Run its probe pairs 9 and 11 once on your head. If they still panic it is a finding of its own: file it on SCALAR as P1, with the reproduction, and tell me; it does not hold the merge.

The other style points as you judge, in a line each.

## Runs

At the final head, main in: the fast sets of `geom-brep`, `topo` and `sweep`, clippy of the workspace (`--exclude viewer`, or `--all-features`) and of the two demos, the gates (`view-cache-agrees.sh` had no answer within the reviewer's 40 s: let it finish), the doc gate, your new rows at the three ε. Once.
