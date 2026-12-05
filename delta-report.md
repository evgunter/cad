# Delta read of PR 8242's fix pass, at `d9978c2d6e30016d43bd8170c25905557444613d`

Beside `review-report.md` (the first read, of `87b91da018`). Unit change
read: `git diff 10905a9713 d9978c2d6e` (41 files); the fix pass as
`git diff 87b91da018 d9978c2d6e` over the unit's files.

## Verdict: APPROVE-WITH-FIXES

Still no decision found to move, and no input found that reaches a failed
check. Most of the fix list is done and holds (below). What does not hold is
W1's and the PR body's sentence that every check has a row that reds when it
is taken out: **six of the nine mutants I planted survive topo's whole `ci`
profile**, one of them the act's check itself, and one arm that a row pinned
on the first head is unpinned by the fix pass's cut. One MAJOR, three MINOR,
notes.

Counts and what each is judged against: **4690 tests** in topo's `ci`
profile on the frozen head, all passing (the PR body's 4690: equal). **9
mutants** of mine, each alone against all 4690; "survives" = 4690 pass.

## Executed, and only read

**Executed** (a worktree of the frozen head, its own target directory):
topo's whole `ci` profile (`CAD_FUZZ_SEED=20261204`, 4690 passed, 70 s);
nine mutants, each alone against it (`review/delta-mutants-*.patch`,
`delta-mutants-apply.py`, `delta-mutants-results.txt`); one of them (D-W)
again on the first head `87b91da018`, over `splitting::rules::tests`;
`unread-carrier-use.sh`, its `--selftest`, and the gate again over one
planted spelling that compiles (`review/delta-probe-gate-wrapper.patch`);
`engine-leaves.sh`; the three compile-fail doc tests of `verdict.rs` (pass);
hosted run 47481288209 at job and step level and the `test (kernel)` log.

**Only read**: `verdict.rs` whole; the token, the glue's doors, the split's
mint and its rows, the new rows, the gate, `mutants.py`, `tally.py`,
`tallies.txt`, the two follow-up rows' added sections, the PR body.

**Not done**: no tally re-run. Nothing run in `sweep`, `editor-core` or
`step-import`. None of the three hosted reds re-run on this head or on
`10905a9713` (I ran two of them on the first head and its base in the first
read). `demos/` not compiled. I did not re-plant the lane's 14 mutants.

**Glimpse to disclose.** The frozen head's own row
`work/oneround/a-uses-mint-and-a-folds-given-decisions-take-the-shape-of-where-the-act-runs.md`
names the other review lane's branch, its probe file and three of its probe
rows by name, with one clause on what each shows. I read that paragraph as
part of the diff. I fetched and read nothing of that lane.

**A premise of the request that the tree does not bear out**: the tallies
are at ε 1e-9 and 1e-12 (`tallies.txt`), not 1e-6 and 1e-12.

## MAJOR

**DM-1. The act's check can be deleted with every test green, and five more
of the fix pass's checks and stored values are still unpinned; one arm
pinned before is unpinned by the cut.** DEMONSTRATED (surviving mutants),
`sure`.

| Mutant | What is changed | Result |
|---|---|---|
| D-A | `of_result` no longer calls `used_on_every_moved_face` (`boolean/ops.rs:6574`) | **survives** |
| D-C | that helper, moving side A: checks the decided pair, never `f` (`ops.rs:6481`) | **survives** |
| D-E | a given record's use is minted on faces that do not resolve (`verdict.rs:225`) | **survives** |
| D-G | a verdict read over the moved faces holds the two faces' ball as its region (`verdict.rs:419`) | **survives** |
| D-J | the moved faces are recorded on both seats (`verdict.rs:393`) | **survives** |
| D-W | `wall_graze` reports an unread material side as `GrazeAgainstNeighbours` (`splitting/rules.rs:651`) | **survives**; **red on `87b91da018`** |
| D-B | `glued_use` keeps the order asked instead of A's then B's | red, some thirty Booleans |
| D-D | the key check reads the second seat only | red, `a_verdict_is_a_use_only_…` |
| D-I | a run retires every moved face under each record | red, `a_run_retires_each_record_onto_the_kept_one` |

- **D-A is the first read's M4 again, one call up.** The fix moved the
  check into a helper and gave the helper a row
  (`the_act_takes_no_verdict_read_over_fewer_faces_than_it_moves` calls
  `used_on_every_moved_face` directly). The actor's one call to it is
  pinned by nothing, for the reason the first read gave: no Boolean in the
  profile moves more than its decided face. The lane's mutant
  (`of-result-decided-only`) edits the helper's B arm, which is the arm the
  row runs. The PR body's "Each check has a row that reds when it is taken
  out" is false of this one, taken out whole. This is the shape the style
  lane warns of: the fix for "a row on the primitive beside the actor" is a
  row on a new primitive beside the actor.
- **D-C**: the row's fixture keeps the brick (A) and moves the wall (B), so
  the A arm of the same `match` is unrun.
- **D-G**: W8's `region == pair_extent` is asserted for a pair read over
  its two faces (`verdict_rows.rs:69`). The region of a reading over the
  moved faces, which is the one that differs from the pair's ball and the
  one the glue records, is asserted nowhere.
- **D-J**: `a_glued_verdict_is_read_over_every_face_its_glue_moves` compares
  `read_over()[1]`; the kept seat's set is not compared, so a verdict whose
  first seat claims the other body's faces passes.
- **D-E**: "None where the check fails" for a given pair has no row; every
  row that reaches a given pair hands it faces that resolve.
- **D-W falsifies W5's "nothing that was pinned before is unpinned by the
  cut".** On `87b91da018` the same mutant is red on
  `a_grazed_walls_reading_refuses_by_how_it_stands` (run there: 7 passed, 1
  failed of `splitting::rules::tests`); on the frozen head it is green
  across the profile. The cut case was the one that drove `wall_graze`'s
  `material_side()` refusal (`tallies.txt` shows it: that row's
  `enters_material Zero` goes 16 → 0).
  `a_plane_face_too_short_to_read_its_sense_escalates_its_zero` refuses
  inside `apply_rule_a`, before `wall_graze` is reached, so it pins rule
  (a)'s gate and not this arm.

Where else I would look, same class: `GluedPairs::settled`'s panic is
pinned through `settled` itself, and its one production caller is the
reduction; I did not plant "the reduction stops calling it" because the
whole profile would red on missing pairs.

## MINOR

**Dm-1. W3: an unread use is still minted past the gate, through the
counted site's own data door.** DEMONSTRATED (gate green, `cargo check`
clean but for a dead-code warning; `review/delta-probe-gate-wrapper.patch`),
`sure`. `GluedPair::given_as(fa, fb, GivenDecision::Rest)
.one_carrier_glue()?.used_on(a, b)` from anywhere in `boolean/` is a use
with no reading, and the token `given_unread` appears nowhere in it. The
private enum does fence the variant; the gate then counts one caller,
`one_carrier_glue`, which answers the unread record for any pair built
`Given`, and `given_as` is `pub(crate)`. The register's own comment says
"four acts use the record it returns". This is the first read's wrapper
finding moved one call up; the gate's header lists what the matcher sees
and not this. The spellings the selftest plants (turbofish, qualified path,
function value, binding, wrapped line) all fire, and I found no other
spelling of the name that passes.

**Dm-2. The merge's run left the count without a reading arriving.**
BY-INSPECTION, `sure`. The first head counted two reading-less sites; the
register now holds one. `Body::run_token` still retires records on the
merge's own margins with no verdict of the face-pair door, and with
`Reading::Unread` removed nothing marks it. `OneRecord::retiring` and
`Retired::new` are `pub(crate)` and take any keys, called from four places.
The row's item 6 asked for the reading-less mint to be "used at exactly its
sites and counted"; for the token that count is now zero by deletion. The
merge's row (`work/topo/the-merge-reads-two-planes…`) carries the defect;
the PR body should not read as if the gate covers it.

**Dm-3. The follow-up row points at probes that will not land.**
BY-INSPECTION, `sure`. The section added to `a-uses-mint-…` says the two
things the key check does not know are "pinned as probes on the review
branches, not as rows", and names those branches and probe rows. Review
branches are not merged, so the next unit's spec cites tests that will not
exist on main. Nothing in the tree goes red if the mint that row builds
still passes another body's face.

## NOTE

- **W2 holds.** No `ReadOn`, `read_on`, `Reading`, `RecordLineage`,
  `MemberRecord` or `restated_unread` in `crates/` or `scripts/` (grep; the
  unrelated `Reading` enums aside). README `[topo.one-record.token]` and the
  module doc no longer promise a reading. The lineage's needs are on
  `one-record-per-set-of-faces-is-built`, all four of them. Left as it was:
  the clause's heading "The deciding reading mints a token" beside a struct
  doc that now says "Minted by the act's own census". `sure`.
- **W4 holds.** The public surface is `SameCarrier<T>` (`aligned`,
  `relation`, `margin`, `region`, `records`, `read_over`), `PairVerdict<T>`
  (`relation`, `one`) and nothing of the use or the tables. The two `E0603`
  rows pin what they say: a rename or removal changes the code and reds
  them, a `pub` compiles and reds them. Neither has a passing twin; I do not
  think one is owed for a privacy row. The three tables and
  `LumpPosture::of` were public on the base and are not now: a removal from
  the public API that the body lists under the break. `sure`.
- **W5, the mint.** `SectorReach::of` reads the face, the vertex and the
  normal from one sector, so the mismatch cannot be written. It reads the
  boundary's reach from below for an apex sector too, as the base's
  `FaceReach::from_vertex` did before its apex arm: no new refusal.
  `likely`.
- **W5, the three rows that differ per test.** Each is the edit and nothing
  else, by the arithmetic of `tallies.txt`: the lone-vertex row gains one
  star walk (`sector_arm`, `sector_reflex` 0 → 3); `an_unresolved_divider`
  gains the helper's walks (2 → 10 on three cells); `a_grazed_walls` gains
  walks (0 → 90) and loses exactly the cut case's readings (`enters_material`
  16 → 0, `enters_material_arm` −16, `split_sector_coplanar` −16,
  `fixture_split_normal` −8). Read, not re-run. `likely`.
- **The tallies' reach.** 4036 (1e-9) and 4023 (1e-12) topo tests are
  compared of 4682 both sides hold; I take the rest to be tests that make
  no `k_stats` decision and so write no line, and did not check. The first
  read's limits stand: every check this unit adds decides by keys. `likely`.
- **W8.** `T: ScalarLanes` is on the verdict and the glue types; the scalar
  sentences are in `SameCarrier`'s doc, `Probe` included. `GlueClass::
  {one_carrier, aligned}` is the one table. `sure`.
- **`mutants.py` writes to `/home/user/cad/crates/topo/src/`** by absolute
  path while its doc says "run from anywhere": it edits whatever checkout is
  at that path, not the one it is run in. `sure`.
- **The three `should_panic` rows share a prefix.** `"is no use on"` is a
  substring of all three panics, and `"is no use on those faces"` of two, so
  the act's row would pass on either glue door's panic. Each row calls its
  own door only, so today the string is not what tells them apart. `likely`.

## The hosted run

Run 47481288209 on `d9978c2d6`, conclusion failure, complete. Every job
that ran is green but `test (kernel)` and `gate ok` after it. In `test
(kernel)`: the default-ε pass green (14 047 passed); doc-tests green (step
16; topo's among them); the 0.25 s step for added rows green. Two steps
red:

- step 13 (ε 1e-6, 1e-12): one test, `sweep::all
  self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds`
  at 1e-12, `CrossingInsertion … DescriptionUncertified … Escalated { check:
  EndpointEnd … predicate: "carrier_endpoint_end" }`. It is a flush union,
  so I looked twice: the panic is a description's endpoint check and not a
  key check, and `work/green/main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12.md`
  (opened 2026-12-05 from PR 7262's run) records the same failure on main.
- step 15 (slow set, 68 selected, 66 passed): `offer_rows::
  every_offered_tolerance_passes_just_below_it` (the line of the first
  read, word for word) and `square_search::
  the_square_wall_arm_agrees_with_the_traced_section` (seed
  `0x5f3383bbbd80cb24`, 1 mismatch).

None reads as this PR's. For `offer_rows` and the fuzzer that rests on my
first read's run of both on head and base at another seed plus the logs
here; for the sweep row on the issue file. I ran none of the three on this
head or on `10905a9713`: BY-INSPECTION, `likely`.

## Did a fix mint a fresh instance of what it closed?

Three, all above: a row on a new helper beside the actor it was meant to
pin (D-A); a gate that counts the mint's one caller while that caller is
open to any `Given` pair (Dm-1); a reading-less act removed from the count
by removing its marker (Dm-2). One more of the plain kind: a cut said to
unpin nothing that unpins an arm (D-W).

## Style (Q1, Q3, Q4, Q5, Q6 exercised; Q8 on `verdict.rs` only)

- **Q3.** `the_act_takes_no_verdict_…` builds its census by hand with
  `decided = [[face], [w1, w2]]` and `kept: None`; `of_result` builds it
  from the pair's stored `kept`. The row's premise is the helper's inputs,
  not the act's. `sure`.
- **Q1.** `OneCarrierGlue` is held by `VerifiedGlue` and `GluedPairs` and
  rebuilt per pair in `of_result` from `GluedPair::one_carrier_glue`, which
  clones the verdict out of `Origin`. The lane argues one each; I count the
  verdict stored in the pair and again in the verified map. `likely`.
- **Q5.** `OneCarrierGlue::given_unread`'s doc calls itself "the one
  reading-less mint"; a use's reading-less mint is `OneCarrierGlue::used_on`'s
  `Given` arm, and the token's is `retiring`. `likely`.
- **Q6.** The key check's two known gaps are disclosed in its doc and
  scheduled on a row, which is what a deferral owes; the row's evidence for
  them is off-tree (Dm-3). `sure`.
- **Q4.** The body still says a failed check "panics … at every actor";
  the tables and the shell take a use and check nothing, which the body
  says three paragraphs later. Both sentences cannot be read alone. `likely`.
