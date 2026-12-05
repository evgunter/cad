# Confirming read of PR 8242's second fix pass, at `c911ee93cdcb1d50d33342ff74f2921ceafca914`

Beside `review-report.md` (first read, `87b91da018`) and `delta-report.md`
(`d9978c2d6e`). Read: the pass as `git diff d9978c2d6e 6c11bed91c`, the
merge `38c8a40d37` as its combined diff over the unit's files, and the one
commit after it.

## Verdict: APPROVE-WITH-FIXES (no MAJOR)

Still no decision found to move and no input found that reaches a failed
check. Every check call I could delete on the last head is now pinned,
through the actor where the actor makes it. What is owed is small: the PR
body says each check has a row "on each seat and each arm, and through the
actor that makes it", and **four mutants of mine, shaped on the arms the new
rows do not take, leave all 4707 tests green**. Either the sentence or three
rows. Three MINOR, notes.

Counts and what each is judged against: **4707 tests** in topo's `ci`
profile on the frozen head, all passing (the lane's 4707: equal). **4
mutants** of mine, each alone against all 4707; "survives" = 4707 pass.

## Executed, and only read

**Executed** (a worktree of the frozen head, its own target directory):
topo's whole `ci` profile (`CAD_FUZZ_SEED=20261204`, 4707 passed, 77 s);
four mutants, each alone against it (`review/confirm-mutants-*.patch`,
`confirm-mutants-apply.py`, `confirm-mutants-results.txt`);
`unread-carrier-use.sh` and its `--selftest`; the three compile-fail doc
tests of `verdict.rs` (pass); hosted run 47514639332 at job and step level
and the `test (kernel)` log.

**Only read**: the pass's production diff whole; the new and changed rows;
the gate and its register; the merge's conflict resolution; the new issue
row and the two follow-up rows' edits; `tallies.txt`;
`mutants-second-pass.txt`; the PR body's claims against the tree.

**Not done**: none of the lane's 35 definitions re-planted (I read its
table). No tally re-run. Nothing run in `sweep`, `editor-core` or
`step-import`. None of the three hosted reds run on this head or on
`7202169fe5`. `demos/` not compiled. The old gate-bypass spelling was not
compiled against this head: it calls `OneCarrierGlue::used_on`, which no
longer exists.

**Glimpses**: none beyond the exposure named in the request
(`mutants-second-pass.txt` and the PR body naming definitions by review).

## MINOR

**Cm-1. "On each seat and each arm, and through the actor" is not yet
true.** DEMONSTRATED (surviving mutants), `sure`.

| Mutant | What is changed | Result |
|---|---|---|
| E2 | `of_result` makes the moved-face check only where the first operand moves (`if census.kept == Operand::B`, `boolean/ops.rs:6578`) | survives |
| E13 | `used_on_every_moved_face` returns at once for a given glue (`ops.rs:6486`) | survives |
| E4 | `glued_use` answers `None` where a given glue's check fails (`boolean/mod.rs:2614`) | survives |
| E10 | `fan::meeting` never turns a B-first pair (`boolean/fan.rs:245`) | survives |

- **E2.** `the_result_lowering_takes_no_verdict_…` does reach the actor's
  own call: it hands `OneRecordTokens::of_result` a glue, a result and a
  graft, and D-A's twin is red in the lane's table. It builds one
  direction, the first operand moving. The other, the second operand
  moving onto the first-written record, is the one a Boolean takes by
  default (`FIRST_WRITTEN`), and through the actor nothing runs it: the
  helper's B arm has its row on the helper.
- **E13, E4.** The never-a-skip rows re-key a face under a **read** glue.
  For a **given** glue the only failure is a face that does not resolve;
  `a_given_glues_use_is_none_…` pins the mint's answer, and no row pins
  that `glued_use`, `settled` or the moved-face check panic on it. I did
  not plant the `settled` twin; same shape.
- **E10 is a dead branch.** `meeting`'s one production caller
  (`sectors.rs:2670`) and every row pass A first, so the `else` that turns
  a B-first pair is code this unit added that nothing can run. `sure`.

**Cm-2. The split's "one band" is the helper's habit, and the cut case
could still be written.** BY-INSPECTION, `likely`. `SectorReach::of(body,
star, k, band)` takes the star and the band apart, so a star walked at one
band and a reach read at another is as writable as it was; what changed is
that the test helper stopped doing it. The issue row and the body say the
cut case "cannot be built at one band", which is true of the cube; they
read as if the mint enforced one band, and it does not. On U2 itself: the
lane's account holds as far as I read it. `a_plane_face_too_short_…`
refuses inside `apply_rule_a` before `wall_graze`; rule (a) mints `Grazed`
for a curved wall or an apex ruling, never a plane face, so the old case
drove the arm with a reading production does not make; the window
`Kε < r < √(1+K²)·ε` follows from the arm gate, the zero sine and the
in-band cosine. I did not try to build the body. The arm should stay: it
is a typed refusal on a reading the type admits, and making it
`unreachable!` on an unshown derivation would trade a refusal for a panic.
An unpinned arm with an open issue is acceptable to me; the issue has no
`priority` or `cost` line where its neighbours carry them.

**Cm-3. One dispatch written three times.** BY-INSPECTION, `sure`.
`match glue.verdict() { Some(verdict) => verdict.used_on(x, y), None =>
glue.unread_use_on(x, y) }` stands at `mod.rs:2570`, `mod.rs:2612` and
`ops.rs:6484`. The fence wanted the glue to hand out no use, and the price
is the same four lines at each actor, which is why the register counts
three sites where the act is one. It is also what E4 and E13 mutate one
copy of at a time.

## What holds

- **U1, as far as the lane's list goes.** Each of my delta mutants has a
  red twin in `mutants-second-pass.txt` (D-A, D-C, D-E, D-G, D-J), and the
  rows that red them are the ones I would expect; read, not re-planted.
  The glue row asserts both seats' `read_over` and the region against
  `glue_extent`'s ball, with a guard that the ball is wider than the
  pair's. `likely`.
- **U3.** `OneCarrierGlue` has no `used_on`; a use comes from a verdict's
  key check or from `unread_use_on`, and `CarrierUse`'s fields are private
  to `verdict.rs`. The delta read's spelling cannot compile. The gate
  counts the token (3 sites, register equal), the selftest plants the
  chain through `one_carrier_glue()`, and the header names its blind spot.
  I found no spelling outside `verdict.rs` that mints an unread use
  without the token. Still a gate that counts a name; the type now does
  the fencing and the count is a register of sites. `likely`.
- **U4.** No review branch or probe name left under `work/`, `analysis/`
  (the mutant list aside), `scripts/` or the unit's sources; the row
  states each case by how to build it. `sure`.
- **U5, U6.** Both paragraphs are on their rows; `Grounds`; the module doc
  of `one_record.rs` says the act's census mints the token. `sure`.
- **The merge.** The resolution in `parallel_face_rows.rs` keeps the
  base's cut of the corner-arm assertion and this unit's `SectorReach::of`.
  Nothing of this unit names `sector.arm`, a bound's `real` field or the
  four departure forms: the lint and test jobs compile it. The row is
  still named "…where its mid-side corner reads flat" with the assertion
  that read it flat gone; that is the base's cut. `likely`.
- **Hosted run 47514639332**: complete, failure; every job green but
  `test (kernel)` and `gate ok`. In `test (kernel)`, doc-tests green.
  Step 13: `sweep::all … a_flush_union_at_the_session_boxs_wall_holds` at
  1e-12, the same `EndpointEnd` escalation as on the last head. Step 15
  (68 selected, 66 passed): `offer_rows::every_offered_tolerance_…` with
  the same line, and `square_search` at seed `0xbaf115afcd1ba365`, 1
  mismatch. None reads as this PR's: the shapes are the ones main's issue
  files record and none is a key check. BY-INSPECTION, `likely`; I ran
  none on this head or its base.

## NOTE

- **"The same deltas as before" is not literal.** `an_unresolved_divider`
  now differs 4 → 20 on its three cells where it was 2 → 10: the new base
  doubled that row's walk and the helper multiplies it. The other two rows
  are as before. Still the edit and nothing else, by the arithmetic. `sure`.
- **No decision moves**: nothing in this pass's production diff changes an
  arm. The three dispatch sites call what `used_on` called. `likely`.
- **The body's count "35 distinct definitions"** against its own header
  "six … are the same text as one of this pass's and were run once": I
  counted 38 result lines in `mutants-second-pass.txt`. Not reconciled.
  `unsure`.

## Did this pass mint a fresh instance of what it closed?

One, and a mild one: the actor's row closes "a row on a helper beside the
actor" for one of the helper's two arms, and the other arm's row is still
on the helper (E2). The gate still counts a name, with the fence now in the
type. No re-export walks round the fence that I could find.

## Style (Q1, Q3, Q5, Q6 exercised)

- **Q1.** Cm-3, the dispatch three times. `sure`.
- **Q3.** `the_result_lowering_…` asserts through `should_panic(expected =
  "is no use on")`, the prefix all three of the glue's panics share; here
  the only panic on its path is the helper's, so it holds today. `likely`.
- **Q5.** `unread_use_on`'s doc says "None for a read glue, whose uses are
  its verdict's": every caller must therefore branch on `verdict()` first,
  and a caller that forgets gets `None`, which two of the three callers
  turn into a panic and the mint's own row cannot see. `likely`.
- **Q6.** The `wall_graze` arm's deferral has a file; the two
  `shell_witness` survivors are recorded on a row as the base's gap, with
  the base count that shows it. Both scheduled. `sure`.
