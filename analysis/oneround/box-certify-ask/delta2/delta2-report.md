# Second delta read: PR 7272, `oneround/box-certify-ask`, the pass N1 to N6

Reviewed head: **`1e656c82f7824382141a023c71f084d84559e45a`** (frozen; base
`oneround/box-region` at `606af1e3`, main at `a7b44d8e`, both merged in).
"Main" below is the main this head holds, not today's.

**The read was interrupted for six days** (2026-11-24 about 02:13Z to
2026-11-30 about 17:00Z) by an account limit. The container survived
with its worktrees, logs and build targets. Done before the cut: the build,
the fast set at 1e-9 and 1e-6, the re-pin slice with the ask on and off at
1e-9, all mutants, the far-peg plant, the probes, the clippy block. Re-run
or first run after it, on the same head with one more inert logging hook
(stale artifacts were cleared, so the instrumented binary was rebuilt):
the fast set at 1e-9 again (with the reach log), the re-pin slice at 1e-6
(cut mid-run before) and 1e-12, the fast set at 1e-12, the doc gate, the
mesh budget run, the hosted run's logs. No helper subagent was used.

## Verdict: APPROVE-WITH-FIXES

N1 to N6 are carried out as section B says. Nothing I ran is red for this
unit's reason. The fixes are small: two revalue pins that no tree produces
and a doc line that calls them measured (D1), a re-pin table that omits two
of the unit's own re-pins (D2), and notes. The answer owed to Ev (E6) I
could not falsify.

## What I executed and what I only read

Executed on `1e656c82` (binary carrying my env-gated switch and logs,
`delta2/instrumentation.patch`; integration binaries at opt-level 0 as
`ci.yml` builds them):

| run | result | judged against |
|---|---|---|
| fast set, workspace less `viewer` and `pncad-py`, ε 1e-9 (twice) | 16 899 of 16 899 | nextest `ci` default filter |
| the same at 1e-6 | 16 899 of 16 899 | same |
| the same at 1e-12 | 16 898 of 16 899; the red is main's (below) | same |
| re-pin slice, 176 rows with their slow rows, ask on, at 1e-9, 1e-6, 1e-12 | 165 pass at each; the same 11 red | my filter (every re-pinned file, the rosters, `mate5_cyl_eps_rung`) |
| the same, ask off, 1e-9 | 153 pass; the 11 plus exactly 12 rows the unit re-pinned or re-tabled | same |
| 13 mutants, geom-brep lib fast set (1 585) and topo lib fast set (3 043) | all red (table under E3) | those two sets |
| the far-peg defect planted, `mate5_cyl_eps_rung` at three ε | red at each | 11 rows |
| probes: non-finite coordinates at the five doors; ten span-and-cover mixes | as reported | `delta2_probes.rs` |
| `ci.yml`'s clippy block, both lines, under `bash --noprofile --norc -eo pipefail` | clean; conic-centre census OK (203 reads, 58 files) | `--workspace --exclude viewer --all-targets --all-features` |
| `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` | OK | |
| `cargo clippy -p mesh --all-targets --features budget` and `cargo test -p mesh --features budget` | clippy clean; 252 lib and 317 integration tests pass, 0 fail | the `budget` feature's own set |

Only read: the diff of `session_box.rs`, `certify.rs`, `extent.rs`,
`finish.rs`, `validate.rs`; the PR body; the hosted run's two test-job
logs. Not run: the whole slow set, the demos, the cost figures.

## MINOR

### D1 (E1). The two `revalue_corpus` pins are numbers no tree produces, and one doc line calls them measured. DEMONSTRATED, `sure`

My own on/off measurement reproduces the lane's exactly:

| row (compared, checks) | main's pin | ask off | ask on | pinned |
|---|---|---|---|---|
| `revalue_plate_param_apart_to_its_parting` | 3204, 7228 | 3204, 7068 | 3282, 7146 | 3282, **7306** |
| `revalue_boss_union_apart_to_its_parting` | 2372, 3856 | 2384, 3826 | 2435, 3868 | **2423, 3898** |

What each row asserts today: nothing about these numbers. Both rows fail,
on main and on the head, with the ask on and off, at the assertion before
the pin (`found.drifted == 0`; 466 and 228 drifted), which is main's filed
red. If the drift assertion passed, both pins would fail on this head:
plate's checks by 160, boss's by 12 and 30. So the committed tuples are
main's stale pin plus the box's move as measured on a drifting tree. That
is a forecast, not a pin: it assumes main's pin becomes true again when
the drift is fixed and that the box's move is unchanged then. On boss_union
the forecast is already wrong on its first coordinate against what main
reads today (2384, not 2372).

Is it a number chosen so the row stays red for main's reason? No: the row
is red before the pin is read whatever the pin says, and the plate's doc
comment states both pairs honestly. Is it the right thing to commit? I
think not. Leaving main's pins untouched would say the same true thing
(this row is unread until the GREEN lane closes its drift row and re-takes
it on a tree that has the box) with no unmeasured number in the tree and
no line for that lane to trip over. As committed, the boss_union doc says
"51 more decisions in step and 42 more checks before the parting
(`2372 → 2423`, `3856 → 3898`), measured as `plate_param`'s is above": the
arrows' ends were never measured (the measured ones are 2384 → 2435 and
3826 → 3868). Either revert both tuples to main's and keep the account of
the box's move in the doc, or keep them and make the boss_union line say
what the plate's says.

The box's moves themselves are confirmed: +78/+78 and +51/+42.

### D2 (E1). The re-pin table omits two of the unit's re-pins. DEMONSTRATED, `sure`

With the ask off, twelve rows go red beyond the inherited eleven. Section
B and the PR body's final-head table account for seven. The others:

- `editor-core kstats_bracket_rows::every_decision_the_part_makes_…`:
  881 off (main's pin), 905 on. A re-pin of this unit's, not in the table.
- `topo chart_region::from_computed_rows::the_interior_witness_enters_as_computed`:
  `kept` 1181 off (main's pin), 1217 on. Likewise.
- `sweep sym11_far_placement_rows` ×3: verdict tables, red with the ask off
  as they must be (not counts).

Both counts are main's reading plus the box's and nothing else, so no move
is hidden; the table that says "the re-pins, each re-measured" is two
short. Every other row of E1 checks: `asm2a` 988/1012, `m10_8` 496/520,
`m10_bulge` `[0,1]` → `[0,25]`, `[0,37]` ×2, washer 458/492 (the partial
washer I did not read off a failure), `m10_6` keys differ on both rows.
`sym11`'s link ceiling does not red with the ask off (one-sided), so 2600
is the lane's figure, unverified by me.

## NOTE

- **E2, the conflict that carried code.** Holds. At each of the five doors
  (the recertifying two through an edge carried onto the case's carrier),
  a `+∞`, `−∞` or NaN end, both ends infinite, a line stored at an infinite
  origin and a spline with an infinite control point are all refused; none
  is admitted and none is told "past the box by inf m". An infinite end
  beside an end 5 km out is past the box by the finite one (4000 m). The
  base's row `a_face_with_no_cover_refuses_at_the_gate_alone_by_its_cause`
  (the brick with an infinite corner, the infinite net, tier 3 and 3′)
  passes, and goes red when I remove the core's guard. The two
  `UncoveredCause` types (topo's for a face, with `InfiniteNet`;
  geom-brep's for an edge) lost no variant or sentence that I can find.
  They are two enums of one name in two crates (Style). The non-finite
  rule is now stated twice, in the core (`!inside.is_bounded()`) and in
  `edge_points_reach`'s filter; for an edge the second makes the first
  unreachable. `sure` on the behaviour.
- **E3, mutants.** All thirteen red. The five the lane lists, with my
  counts: span read first, 2 red; non-finite filter removed, 2 (geom-brep;
  0 in topo's lib, which does not need to); any not-forward span replacing
  the box, 1; the `finish.rs` arm removed, 1; the ellipse coordinate case
  removed, 1. Mine: the core's non-finite guard removed, 1 in each crate;
  an edge up to half a metre past the box admitted, 5; only the point
  refusal filed under `SessionBox` (the limit and the uncovered back under
  `Certificate`), 1; a reversed span keeping the box's refusal, 1; the ask
  dropped at `certify_carrying`, 8; the limit admitted at certification, 1.
- **E4.** Each sentence is true of the body it names: an exactly empty
  span on a covered edge past the box is `OutsideSessionBox`; a reversed
  span on an uncovered edge is `StatedInterval`; a 5e-10 m span, and a
  −5e-10 m one, on a NaN-direction line keep the box's refusal with no
  "tighten"; `−0.0` counts as exactly empty. On the culprit: "a build door
  cannot tell" is true of geom-brep's five doors, which are handed two
  points and nothing else. It is a convenience one level up: topo's public
  `mev` doors are handed the caller's point and check nothing
  (`euler.rs` has no finiteness check), so they could tell and do not.
  That gap predates the unit, which only keeps the old culprit; the row
  pins the ending at geom-brep. `likely`.
- **E5, the far peg.** Holds, and better than the report says. With the
  tilt levered from the world origin (the defect the row was written for)
  the re-placed row at 990 m is red at 1e-6, 1e-9 and 1e-12: the tilt gate
  runs before the extraction whose refusal makes the pristine row stand
  down at the two coarser ε. The stand-down itself is a bare `println`
  with no floor (main's).
- **E6, the answer to Ev.** Not falsified. What the 228 refusals were
  judged against: test names and call stacks in a suite whose fixtures are
  metres across, which can show a helper built at an absolute distance but
  not one built at a multiple of its operand. So I looked two more ways.
  (1) Every certified `f64` edge whose own points reach past 30 m, in the
  whole fast set at 1e-9, with its callers (6 664 logged, capped at 25 a
  test, 320 tests): every one of the 103 tests with an edge past 300 m is a
  far or large fixture by its own name and subject; none is an ordinary
  body with a far helper. (2) Bodies standing at 900 to 1000 m that go
  through production doors and build: a boolean on a ball at 999 m, unions
  beside a far anchor at 901 m, a shell beside a box at 902 m, a split
  beside a cone rim reaching 1000.0 m, a frustum revolve reaching 874 m,
  STEP placements at 702 m, section ends at 901 m. A cutter, scaffold or
  tool extended even a few percent past its operand would have been
  refused there; none was. By reading, I found no production literal or
  scaled construction that places helper geometry: the far-out constants
  under `crates/*/src` are all in test modules. Not exercised near the
  box by any row I found: fillet and chamfer blends, lofts, offsets of
  curved shells. The body's "not searched" paragraph should name those.
  `likely`.
- **E7.** N4: renamed, the reason given. N5: `cover_is_exact(carrier,
  read)` is one function read by both readers; inside it the kind is
  classified twice (the `match` and `carrier.conic()`), which is one
  statement with a seam, acceptable. `UncoveredCause::Carrier`'s doc says
  what it does. N6: the body is one section per head and its hosted claims
  are true as far as I checked, with one imprecision: the kernel job's
  red that is this unit's shows in the log as the fast-set time bar
  (`sym11_the_far_placement_answers_its_table_at_sym_f64` took 0.942 s,
  new in this diff), not as the slow-set name check. Same cause (the slow
  set named the row's old spelling), same fix.
- **E8, what else ran.** The clippy block as `ci.yml` spells it, the doc
  gate: pass. Rosters: geom-brep's, geom's, geom-core's, editor-core's,
  step-import's, sweep's and profile's pass; **topo's is red and is
  main's** (sites in `live.rs`, `boolean/join.rs`, `boolean/section_cert.rs`,
  `census.rs`, `pcurves/sheet_apex_rows.rs`, `ring_path.rs`; none names a
  box decision; the nearest filed row is
  `work/green/main-red-recourse-roster-misses-chain-parity-and-spline-trim-decide-sites.md`,
  which I did not confirm covers these sites; the same row was red on my
  build of the earlier base). The ten `revalue_corpus` rows: main's, filed,
  red with the ask on and off. At 1e-12, `a_cylinder_wall_through_a_prism_corner…`:
  main's, filed under `work/tesslie/`, red with the ask on and off (run
  both ways). Hosted run 45291124288 (now concluded: cancelled, with
  `test (kernel)` and `test (app)` failed): its reds are those, plus
  `square_search` and `pncad-py prose_census`, which I did not run, and the
  time bar above. `mass_props…the_walk_matches_the_serial_walk_at_one_and_four_threads`
  took 1 167 s at 1e-12 here (281 s at 1e-9); it passes, and it is main's.
- **Refusals in the fast set**, for the record: at 1e-9, 121 `Point` in 33
  tests, 35 `Uncovered` in 16, 3 `Unshown` in 1; every one a test's far
  body, a poison row or a null chord, as before.

## Style

Exercised: Q1 (the two `UncoveredCause`s; the twice-stated non-finite
rule), Q2 (the `own_ending` argument), Q3 (mutants), Q5 (the revalue
docs), Q6 (the forecast pins: a deviation disclosed, scheduled only by
"the lane that closes that row re-takes them").

- **S1.** `geom_brep::session_box::UncoveredCause` and
  `topo::validate::UncoveredCause`: one name, two enums, one for an edge
  and one for a face, the second wrapping the first's sibling
  (`Edge(EdgeUncovered)`). A reader of either sentence has to know which.
  `sure`.
- **S2.** "A point that is no finite number is no point past the box" is
  written at `region_in_box` and at `edge_points_reach`. Each has its row;
  neither cites the other. `sure`.
- **S3.** D1's forecast pins are a measurement-shaped claim with no guard:
  nothing goes red if the forecast is wrong, until another lane reads it.
  `sure`.
- **S4.** The PR body's fixture table and its first two measurement
  sections are now history kept beside the final head's section; it reads
  cleanly, and it is long. `sure`.

## Ratings, for the unit as it stands

- **Idiom and structure: 4.** One core, one home each way for an edge's
  region, one statement of exactness; two same-named cause types.
- **Test quality: 4.** Every mutant I planted on this head dies, and every
  survivor of the two earlier reads has its row; two pins assert nothing.
- **Doc and comment honesty: 4.** The body says what ran where; one doc
  line calls a forecast measured and one table is two rows short.

## Files

`delta2/mutants/*.patch` with results; `delta2/delta2_probes.rs` and
`.patch`; `delta2/instrumentation.patch`;
`delta2/box-refusals-fast-1e-9.log`, `-1e-12.log`;
`delta2/reach-over-30m-fast-1e-9.log`.
