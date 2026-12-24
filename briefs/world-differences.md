# The world-difference charges go

You are the implementer. **Read first, in full:** `CLAUDE.md`, `docs/prompts/implementer-discipline.md`, `docs/prompts/ci-and-merging.md`. They bind you, and this brief has only what is particular to the unit. No commit carries a Co-Authored-By trailer, and no report names a model.

**The unit:** `work/oneround/world-difference-chains-exceed-the-admission-floor-at-the-diagonal.md`. Its section "Answered, 2026-12-24" is on `oneround/orchestrator` until the next tracker merge, so read the file there. Branch `oneround/world-differences`, from the newest `origin/main`.

## The setting

At `f64` nothing holds, combines or decides a rounding bound (Ev, PR 8299). What accounts for rounding instead is one admission rule: a run is admitted only where ε leaves room for `ADMISSION_FLOOR = 32·u·D`, D the session box's diagonal, and a carrier only where its stored extent keeps its readings inside that room (`crates/geom-core/README.md`, "Float rounding": the admission rule, "Stored lengths", "No site holds a rounding bound", "Re-posing"). PR 9580 put that rule on main today.

Ten decision sites kept main's own charge because the older, smaller floor did not cover their chains. The row tables them with their worst cases. The new floor covers all but perhaps two.

## What to build

1. **Check the table against the tree first.** Lines have moved, and PR 10634 rewrote part of the torus arm this morning. A site that is gone, or is already charged nothing, is one line in your report.
2. **For each family, the test the README asks for**: the same generic formula read at `Interval` on inputs a diagonal apart, radii at the stored-extent bound included, the `f64` value held within the floor of both ends of the enclosure. PR 9580 has the pattern; use its helpers and add no second one.
3. **Where the test shows the chain to fit, the charge goes**, with every helper, parameter and doc sentence that existed for it alone, and its row in `scripts/gates/bare-rounding-sites.tsv`. A site that then decides at the band alone is the end state. Do not move a charge anywhere, and add no door to `running`.
4. **Where it does not fit**, the site is outside the rule: keep its charge, file a row that says what re-posing it needs, and tell me. The two in `topo::solid_contain` (the quartic's root slack, and `reach_margin`'s `+ rounding_charge(1)`) are the likely ones, since the table's bound for them is only a lower one. `Window::along_b`'s skew term is the eleventh, read the same way.
5. **The coaxial tube's second obligation:** its margin is `inf` or NaN past the range, and only the overflowing charge refuses it today. It refuses through its size read, and `the_audits_open_sites_refuse_past_the_range` stays green for that reason.
6. The row's demonstrated pose, `sphere_gap_reads_no_wrong_side_at_a_band_below_the_least_eps`, runs under a band that is not admitted any more. Say what it should hold now.

## What to watch

- **An answer that moves.** Dropping a charge narrows what escalates, so refusals become answers. Compare main and your head on a battery of poses for each family (exact oracle, in-box, a few ε about each threshold, at 1e-9, 1e-6 and `test_utils::least_eps()`). An answer on the wrong side of the band at an admitted ε is a defect. A body that main builds and yours refuses comes to me before it lands.
- **Neighbours.** PR 9031 (`oneround/frame-rotation`) and PR 9599 wait to land and touch `curve_face`, `curve_pair::pose` and `solid_contain`; PR 9607 touches `pair_section`. Build on main, and expect a textual merge. If one of them removes what your site rests on, tell me.
- **Consumers.** List who reads each changed answer, and run their fast sets before you freeze.

## Done

Rows at the three ε, the fast sets of geom-brep, topo and profile at the default ε, the slow tests of the families you touch, the gates with `GATE_BASE=origin/main` and `python3 scripts/check-gate-features.py --members`, clippy as `ci-and-merging.md` has it. Do not build slow runs with `--all-features`. Then freeze, push, and send me the head, the table (site, fits or not, worst measured share of the floor, what went), what moved, and a draft PR body. One reviewer reads it before it lands. Open no PR before I ask.

Push as you go, end your turn when you wait, and send a question as soon as you have one.

**A second unit follows in the same doors, by you:** the conic doors' root slacks (`work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md`, from "Re-scoped" on). Do not start it, but do not build against it either.
