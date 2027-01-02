# Review I of PR 12537, at 46fa3f97673

**Verdict: no MAJOR found; it can land.** Two MINORs are about text that no longer says what the code does. In every probe only refusals became answers, and every new answer that could be checked was right.

"Old" below is this same build with main's reading switched back in by a probe, so old and new met the same bodies. Probes were built at opt level 1.

## Findings

**MINOR 1. An open tracker row now says the opposite of the code, and its cases are gone** (rows read, behaviour run). `work/sectcone/a-moved-crossing-pose-refuses-its-seed-in-the-crossings-guard.md` is open and asks for these poses to be carried. It lists them as refusing `SeedInNode` at 1e-6 and 1e-9. This PR carries all of them. It is more than the listed poses: of 40 random motions of the graze, 29 refused at 1e-6 with the old reading and 1 at 1e-9, and all 80 runs carry now. The row should be closed, or keep only what is still missing. `work/sectcone/an-apex-nodes-seeds-are-guarded-at-the-marchs-cube-only.md` names the same two test rows as what pins the guard, and they no longer reach it. `work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`, which the new 1e-9 pin cites, still says that the turned graze passes at the default ε.

**MINOR 2. The PR body describes dabe0265d19** (read). It says that the lever is over `sin²` on a wall "round or elliptic", that sides can change "on round walls too", and that the charge reaches every Boolean against a round wall. None of that holds now. It does not mention the two rows of `cone_pair_section`, the new pin at 1e-9 or the new round-wall tracker row. The body is this repo's record of a change.

**NOTE 1. At `Interval`, a wide box of rays can lose a side** (run). About 1,400 of 400,000 boxes at each of 1e-9 and 1.37e-12 had a side before and refuse now. Each box is at least 1e-4 of the sine wide, with a charge near the threshold. With boxes of 1e-15 none is lost. It is a refusal and never a wrong side. "Whatever the old reading decides, the new one decides" (the doc of `a_walls_lever_along_a_ray_changes_no_side`) is true at `f64` only.

**NOTE 2. The fuzz row of a round span is red more often than its tracker row says** (run). At 1e-6, 7 of 132 seeds failed by the known "unread stretch" assertion, and the row says one of about forty. Seeds 0x106, 0x111, 0x306, 0x309, 0x326, 0x352 and 0x353, with stretches 10.6 to 21.4 ε off (0x309, case 750, is the farthest). Twelve seeds at each of the other two ε passed. These come from the walk, which this PR does not touch. I did not rerun them with the old reading; the tracker row reports that its own seed fails alike with it.

**NOTE 3. The turned graze at 1e-9 goes from a typed refusal to an arc whose end is up to 20° off its ray** (run). This is the known defect, and main already gives such arcs for the other motions. See question 7.

## The questions

1. **Charge never over the true distance: holds.** 400,000 `f64` rays against the wall's own sheet: sections from near round to 20:1, points near the sharp end and the flat, both sides, sine 1e-7 to 1, reach 0.01 to 1e9 sizes, 100,265 of them capped by the reach. 15 came out over, all at a sine under 3e-7 and by at most 1.6e-4 of the charge (about 1e-17 m), which I take for rounding. From a sine of 1e-6 up, none. The ray never went past 0.49999 of the section across. At `Interval`, 800,000 boxes gave no wrong side. `sin²` reached 0 in about 90,000 of them; the floor of slope² gave 480 of those a side, each right.
2. **No decided side changes.** 540 pairs of rods and blocks nearly along the rulings of a leaned wall, four operations each. "Same" means the whole debug dump is equal:

| ε | both build, same | only new builds | both refuse alike | refuse in other words |
|---|---|---|---|---|
| 1e-9 | 454 | 8 | 361 | 17 |
| 1e-6 | 543 | 28 | 263 | 6 |
| 1.37e-12 | 252 | 0 | 212 | 16 |

   No pair built two different bodies and none built only with the old reading. 744 side readings changed, each from an undecided charge to a side. All 963 sums of operations close to rounding. Volumes agree with my own quadrature; two that first looked off closed in with a finer one. Some results fail `validate_pseudomanifold` (mostly `CensusUndecidable`), alike in old and new.
   **Round walls:** the code is main's again (`PierceLever::of` takes the same arm), and in the pairs on a round wall (about one in six) old and new agree. At dabe0265d19, 210 pairs (840 operations) had no body or read side change, though your case shows that a side can.
3. **The tie's descent: no disagreement on elliptic walls.** Their lever is a bound, so a charge that does not clear refuses and never ties. A reader that keeps the section's own lever can refuse where another answers, and cannot answer the other side (read). Ties seen in the runs, all by the band, came out alike.
4. **`centred_axis_distance` encloses.** 200,000 cells, 2.6 million points, both kinds of partner; 33,536 cells with a pole and 112,577 with no bound on the slope. No point fell outside.
5. **`clear`: nothing wrongly clear.** About 1,000 cut edges at each ε, half of them meeting the wall, starting from 30 ε inside it to 1000 ε past. None was called clear within `Kε`. The slowest took 11 ms. At 1e-6 and 1e-9 all answers are as before. At 1.37e-12, 20 refusals became the walk's, and 6 walks became an honest refusal of an end 5 to 9 ε off.
6. **`said` taking `WithinBand`: right, and weaker by a little.** Five such refusals came in 46,563 gaps drawn; each span stayed within 9.74 ε, under `Kε` = 10 ε. The helper no longer tells the two refusals apart, so a span wrongly refused as `WithinBand` that runs far off elsewhere would pass: the row checks only the nearest point.
7. **The new pin and the new arcs.** The cause is the one given. With the old reading the turned graze refuses its seed 4.4e-4 deep in the node's guard. With the new one it carries, and its tangents are up to 20° off at the node, and at most 0.15° from 1e-6 m out. The moved graze does the same with either reading (up to 26° with the old one), so it is the march's settling and not this PR.
   **The arcs newly carried at 1e-6 are right**, for both turned motions and the three moved grazes that refused, in both orders: four arcs and eight ends; total length 12.35704818 against 12.35704819 from the closed form; residual at most 1.6e-8 m; each point of the closed form beside one arc and one only; tangents on their rays to 0.01°.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 not. The two that matter most are marked *.

- * `crates/geom-brep/tests/cone_pair_section.rs:2996-3103` (Q5, Q3; sure). Both rows are still named `..._carry_or_refuse_their_seeds_in_a_node` and their docs open "ends carried or on a seed", but every run is pinned "carried". The `"seed in node"` arm of `moved_outcome` is reached by no pinned pose. The first doc's "never on a desync" stands over a pin on a desync.
- * `crates/topo/src/bound_side.rs`, `a_walls_lever_along_a_ray_changes_no_side` (Q3; likely). The only fuzz row of the new lever uses a round wall with its lever a bound. No unit row puts a truly elliptic section against the charge, so an error in pairing the lever with `bend_radius_about` near a sharp end would show only in sweep's rows.
- `crates/topo/src/bound_side.rs:580` and `:1041` (Q7; sure). Two doc lines were not rewrapped and run to 91 and 125 characters. "An elliptic wall's section's over `sin²`" is hard to read.
- `crates/geom-brep/tests/cone_pair_section.rs:3006` (Q1, Q7; likely). A pin nested in a pin, one for each ε, with the row's name written twice. The row below has the same shape, so this is a pattern that `pinned_red` has no form for.
- `crates/geom-brep/src/curve_face/conic_elliptic.rs:44` (Q2; unsure). The doc of `HALVINGS` argues from "a turn of some metres", while the reason for 52 is the mantissa. The two reasons are not tied together.

## What ran

- The PR's rows at 46fa3f97673, at all three ε: both ring rows, the shallow obround, the thin rod, and the rod near the generator, which stays on its pin. All pass. The thin rod's new pin at the least ε, which the body says was edited after its run, holds.
- My probes as above. Their patch and logs are in `/tmp/claude-0/s/048966761900/scratchpad/probes-d/i/` (`all_probes_46fa3f97673.patch`).

**Not run:** sweep's slow set; topo and geom-brep whole; clippy; the PR's own new unit rows in `bound_side.rs` at 46fa3f97673; the two cone rows themselves (my probe ran the turned graze and the moved graze poses, not the lobes); the cone poses at the least ε; Booleans at `Interval`. When I looked, the hosted probes on this head were still pending.
