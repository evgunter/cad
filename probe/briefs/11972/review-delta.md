# PR 11972, the delta: the fix pass and five days of main, by its reviewer

You reviewed PR 11972 at 81808e7d039. The fix pass is in, with main 5aeb87b12b3, and the new FROZEN HEAD is 33d78f9eb21739b2de216fc61bb66f37ecf9271b. What became of each finding: `git show 35a708a904d:probe/briefs/11972/findings.md`, its table. The PR's body is being rewritten (`gh api repos/evgunter/cad/pulls/11972`; if it still says that the edge-plane lane goes, it is the old one, so go by the code and the table).

**Read the PR whole, as `git diff 5aeb87b12b3 33d78f9eb21`**, and not the change since your head alone: main reworked the ground under it. Main reads the direction that a germ leaves in, so at a joint or a pole two germs of one site stand on two arcs. `GermSite` is gone, and each germ reads its own place once, at its mint, and keeps it (`Ridden`, `HalfGerm::place`, `GermPlace { foot, up }`).

A later push of the lane brings main in again, adds entries to `.config/nextest.toml`, and may make one row smaller. It changes no code of the kernel, or you get it as a claim of its own.

## Claims to falsify

1. **M1 is cured.** An edge that is a circle or an ellipse, on a pair whose section has no closed form (`rides_its_edge`, `PairSection::in_closed_form`), keeps its own curve, and every other edge rides the held section. Run your own `ival` and `curv` scenes again on head and on merge base: 0 lost at `f64`, `Interval` and `Sym<Interval>`, both orders, and no spline where main has a conic.
2. **The pose alone chooses, and a box chooses as its members do.** `in_closed_form` reads the classified components, and an undecided classification leaves the pair to its section. Find a box whose members choose otherwise than it does without the box being left open: near a coaxial torus and ball, two equal rods, a tangent, a cone and a ball. And does one pair now hand one of its germs the edge's curve and another the section in a way that main did not, in a body that builds?
3. **The place handed on is the one that the join read before.** `carried_chord_spec` takes `ctx.feet` in place of reading its ends. Compare the two roads where they could part: an arc both of whose ends are one joint; a closed component with the site at its seat, within a zero of it and a turn away; a site beside a joint and not on it; a pole; an arrival (the second foot's `up` is the way that its own germ leaves, and not the way that the chord arrives). Main wrote `stop` or `lo` where the PR writes the foot's `t`: are they the same number?
4. **`held_reads` asks twice only where it must**: the run's two germs share a place off every joint and pole (`up` is `None`), and at one the second is asked with the other direction. A miss is a germ on the wrong arc.
5. **One foot serves both solids**, with their vertices 0.3, 0.5 and 0.9 of the zero apart, and now over a box too, which you had not drawn. Nor had you drawn an edge tangent to the partner's section at its site, or a piece of a few ε: one small count each.
6. **The record**: whole records, a box against its members, on the scenes of 1 and 3. The author files two partings as main's own (a conic root's bracket, and a run's walk about a bead on a ball). See that both are main's, by main built.
7. **The rows can fail**: M1's row with the rule turned each way (every edge on the section; every edge on its own curve), the two ends' feet swapped, B's chord handed the other germ's foot, `up` dropped from the place.
8. **DESIGN.md's new *Not yet*** under `[one-way.region]` says what is so, and no more.

The style lane (`docs/prompts/reviewer-style-lane.md`) covers the whole diff: Q1 (a place kept on the germ and again in `germ_foot`, which has a row now), Q2, Q4 and Q7 (`Ridden`'s four cases) above all.

As before: your own worktree and target, every cargo command under the lane's lock, push nothing, comment nowhere, start no agents. No whole suites: the lane ran topo and sweep at three ε. A MAJOR goes to your dispatcher at once.

## Report

At most 100 lines: the verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS); each claim with what you ran; new findings as MAJOR, MINOR or NOTE with a confidence; `## Style`; what you only read.
