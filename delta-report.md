# Delta read of PR 8242 (`oneround/verdict-use`) at `d9978c2d6e30016d43bd8170c25905557444613d`

The fix pass for the reviews of `87b91da018`, read on the frozen head `d9978c2d6e` (fixes end at `997bfacac5`; the PR's base is `10905a9713`, merged in). The PR's diff is `git diff 10905a9713 d9978c2d6e`: 41 files, +1836/−487. Everything I built ran in a worktree at exactly `d9978c2d6e` (and, for the base, at exactly `10905a9713`), each checked with `git rev-parse` before use.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The unit still moves no decision that I could find: topo's per-test tallies, re-run here, are the lane's to the unit, and the three tests that differ differ by their edits and nothing else. W2, W4, W7 and the hosted run stand as claimed. What does not stand is the pair of sentences "every surviving mutant has a row" and "each check has a row that reds when it is taken out": seven mutants of mine pass topo's whole profile, three of them the mirror of one on the lane's list (the other seat, the other arm, the other reading). The fixes owed are rows or struck sentences, not code.

## Disclosures

- **A glimpse of another lane.** The PR's own work row at this head (`work/oneround/a-uses-mint-…md`, which I was asked to read for W6) names `oneround/verdict-use-review-2` and the names of five of its probe rows. I read those names there and nothing else of that lane; I fetched no branch but the frozen sha.
- **A premise of the dispatch.** The message says the tallies are "at 1e-6 and 1e-12". `tallies.txt` and `run-tallies.sh` are at 1e-9 and 1e-12; 1e-6 is where the lane ran its own rows (PR body, "Checks").
- **A mistake of mine, caught.** My first topo meter run put base and head in one target directory, and the head run executed the base's binary (4680 tests, the base's count). I discarded it and re-ran the head in its own directory (4690). The figures below are from the second.

## Executed, and only read

| What | Tree | Result | Judged against |
|---|---|---|---|
| topo `ci` profile, whole | `d9978c2d6e` | 4690 passed | the PR body's 4690 |
| fourteen mutants of my own (`review/delta/mutants-delta.py`, `review/delta/region-of-a-re-read-mutant.patch`), topo `ci` whole for the survivors and for the census one, the 828 `boolean::` rows for the other kills | `d9978c2d6e` | 7 survive, 7 killed (table below) | "every surviving mutant has a row" |
| three spellings planted past the gate, compiled, gate and selftest run (`review/delta/gate-plants.patch`) | `d9978c2d6e` | gate green on all three | W3 |
| the committed meter on topo at 1e-9, per test (`tally.py` as committed) | `10905a9713` against `d9978c2d6e` | 4036 tests both run, 44 810 564 / 44 810 718, 3 tests differ | the lane's row for 1e-9: identical to the unit |
| the two slow-set hosted reds, at seed `0x5f3383bbbd80cb24` | `10905a9713` | both red, same messages (1 mismatch; the 5.5e-9 margin) | the hosted log |
| sweep's hosted red at 1e-12 | `10905a9713` | red, the same `EndpointEnd` escalation (enclosure `[0, 1.3642420526593924e-12]` on edge 11) | the hosted log |
| leftovers sweep for W2 (`ReadOn|read_on|RecordLineage|MemberRecord|Reading::(Used|Unread|Across)|restated_unread|reading that decided|read_by`) over `crates scripts docs demos` | `d9978c2d6e` | none of the removed items remains | W2 |

**Only read:** the lane's 14 mutants (definitions read, none re-planted as written); sweep, editor-core and step-import tallies; topo at 1e-12; the hosted job log, step by step, doc tests included; the PR body, once; the two work rows; the E0603 doc tests (hosted log: `ok`). `boolean/mod.rs`, `ops.rs` and `census.rs` at the fix's hunks only.

## The mutants

| Mutant (mine) | The lane's nearest | Topo |
|---|---|---|
| key check: seat 0 drops "a face read over" | both seats drop it | **survives** (4690 of 4690, with the five below) |
| key check: seat 1 drops "a face read over" | 〃 | killed, 2 rows |
| key check: seat 0 drops the record | both seats drop it | killed, 1 row |
| key check: seat 1 drops the record | 〃 | killed, 2 rows |
| `used_on_every_moved_face`, the `Operand::A` arm checks the decided pair only | the `Operand::B` arm | **survives** |
| a given pair's use is restated whether or not its faces resolve | none | **survives** |
| `wall_graze`'s escalation arm (`rules.rs:651-653`) made `unreachable!` | none (W5) | **survives** |
| `shell_witness`: mixed orientations between two shells not seen (`:319`) | none | **survives** |
| `shell_witness`: the mutual check ignores orientation (`:415`) | none | **survives** |
| a verdict re-read over the moved closure holds the pair's ball as its region | the region replaced everywhere | **survives** (run alone, 4690 of 4690) |
| `glued_use` never swaps to A-then-B; `read` records the moved faces on the wrong seat; a given pair's orientation flipped; the curved census reader keeps opposed pairs | — | each killed |

## Findings

### MINOR

**d1. The fix for the first review's MAJOR pins one seat. DEMONSTRATED (surviving mutants), sure.** `verdict.rs` `used_on`; `ops.rs:6481`. With the first seat's membership test dropped, and separately with the act's `Operand::A` arm checking the decided pair alone, every row passes. The rows that were added (`a_verdict_is_no_use_on_an_unread_face…`, `the_act_takes_no_verdict_read_over_fewer_faces_than_it_moves`) build one fixture, in which the brick is kept and the prism's side moves, so the unread face is always on the second seat and the act's moving side is always B. A glue that keeps B moves A's closure (2 of 179 sampled tokens in the first review did). The row's "Red where the key check drops 'a face read over'" is true of both seats together and of the second, not of the first. This is the half-fix the style lane names: the instance closed, the class (each seat, each arm) not swept.

**d2. Two sentences of the PR body are false, and W1 with them. DEMONSTRATED, sure.** "Each check has a row that reds when it is taken out" and "Every 'Red where' sentence in these rows was planted": d1's two, and the given arm's one check (`verdict.rs:225`, that both faces resolve), have no row. The lane's list is 14 mutants red; it does not say how the list was drawn, and three of my survivors are the mirror of one on it.

**d3. The reworked gate is passed by the same shape as before, and by two it cannot see by design. DEMONSTRATED (compiled, gate and selftest green), sure.** (a) `GluedPair::given_as(f, g, GivenDecision::Rest).one_carrier_glue().and_then(|glue| glue.used_on(…))`, written anywhere under `boolean/`, mints a reading-less use with no `given_unread` token: the counted site is again a helper (`one_carrier_glue`), as `OneCarrierGlue::used_on` was in the first review. The counts file says four acts use the record; the gate's header says "`given_unread` is the only way any code builds a reading-less record", which is true and is not what the gate needs to be true. (b) A second constructor inside `verdict.rs` (`impl From<bool> for OneCarrierGlue`, building `Glued::Given`) and (c) a `CarrierUse` constructor inside `verdict.rs` are uncounted; (c) is exactly what the lane's own `mutants.py` writes (`from_aligned_for_mutant`). The module fence is real for everything outside `verdict.rs`; W3's "no spelling mints an unread use past the gate" is not. The spellings the first review planted are all caught now.

**d4. W5: the cut unpins an arm. Survivor DEMONSTRATED at the head; that it was pinned before, BY-INSPECTION; sure.** The cut case called `wall_graze` with a grazed reading whose sense does not read and asserted the typed escalation; it was the only row to reach `wall_graze`'s own `map_err(… Escalated …)` (`rules.rs:651-653`), and the meter shows it gone (`enters_material` Zero 16 → 0 in that test). `a_plane_face_too_short_to_read_its_sense_escalates_its_zero` pins rule (a)'s arm (`rules.rs:365`), a different site that refuses first. With `wall_graze`'s arm made `unreachable!`, topo's profile is green. Likely the arm cannot be reached in production (rule (a) reads the same sense before any reading reaches `wall_graze`); then it is dead code with a doc, and the PR body's "the arm it reached is pinned through `apply_rule_a`" names another arm.

**d5. The region a re-read verdict holds has no row. DEMONSTRATED (surviving mutant), sure.** W8 says "`region == pair_extent` asserted". It is, for the pair reading (`verdict_rows.rs:66-69`). A verdict read over the moved closure that holds the pair's ball instead of the ball it consumed passes every row; the glue row checks `read_over` and not `region`. The lane's region mutant replaces the region everywhere, so the pair row kills it.

### NOTE

- **n1. The three topo tests differ by their edits and nothing else (my run, 1e-9).** Lone-vertex: +3 `sector_arm`, +3 `sector_reflex`, the star walk the row now makes. `a_grazed_walls`: −16 `enters_material` Zero, −16 `enters_material_arm`, −16 `split_sector_coplanar` Zero, −8 `fixture_split_normal` (the cut case: 8 planes, 2 sides) and +90 `sector_arm`, +90 `sector_reflex` (30 readings, a three-sector star each). `an_unresolved_divider`: +8 of each of three, the helper's star. The sum is the 154 the totals differ by. Sure.
- **n2. Hosted run 47481288209, step by step.** Steps 1 to 12 green (three whole-workspace passes at default ε, 14047 each); step 13 red at 1e-12 on sweep's `a_flush_union_at_the_session_boxs_wall_holds` alone; step 15 red on the two topo slow-set rows, 66 of 68 passing; step 16, doc tests, green, the three compile-fail rows `ok`. None of the three red tests is in a file the PR touches. The two topo ones I reproduced on `10905a9713` at the hosted seed. The sweep one I reproduced on `10905a9713` at 1e-12, with the hosted message. No red is this PR's, sure.
- **n3. W2 holds.** Nothing in the tree reads or promises the removed items. One residue in prose: `one_record.rs`'s module doc still opens "The deciding reading mints a `OneRecord`" three paragraphs above the struct doc's "Minted by the act's own census", and the README clause keeps the base's "The deciding reading mints a token". Unsure it matters; it is the base's sentence.
- **n4. W4 holds.** The E0603 rows pin exactly what they say: either name made public compiles and reds them, either name removed raises another code and reds them. They have no passing twin and need none. The public surface is as stated; four functions and five doc tests that were public at the base are gone from it, disclosed in the body.
- **n5. W8's "written once" is twice.** `GlueClass::one_carrier` and `GlueClass::aligned` are one table and its inverse, by hand, beside `carrier_relation`, `SameCarrier::relation` and `CarrierUse::fixture`. And the fix mints a namesake: `enum Glued` in `boolean/mod.rs:1688` (`OneCarrier { verdict, kept }`) and `enum Glued` in `verdict.rs:184` (`Read(verdict)`), two types of one name in one engine holding the same verdict. Likely to confuse; style.
- **n6. `mutants.py` would land on main with the lane's container path in it** (`root='/home/user/cad/crates/topo/src/'`), and plants a helper into `verdict.rs` for two of its mutants.
- **n7. The key check's doc now says what it does not check**, and the row carries the probes. The "orientation read before any check" list (the census's readers, `GluedPair::class`, `charts_agree`) is in the PR body and not on the row, as the body says.
- **n8. The shell_witness survivors are the base's logic** (the unit changed what is compared, not whether a row sees it); likely unpinned before this unit too. Recorded because the unit edited both lines.

## Did a fix mint what it closed?

- A gate with a counted helper: yes, again (d3 (a)).
- A row whose premise excludes the failing case: three (d1 twice, d5).
- A removed promise restated elsewhere: no; one stale sentence (n3).
- A visibility fence a re-export walks around: no. `pub(in crate::boolean) use` is the only re-export, and the E0603 rows hold it.
- A second spelling: the two `Glued` enums (n5).

## Style

Questions exercised: Q1 (the namesake, the two tables), Q2 (the gate header's "only way" beside what the gate needs), Q3 (by planting), Q5 (the PR body's two sentences, the split's "arm it reached"), Q6 (the cut case: a deviation disclosed with a replacement that is not one). Q8 on `verdict.rs` whole; not on the largest files. Q4 and Q7: nothing new.

Ratings, against the first review's: idiom and structure 4/5 (the unread data is gone and the fence is real); test quality 3/5 (fourteen kills that hold, seven mirrors that do not); doc honesty 3/5 (the key check's limits are now said; two body sentences and one "arm" are not true).
