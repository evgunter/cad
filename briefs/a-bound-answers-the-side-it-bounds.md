# Unit: a bound answers only the side that it bounds

Row (P1): `work/scalar/an-upper-bound-past-the-band-is-told-as-a-definite-refusal.md`. Design: `briefs/fork-bound/decision.md`, points 1 and 2, and the callers' lists in `round-3-A.md`, `round-3-C.md` (E4, each with its addendum) and `round-4-*.md` (F3) beside it. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-bound-answers-the-side-it-bounds` from `origin/main`. Letter M, tier SINGLE.

**First, the red row.** Check 4 at `Sym<Interval>` on a pair that is one shape translated over a box: at `w = 1e-2` it answers `ResidualExceeded`, though every member certifies (`round-2-A.md`, D1's table, has the fixture). Then the same through the drive (`crates/editor-core/src/drive.rs`, `classify_replay`): does that leaf end as `FlipCrossing`, with no split? Nobody has run it. If no document reaches it, say what stops it, and keep the certificate's row.

**Then the doors**, as the decision page states them, and `Margin::bound` and `bound_of` gone. Every caller is visited (about 14 outside tests, `git grep -nE "Margin(::<[^>]*>)?::bound(_of)?\("`), and `envelope_verdict`, which spells its bound `Margin::of`. For each, say in the PR body which end or ends it holds, what it could answer before, what it answers now, and **who reads the answer**. The designers' lists were made by reading and disagree in places: check each. Look above all for:

- a caller that takes "not positive" of a lower bound as a definite refusal (`hull_sector`, `Positivity::positive_bound`, `read_loop_tube`);
- a caller that re-words the refusal well and leaves the wrong sign on the record (`edge_nurbs::upper_bound`), and one that then adds a straddle by hand (`net_bound_refusal`): the door does both now;
- a caller that asks one bound and then the other (`closure.rs`'s junction, `face_extent`): one decision over both ends;
- limb 1's floor, whose `Zero` is a true answer to its own question.

**`x.less(sup)` is one-sided in the same way.** Not in this unit: list its callers with a one-line reading of each, and file them as a row.

## What may move

- **At `f64`, a passing decision: nothing**, neither the answer nor the record. The verdict vector and the goldens hold.
- **A refusal** that was definite on a bound alone becomes undecided. That is the unit. Count them in the suites, and look at each: a refusal that a *measured* residual shows (check 3's samples) stays definite.
- **Over a box**, such a leaf splits where it ended. Say what that costs on the drives' suites, and whether a drive that used to end in a few leaves now runs to its budget: that one is a stop, tell me first.
- A body that certified and now does not is a stop: tell me first.

The page: DL5.2's first row takes the sentence on the side a bound answers. `docs/predicate-dimension-audit.md`'s rows follow the predicates that you touch.

## Other lanes

The unit `held-is-arithmetic-over-a-bound` (branch of that name) writes in `predicate.rs` at the same time: it adds a type, and you change `Term` and the doors of a bare bound. Whoever is second merges. PRs 10833 and 10877 have just changed how a stop is told in `geom-brep` and `topo`; start from a main that has the first. PR 10817 rewrites `spline_trim/loops.rs` and `spline_trim.rs`: take `loops.rs`'s one caller last.
