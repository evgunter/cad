# Unit: a stretch's halving asks nothing of a tie its own steps build (main is red)

Row: `work/splice/a-stretchs-halving-stops-on-a-tie-its-own-steps-build-so-the-lanes-halve-differently.md` (P1, E). It is on SPLICE's board, filed by BOXES. SCALAR takes it, because its own PR 9799 put the new readings on this path. Common brief: `briefs/implementer-common.md`. Branch `scalar/a-stretchs-halving-asks-nothing-of-a-tie` from `origin/main` as you find it.

**What is wrong.** Twelve witnesses of `editor-core`'s `the_lanes_record_alike_at_the_nominal_interval` (slow set) are red on main. The row has the list, the site (`geom-brep`'s `curve_face/stretch.rs`, `reach_toward`) and a reading of the cause that was not traced. PR 9799 added `near_surface`, which calls the same `reach_toward`, so every crossing now goes through it.

**What to do.**

1. Reproduce one witness on main, and trace it: which question differs between the lanes, at which probe, with the numbers. The row's cause is a reading. If the trace says otherwise, follow the trace.
2. Repair the source. The row offers one repair: count the halvings by the doublings that made the run, so that no margin is asked where the steps themselves build the tie. The span's end is not a doubling, so say what bounds that run. Look at the doubling loop's own stop (`below(f, 1)`) for the same fault.
3. Look for the same shape elsewhere in `curve_face` and `curve_pair`: a loop whose stop compares two numbers that its own steps make equal. List what you find in the PR body. A second one that parts the lanes is fixed here if it is small, and filed if not.

**What must hold.**

- The twelve witnesses record alike, and `axis_projection` as far as this cause goes. The row says that it differs in other predicates too: say whether they are this cause. `loft_prism` is another row's.
- The stretch still ends within `escalate/4` of where it did. No verdict moves at `f64`: run `geom-brep` and `topo` whole, and say in the body how many decisions moved.
- A cheap row beside the code that is red without the repair: one span and one surface, asked at `f64` and at a point `Interval`, with the same questions asked in the same number. The parity rows are in the slow set and nobody saw them go red, so this one belongs in the fast set.

Letter E: no review lane, I read this one myself. Main is red until it lands, so open the PR as soon as the twelve are green, and do not widen it. Leave the row open: I close it.
