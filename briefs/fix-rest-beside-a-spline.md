# Fix pass: an edge beside a spline face is read hull against hull (PR 10176)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then its two reviews on the branch `analysis/reviewer-compare/embed-1222`: `analysis/reviewer-compare/embed/PR-10176/A.md` and `B.md`. Read no other file there. Their probes: `embed/rest-beside-a-spline-review-c4e135` (A's) and `-e0edc5` (B's). The author's scratch tree with the rest ask wired: `embed/rest-beside-a-spline-scratch` at `eea943a94a` (its `SCRATCH.md`; switches `HULL_OFF`, `BEND_OFF`, `ALONG_OFF`).

**Your branch is the PR's, `embed/rest-beside-a-spline`**, at `3db7cf562b`. You are its only writer. PRs 10051 and 9999, which it was stacked on, are on main: **merge `origin/main` first**. PR 10102 (one closed form for the distance to a surface of revolution) lands today and edits `part_distance.rs` too: merge main once more at the end.

**Both reviews find the certified half sound**: each hull holds its content, any direction reads from below, no wrong Clear in about 75,000 cases. **Both find the choice of the cut at fault**, from two sides: A's M1 and B's M1.

**The main item: which bend is cut** (`bend_in_the_way`, `cut_of`).
- It takes the greatest bend whichever way it bends. Only what bends along the gap keeps two hulls from being told apart. An arc in the face's own tangent plane is halved to the budget for a bend that costs the gap nothing, and readings that main decides in 7 to 44 cuts become undecided: a regression. A's table shows that with no bend cut the hull reading clears the same shapes in 2 to 5.
- So read each bend along the direction in which the two are to be parted. What that direction is where the hulls still meet is yours to work out: say what you chose and why. It only chooses a cut, so it needs no certificate.
- **The bar**: every shape of A's table and of its rest-shaped family that A's `[100]` clears is cleared, at the three eps, at rest and turned; the rulings and arcs beside a cylinder at 9 and 11 eps still clear (the rule earns its place there); B's arcs beside a quarter cylinder cost no more than their parent where they refuse, and refuse in the same kind, or you say why the budget is right. The author's 77 readings keep their gain (37,100 cuts to 1,866). A's random shapes against `[10]` and `[100]`: none lost, and say which are dearer by more than 8 cuts.
- **One fast row** (under 0.25 s) red under today's rule: an arc in the tangent plane of a slightly twisted patch, near and far. All six of the unit's rows are slow, so nothing fast guards this file.

**Take as well:**
1. **The stall's table and its comments** (A's M2, B's M2): measure again on your final head, every row of the table that this unit can move, and the prose drawn from it. `Pair::low` and `BELOW_ZERO_SHARE`: say what a low below zero is now; and answer B's S9: does the share rule hold for an overlap read along a direction that moves from cut to cut?
2. **A's M3**: measure the three tests of `a-longer-coil-may-run-a-parts-reading-out-of-its-cuts` and correct or close the row; close `an-undecided-cells-station-taken-as-on-the-face-has-no-row-that-reads-it` if your mutant agrees.
3. **The gap row** (A's M4, B's M3): state only the reds it has. Rounding: a row that is red when a support is moved 4e-16 back, by a shape whose distance is exact, or no claim. `is_certified` in `piece_off_cell`: a row, or say why it stays. The row must count what it read (B's S10).
4. **B's M5**: take the saddle and the wild nets, small, into the slow set.
5. **A's S1**: is `geom_core::linalg::min_norm::min_norm_point` the solver that `nearest_apart` needs? If so use it. If it cannot do two sets without forming every difference, say so at the function, with the size at which it matters.
6. **B's S1**: why does a pair get `nearest_apart` and not `searched_separation`? One of them if one will do, else a sentence.
7. **The gap read twice a cut** (A's S5, B's S2): keep it on the pair if that is simple.
8. Small shapes: an enum for the nested options; a named type for the hull and its samples; `halves` in order; the uneven samples and bare quarters named or derived; one maker of a piece's hull; `off_cell`'s doc; the module page's order of reading.
9. B's NOTE on `Hull::support`'s `Chart` arm, which drops a decoration: find out whether an uncertified net can reach a certified gap that way. If it can, it is a soundness defect: tell me at once.

**Do not** touch the budget, the stall constant or the rest ask's wiring.

**Checks on your final head**: the `ci` profile of `topo` and `sweep` (and `geom-core` if item 5 reaches it); the unit's rows, the wall arcs and the coil tests at the three eps; both rosters by name; the tour's 84 bodies against main, verdicts, counts and times; the scratch tree's rest ask over the springs, `lily` and the teapot with your cut rule on it, since that is what the unit is for; clippy, fmt, every gate with `GATE_BASE` set to the main that you hold, rustdoc on `topo`, `work.py lint`.

**No review follows, so the orchestrator reads your diff whole.** The PR body is mine: tell me what is untrue in it.

**Report** as `REST BESIDE A SPLINE FIXED <head>`: the rule as it now stands, A's table again, each item, the checks with counts, the mutants, the tour's times.
