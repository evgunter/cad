REVIEWER lane — FINAL REPORT, PR 8331 second review @ 45808492b7. Part 2 of 2: findings, deviations, style, rubric, what ran.

## Findings
- **MAJOR 1 (DEMONSTRATED)** `crates/mesh/tests/spline_section_trims.rs` `a_thin_rod_by_a_balls_pole_meshes` and the PR's "What still refuses": at ε 1e-12 the ball less the rod at gap 1e-2 refuses `UnresolvedWinding` on the head at δ 2e-1, 1e-1, 7e-2 and 2e-2 and meshes on the base at all twelve δ; one cell is pinned. Sent with its raw lines and source. 144 head cells at that ε: nothing else refuses.
- **MINOR a (DEMONSTRATED)** `chords.rs` `Schedule::searched`, the sub-arc roots (`piece(a, b)` at share `(b − a)·own/span`): `Schedule::of((0, 2π), 26, 2, &[])` counts 28 where the settled count was 26; 1,822 of 15,000 (span, n, m) cells exceed m·⌈n/m⌉. No body reaches it. It makes README `[mesh.sizing]`'s "never more chords in all than the whole edge at one count" false on a jointed edge, and the row's span `(0, 1)` cannot show it.
- **MINOR b (DEMONSTRATED, a mutant left green)** `chords.rs` `Side::over`, `Err(_) => (∞, 0)`, with `schedule.rs`'s `!count.is_finite()` leaf and the clamp of an ∞ half: made to ask nothing, no lib row goes red. The module doc gives that path two sentences and nothing holds it.
- **MINOR c (DEMONSTRATED, measured)** the search's cost on bodies with spline-section edges, where no edge is near a pole: up to twice the tessellation time (cone and ball, d 1e-2, δ 2e-4: 0.18 → 0.36 s). The PR gives one rod figure.
- **MINOR d (DEMONSTRATED)** PR body and tracker numbers that are not this head's: the yardstick "+92 to +96 chords a decade" beside "the row holds the bound on this head" (on this head the busiest edge at δ 1e-2 holds 144, 212, 276, 344, 412 chords at d 1e-2…1e-6: +64 to +68), repeated in `work/tesslane/a-projected-circles-azimuth-bound-is-loose-away-from-its-pole-approach.md`; "What still refuses" gives the 1e-7 folds as nine cells, which is the row's δ grid, where the range holds more (3e-2, 2e-3, 5e-4); the ε 1e-12 line (MAJOR 1).
- **NOTE** `schedule.rs` `MAX_PIECE_ASKS`' doc names "a circle passing a sphere's pole at a fine δ" as what reaches the bound; a circle 0.1 from the pole at δ 1e-6 reaches it too (finished search 6,903 asks), and so do rod sections there. Harmless as measured.
- **NOTE** the frozen head's `sheave.png` is not the base's; the tip's is (claim 15).
- **NOTE** the README constants list retires a bullet in a page marked Ratified (claim 13).
- **NOTE (base's)** the cone-apex march panic at d 1e-6; the five `sweep` reds in release; a thin ring (ball less a rod through its centre, 0.005 thick) meshes closed with a negative volume at δ 1e-1 on both trees; the base took 305 s on one tilted-pair cell at δ 2e-1.

## Spec deviations
Reported by the PR: the 1e-7 folds as a cover, not a cure; the one ε 1e-12 cell; the crease-joint body not built; the first measured block not re-taken on this head; `sweep` whole not run. **SILENT**: the three further ε 1e-12 cells; the sub-arc share excess; the cone's cost; the stale yardstick figure.

## Style
- `chords.rs:1951-1970` `the_carriers_share_is_its_own_count`, second loop: computes `((b − a)·n/τ).ceil()` itself and asserts on the sum; no production call. It is the class fix-list item 11 closed (a row testing its own helper). I would look at every row added in the fix pass for the same shape. *sure*
- `chords.rs:1356-1491` `arms_on` and `:1515-1551` `premise_holds`: two walkers over sides, lattices and dense extents doing nearly the same premise check, one with counts and joints beside it. Which is the premise's home is not said. *sure*
- `chords.rs:1631-1645` `busiest`, `:1660-1671`, `:1912-1927`: the `rule_sides` + `Schedule::searched` assembly written three times in the rows, with `n = 1` each time, so no row reads a real edge's schedule with its carrier's own count through this path. *likely*
- `chords.rs:528-537` `axis_count` beside `sizing::ceil_count`: a second spelling of the step check and the ceiling ("as `ceil_count` refuses it"), one in `f64` with ∞ allowed and no cap, one in `usize` with the cap. The comment reconciles them; nothing does. *likely*
- `chords.rs:578-632` `Schedule::searched(…, budget)` and `schedule::Partition::asks`: a budget parameter and an ask count that only rows read; production calls `of` and drops the count. A test seam in the production signature. *likely*
- `schedule.rs:57-66, 129-133` counts carried as `f64` through the search, ordered in the heap by `to_bits`, cast at the end. Not how I would carry a count; the bit ordering rests on a comment. *likely*
- `schedule.rs:49-53` "that lattice, not its boundary, sets what the face's triangulation holds": a claim about work that nothing guards and the edge's own cap (2²⁴) does not imply. On the base one boundary of 40,798 chords was the whole cost of a face. *unsure*
- `chords.rs:1776-1808` the spin row is count-only (a spread and "under six tenths"); it takes no premise and has no line saying why a coarse schedule cannot pass it. Third member of fix-list item 15's class. *likely*
- `trimmed.rs:389-411` `MAX_FOLD_ROUNDS`' doc and `README.md:142-146`: the measured 12 and the rule "twice over, rounded up" written in both. Two homes for one measurement. *likely*
- `trimmed.rs:755-766`: any refusal during a fold's cure is renamed `FoldedTriangle`, whatever it was. Ruled; I would still not hide a `MissingEntity` under it. *unsure*
- `chords.rs:1575-1627` `spun_pair`: a table of which (d, spin, ε) the kernel refuses, hand-kept inside a mesh fixture. It is pinned both ways, so it cannot rot silently; it is still a census of another crate's limits. *unsure*
- `chords.rs:1553-1555`: the fixture says it is `sweep`'s `tilted_sphere_pair`'s pose; a disclosed copy across crates with no shared home. *likely*
- `spheres_crossing_off_every_edge.rs:436-481`: the row pins the fold at exactly three δ of eight at 1e-7; it holds today's pattern of a defect, and a change that moves the pattern without curing it reads as red or green by accident. *unsure*
- `schedule.rs:1-53`: the module doc is longer than the search it describes (53 lines against about 70), and most of it is argument. On the lane's own rule that is mild evidence to re-read it; I found it true but for the ∞ path nothing tests. *unsure*
Questions exercised: Q1 (prose and constants greps over the touched files; found the two disclosed copies above), Q2 (the reconcile-pattern grep, clean on the touched lines), Q3 (14 mutants), Q4 (retired names and the retired premise, repo-wide), Q5 (module docs against contents), Q6 (deviations and measured claims), Q7, Q8 (`schedule.rs` whole; `chords.rs` to line 1010 and the new rows; `trimmed.rs` only at the fold loop, not whole).

## Rubric
- Idiom/structure 4 — the search is small, bounded and order-free; the `f64` counts and the test seam in `searched` hold it off a 5.
- Test quality 3 — 13 of 14 of my mutants caught and the premise rows now see unsound bounds; the ∞ path is unheld, one row tests itself, and no row reads the ε 1e-12 pose across δ.
- Doc/comment honesty 3 — the code's statements are true where I measured them; the PR body and one tracker row carry figures from an earlier head, and two lists stated as whole are of a grid.

## Rows worth keeping
- `Schedule::of((0.0, TAU), 26, 2, &[]).count() <= 26` (red today).
- A `schedule::partition` row whose ask answers `∞` on one half: the half is a leaf at half its piece's count and the total is finite.
- `rod_by_the_pole(1e-2)`, A ∖ B, at ε 1e-12 across δ 2e-1 … 2e-4, holding whatever is ruled for the four cells.

## Executed / read only
Executed (release; head and base each built outside the checkout, both deleted, the checkout restored to 45808492b7 clean): my probe (bodies, per-edge counts, the dense premise with the image checked against the surface, meshes with my own census, distance sample and volume) on both trees at ε 1e-9, and at ε 1e-6 and 1e-12 on the head, with the rod cells at ε 1e-12 on the base; the search at 2¹² and 2²² asks; synthetic joints on real images; pose and scale; 14 mutants against 96 lib rows; `mesh` whole on both trees; 64 `sweep` files on the head and its five reds on the base; unloaded timings; the cone row on both trees; `work.py lint`; hosted checks job by job and step by step on this SHA. Read only: the tracker rows, the render (bytes compared, not looked at), `route_rows`' pins, `sweep`'s test diffs. Not run: `route_rows` under the mutants, clippy, `run-gates.sh`, the demo roots, `sweep` whole, a seam-crossing pose of my own, the fold's mechanism at 1e-7 or at ε 1e-12. Nothing committed, pushed or posted.
