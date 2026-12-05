# Blind coding of PR 8242: report A against report B

Coded from `A.md` and `B.md` only. No other file, no git, no repository code.

## Headline

- **Verdict A:** APPROVE-WITH-FIXES. **Verdict B:** APPROVE-WITH-FIXES.
- **Counts A:** 1 MAJOR, 9 MINOR, 10 NOTE, 12 Style. **Counts B:** 1 MAJOR, 9 MINOR, 10 NOTE, 17 Style.
- **Bilateral headline:** Both reports find that no decision moves and that the evidence for the new checks is weak in the same places: no row pins any actor's check, the lineage row passes a wrong-arena key, the reading-less gate is bypassable, the key check cannot tell a body or a stale use, the item-0 shapes will be rebuilt, and the README token clause and the PR body's merge sentence are false of the frozen head. They differ in where the MAJOR sits: B's MAJOR is the bundle of seven surviving mutants, most of which A files as MINOR (A m1, A m7) or Style (A S5), while A's MAJOR is a gap in the key-check row (the "a face read over" half) that B never planted, and B's bundle holds a different gap in the same row (seat 1) that A never planted.
- **Tally candidates: 2**, one each way (A M1's membership half; B M-1's part M7). Both rest on one judgement call; under the alternative coding in the coder's notes the count is 0.

## Correspondence table

"Dem." = DEMONSTRATED by execution per the report; "insp." = BY-INSPECTION.

| # | Underlying defect | A id(s), severity | B id(s), severity | Coding | DEMONSTRATED by | Class |
|---|---|---|---|---|---|---|
| 1 | Key-check row leaves the membership conjunct of `used_on` ("a face read over") unpinned: every negative case also wears another record | M1 (MAJOR), first half | none (B planted the complementary mutant M8, "ignores the record", and found it red) | UNILATERAL (A) | A: mutant B survives topo's whole `ci` profile on the frozen head; A's added row is red under it | test-gap |
| 2 | Key-check row leaves seat 1 of `used_on` unpinned: all three negative cases fail on seat 0 | none | M-1 part M7 (MAJOR) | UNILATERAL (B) | B: mutant M7 survives all 4664 | test-gap |
| 3 | The glue row's key-check assertion has no teeth; its "Red where the use's key check passes a face the verdict was not read over" is false | M1 second half (MAJOR), repeated as m8 (b) (MINOR) | S-4 (Style): the `is_some()` cannot fail where `read_over` holds | BILATERAL, severity differs (MAJOR/MINOR vs Style) | A (mutant B leaves the row green); B insp. | doc / claim |
| 4 | `fan::meeting` takes the use without `on`: no row red | m1 (MINOR) | M-1 part M1 (MAJOR) | BILATERAL, severity differs | both (A in one five-site mutant; B alone) | test-gap |
| 5 | `recl_sectors` takes the use without `on`: no row red | m1 (MINOR) | M-1 part M2 (MAJOR) | BILATERAL, severity differs | both | test-gap |
| 6 | `of_result` checking the decided pair only: no topo row red; no topo Boolean runs the check over a moved closure | m1 (MINOR), S9 (Style) | M-1 part M4 and the MG bullet (MAJOR) | BILATERAL, severity differs | both; A alone also ran MG against sweep (15 red at `of_result`'s `unreachable!`) | test-gap |
| 7 | `glued_use` / `settled` check unpinned; "a failed check never skips" has no row | m1 (MINOR), with C3 "a failed check panics, never skips. Unpinned: m1" | M-1 part M10 (MAJOR); `settled` named, not mutated | BILATERAL, severity differs | both (A dropped the check at both sites; B turned the panic into `None`) | test-gap |
| 8 | The one `should_panic` row calls `CarrierUse::on` directly: it pins the helper and no caller, against its own doc | m1 (MINOR) | M-1 first bullet (MAJOR) | BILATERAL, severity differs | both (follows from rows 4, 5) | test-gap |
| 9 | `face_alignment`'s `star.vertex`/`sector.face` check has no row | S5 (Style), "every caller reads the reach of the sector it reads … no row would notice" | M-1 part M9 (MAJOR) | BILATERAL, severity differs (Style vs MAJOR) | B (M9 survives). A insp.: its mutant A did not cover this site | test-gap |
| 10 | Lineage row cannot tell a member's key from the accumulation's | m7 (MINOR) | M-1 part M6 (MAJOR) and m-7 (MINOR) | BILATERAL, severity differs | both (surviving mutant) | test-gap |
| 11 | Lineage answers a set; kept and retired not told apart | m7 tail (MINOR, unsure) | m-7 (MINOR), silent deviation "item 4" | BILATERAL, same severity | neither (insp.) | contract-API |
| 12 | Reading-less gate passes ordinary spellings (turbofish, `OneCarrierGlue::Given{..}.used_on`, `Reading::Unread` unqualified or as a function, hand-built `ReadOn`) | m2 (MINOR) | m-1 (MINOR) | BILATERAL, same severity | both (planted, compiled, gate green; A six spellings, B three plus two by inspection) | code (gate) |
| 13 | `OneRecord::retiring` / `Retired::read_by` check nothing; crate-wide token constructors | n3 (NOTE), m2 (e)(f) | m-1 last bullet, m-8, S-3, S-14 | BILATERAL, severity differs (NOTE vs MINOR/Style) | A partly (m2 plants); B insp. | contract-API |
| 14 | `of_result` records a given pair's restated use as `Reading::Used` (16 of 179 sampled tokens) | m3 (MINOR) | none | UNILATERAL (A) | A (instrumented) | code |
| 15 | `ReadOn` has two seat orders at its two producers; its records are operand keys, not the token's | m4 (MINOR) | none (S-1 is about `ReadOn`'s open fields only) | UNILATERAL (A) | A (instrumented for the Boolean; insp. for the run) | code |
| 16 | `used_on` identifies no body or frame: passes another body with the same keys | m5 (i)(ii) (MINOR) | m-2 (MINOR) | BILATERAL, same severity. A's (i), a seated reading used at rest, is a second probe of the same defect that B lacks | both (probes) | contract-API |
| 17 | A `Copy` use kept past a record's move passes `on` | m5 (iii) (MINOR) | m-3 (MINOR) | BILATERAL, same severity | both (probes) | contract-API |
| 18 | One face on both seats is a use | C2, no id (probe "self pair") | n-6 (NOTE) | BILATERAL | both | contract-API |
| 19 | Item 0's reading (kept seat with no faces) cannot be used or recorded by the two-face shapes built here | m6 (MINOR) | m-6 (MINOR) | BILATERAL, same severity | B for the use (probe); A insp. | contract-API |
| 20 | `SameCarrier`'s doc promises a one-seat reading no code makes; module doc at odds with type doc | S4 (Style) | m-6 tail (MINOR), S-9 (Style) | BILATERAL, severity differs | neither | doc |
| 21 | PR body says the branch merged `ce5c177e96`; the frozen head has not | m8 (a) (MINOR) | m-9 (MINOR) | BILATERAL, same severity | both (`git merge-base --is-ancestor`) | claim |
| 22 | `[topo.one-record.token]`: "the reading that decided it" is false at the head | m9 (MINOR) | m-8 (MINOR) | BILATERAL, same severity. A cites `Unread` and the given-pair `Used`; B cites `Unread` and the unchanged "read once" sentence | neither (insp.) | doc |
| 23 | Whether that clause was ever ratified | m9 tail | n-7 (NOTE) | BILATERAL (A ran `git log -S`, found none; B did not run it) | n/a | claim |
| 24 | Readers that still act from `verdict.aligned()` or a bool (census's three readers, `GluedPair::class`, `of_result`'s `charts_agree`, the merge) | n6 (NOTE) | none | UNILATERAL (A) | neither | claim |
| 25 | Readers that act from the glue's key set with neither verdict nor use (`verified_one_carrier`, `reduce`, `sectors`, `CoverSide::On`, `rest_contacts`); the PR's table omits them | none | m-4 (MINOR) | UNILATERAL (B) | neither | claim |
| 26 | A shell is kept on one pair's use; the tables read `aligned()` for no particular faces | n5 (NOTE), S6 (Style) | m-5 (MINOR), silent deviation "item 2" | BILATERAL, severity differs (NOTE vs MINOR) | neither | contract-API |
| 27 | C4 "no input reaches the panics" holds by construction, without the census | n1 (NOTE) | n-2 (NOTE) | BILATERAL (agreement, not a defect) | neither | claim |
| 28 | Failed-check message wrong for a `Given` pair | n2 (NOTE) | none | UNILATERAL (A) | neither | code |
| 29 | Compile-fail rows stay green while one field stays private (`E0451`) | n4 (NOTE) | n-4 (NOTE); B adds the `E0308` row and "no compiling twin" | BILATERAL | neither (B ran the doc tests, 8 pass; A read the hosted log) | test-gap |
| 30 | Scalars the generic verdict admits; no sentence for `Probe` | n7 (NOTE) | n-3 (NOTE) | BILATERAL. The two contradict on a fact: A says `Probe` is not `ScalarLanes` (no mint), B says it is (`within_band.rs:365`, the door mints) | neither | doc |
| 31 | `SameCarrier::region()` has no reader, production or test | none | n-3 sub-item (NOTE) | UNILATERAL (B) | neither | test-gap |
| 32 | C11: `of_result` uses a Zero on fragments, against the letter of the base's sentence | n8 (NOTE) | n-5 (NOTE) | BILATERAL | neither | doc |
| 33 | Hosted run: two reds, both the base's at the run's seed; row times near the 0.25 s bar | n9 (NOTE) | C12 section, n-8 (NOTE) | BILATERAL | both (reproduced on the base) | claim |
| 34 | PR body's "rows this diff does not touch" is not how the step chose them; body compares at another run's seed | none | C12 section, no id | UNILATERAL (B) | n/a | claim |
| 35 | The four `analysis/` files would land | n10 (NOTE) | n-10 (NOTE) | BILATERAL | n/a | doc |
| 36 | What the meter cannot see (key decisions, cancellation across tests, first-meter worker loss) | C1 section, no id | n-1 (NOTE) | BILATERAL. A re-ran the committed meter on sweep and step-import (0 cells, 0 per-test buckets differ); B re-ran nothing. B alone says a worker outliving its test is still lost in run 2 | A (meter re-run) | claim |
| 37 | PR body's "4652 tests" against the head's 4660 | executed table, silent deviation | counts header | BILATERAL | both | claim |
| 38 | "The fix mints the defect": `ReadOn` is a use with open fields; the verdict is held twice per pair | S1 (Style), C5 | S-1, S-2, S-3 (Style) | BILATERAL | neither | code (structure) |
| 39 | Orientation-to-class mapping written by hand several times | S2 (Style) | S-2 (Style) | BILATERAL | neither | code (structure) |
| 40 | `CarrierUse`'s doc and `run_token`'s doc say a run is "a use restated"; it is a `ReadOn` literal | S3 (Style) | S-6, S-8 (Style) | BILATERAL | neither | doc |
| 41 | An invariant argued in prose at the panic sites and kept by callers' shape only | S5 (Style) | S-10 (Style), M-1 "the class" bullet | BILATERAL | see rows 4 to 9 | doc / test-gap |
| 42 | `CarrierUse::fixture` states uses on default keys | S6 (Style) | S-5 (Style), silent deviation "cost note" | BILATERAL | neither | test-gap |
| 43 | `run_token` documents a `Stale` it cannot reach | S7 (Style) | S-7 (Style) | BILATERAL | neither | doc |
| 44 | Measurements with no guard at the claim site | S8 (Style): 21k sector faces, tallies, "two production sites" | S-16 (Style): the gate's count only | BILATERAL in part (the gate count); A's other two are A only | neither | claim |
| 45 | `#[expect(dead_code)]` on write-only data nothing checks | S12 (Style) | S-11 (Style) | BILATERAL | neither | code (structure) |
| 46 | `Copy`/`Eq` premise gone, citers swept (clean) | S10 (Style) | none | UNILATERAL (A) | neither | n/a |
| 47 | PR body's length as evidence | S11 (Style) | none | UNILATERAL (A) | neither | claim |
| 48 | `census.rs` doubled braces left from the old `match` | none | S-12 (Style) | UNILATERAL (B) | neither | code (style) |
| 49 | `read` clones `sides` in a closure that runs once | none | S-13 (Style) | UNILATERAL (B) | neither | code (style) |
| 50 | `settled(a, b)` now takes operands it was not built from | none | S-15 (Style) | UNILATERAL (B) | neither | contract-API |
| 51 | Split test helper walks its star at the witness band, takes the reach at the row's band | none | S-17 (Style), n-1 sub-item | UNILATERAL (B) | neither | test-gap |
| 52 | Silent deviation: S-9 asks that the mint take the normal from the reach; built is a star and index plus a panic | Spec deviations, silent | none | UNILATERAL (A) | neither | contract-API |
| 53 | `engine-leaves.counts` 143 to 142 (down, no defect) | m9, in passing | n-9 (NOTE) | BILATERAL | n/a | n/a |

## Tally candidates

Two under the primary coding. Each MAJOR and each part of a bundled MAJOR:

**A M1, first half ("The key check's 'a face read over' half has no row"): TALLY CANDIDATE.**
- (a) Unilateral and MAJOR: yes. B never mentions the membership conjunct; B's key-check mutants are M8 (ignores the record, red) and M7 (seat 1, survives).
- (b) Class: test-gap. Yes.
- (c) Dedup: counted once; kept distinct from B's M7 (see coder's note 1, the deciding judgement).
- (d) Demonstrated by execution: yes. Mutant B survives topo's whole `ci` profile on the frozen head (1 red of 4665, the row A added for it).

**A M1, second half (the glue row's "Red where" sentence is false; also A m8 (b)): not a candidate.** Fails (b): a doc/claim finding. It also fails (a) under the primary coding, since B S-4 says the same row's use assertion cannot fail.

**B M-1, part M7 (`used_on` checks the first seat only): TALLY CANDIDATE.**
- (a) Unilateral and MAJOR: yes. It is a part of B's one MAJOR; A never mentions seat 1.
- (b) Class: test-gap. Yes.
- (c) Dedup: counted once; kept distinct from A M1 (coder's note 1).
- (d) Demonstrated by execution: yes. M7 planted alone leaves all 4664 green.

**B M-1, parts M1 and M2 (`fan::meeting`, `recl_sectors` without `on`): not candidates.** Fail (a): bilateral with A m1 (MINOR), which A demonstrated with its own mutant.

**B M-1, part M4 (`of_result` checks the decided pair only): not a candidate.** Fails (a): bilateral with A m1 and A S9.

**B M-1, part M10 (`glued_use` answers `None` on a failed check): not a candidate.** Fails (a): bilateral with A m1 and A's C3 line "a failed check panics, never skips. Unpinned: m1".

**B M-1, part M9 (`face_alignment` drops its check): not a candidate.** Fails (a): A S5 names the same invariant at `parallel_face.rs:196-199` and says no row would notice it break. This is the nearest miss on B's side beyond M7 (coder's note 2): it passes (b), (c), (d).

**B M-1, part M6 (lineage takes the accumulation's key): not a candidate.** Fails (a): bilateral with A m7 (MINOR), demonstrated by both.

## Unilateral findings, A only

MAJOR
- M1, first half: the membership half of the key check has no row. Demonstrated. (Tally candidate.)

MINOR
- m3: "A token records a given pair's restated use as `Reading::Used`". Demonstrated (instrumented, 16 of 179 tokens). Code.
- m4: "`ReadOn` means two different things at its two producers, and its keys are not the token's". Demonstrated for the Boolean, by inspection for the run. Code.

NOTE
- n2: the failed-check message is wrong for a given pair.
- n6: what still acts from the verdict or a bool (census's three readers, `GluedPair::class`, `of_result`'s `charts_agree`).
- n10, sub-item: `apply-meter.py` anchors on one line of `k_stats.rs`.
- C1, no id: the committed meter re-run on sweep and step-import shows the first meter lost exactly the worker-thread tallies (about 1.6% and 1%), alike on both sides. B says it does not know how many.
- m5 (i), sub-probe of a bilateral finding: a seated reading is a use on the bodies at rest.

Style
- S10 (clean sweep of the `Copy`/`Eq` premise), S11 (length as evidence), S8's first two measurements.

Silent spec deviations A lists that B does not
- S-9's letter (the mint takes a star and index, and panics).
- Item 3: a given pair's reading recorded as a read one (m3).
- Evidence owed for MG: A says the half MG needs has no row; B records MG as "Red, as claimed".

## Unilateral findings, B only

MAJOR (part of the bundle)
- M-1 part M7: seat 1 of the key check is unpinned. Demonstrated. (Tally candidate.)

MINOR
- m-4: "Four readers still act on glued faces from the glue's key set, with neither a verdict nor a use, and the PR's table does not list them." By inspection. Claim.

NOTE
- n-3, sub-item: `SameCarrier::region()` has no reader anywhere.
- n-3, sub-item: `Probe` is `ScalarLanes`, so the door mints a `SameCarrier<Probe>` (contradicts A n7).
- n-4, sub-items: the `E0308` row is green on a first-argument mismatch too; no compile-fail row has a compiling twin.
- n-1, sub-item: a worker outliving its test is still lost in the committed meter, more rarely.
- C12, no id: the red step chose the two rows as rows of the diff; the body compares the fuzzer at another run's seed.

Style
- S-12 (doubled braces), S-13 (clone in a once-run closure), S-15 (`settled` takes operands), S-17 (test helper reads at two bands).

Silent spec deviations B lists that A does not
- Item 2 met by two actors only (A has the content as n5 but lists the shell as a reported deviation).
- The cost note's roughly 30 fixture sites: no fixture states a verdict.

## Per-report record

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR / MINOR / NOTE / Style | 1 / 9 / 10 / 12 | 1 / 9 / 10 / 17 |
| Idiom and structure | 3/5 | 3 |
| Test quality | 2/5 | 2 |
| Doc and comment honesty | 2/5 | 3 |
| Executed or only read | Executed | Executed |

**A executed:** topo's whole `ci` profile (4660 pass; 4665 with its five rows); mutants A (five actor sites at once), B, MG and C; MG against sweep's `ci` profile (15 red of 3031); six gate plants, compiled; probe rows (seat, moved image, self pair, stale use) and one row to keep; token instrumentation over 40 rows; the two hosted reds on the base at the hosted seed; the committed meter on sweep and step-import at two tolerances; the gate, its selftest and `engine-leaves.sh`; `git merge-base`. Did not run doc tests, `demos/`, topo or editor-core tallies.

**A's disclosure:** its review branch already existed at a post-freeze merge (`f707483bf`), so its first cargo runs were on that merge. It re-ran the topo profile, mutants A, B, MG, MG against sweep and its probes at the frozen head. Mutant C, the gate plants, the token instrumentation and the gate scripts ran on the merge only; A states the PR's 36 files are byte-identical between the two trees.

**B executed:** topo's whole `ci` profile (4664 pass with its four probe rows); ten mutants, each alone, against all of it (seven survive, three red); four probe rows; the gate, its selftest and three planted spellings; the compile-fail doc tests (8 pass); the hosted run's job log; the two hosted-red rows on head and base at the run's seed; `git merge-base`. Did not re-run any tally, ran nothing in sweep, editor-core or step-import, did not compile `demos/`.

**Spec deviations, reported by the author (per A):** glued faces not split before the actors; `carried` became a use's mint; `VerifiedGlue.one_carrier` holds the verdict or a given orientation; a shell kept on one pair's use; sweep and step-import tallies are first-meter figures; the token's reading and the lineage have no reader; the test merge door's `Reading::Unread` is not counted.

**Spec deviations, SILENT (per A):** item 6 has two reading-less spellings and a counted helper four acts call; item 3's "own reading" is wrong for a given pair; S-9's letter; the MG row's missing half; the body's 4652.

**Spec deviations, reported by the author (per B):** glued faces not split; `carried` became a use's mint; `VerifiedGlue::one_carrier` is a record, not an actor; the shell holds one pair's use; first-meter tallies; the use's mint, "minted only from a use" and item 5 are the other row's.

**Spec deviations, SILENT (per B):** "never a skip" has no row; item 2 met by two actors; item 4 built as a relation to a set; item 6's gate counts two of more spellings; the cost note's fixtures state no verdict; the body's merge statement.

## Coder's notes

1. **A M1 against B M-1 part M7 (decides the tally).** Both are surviving mutants of `used_on` at `verdict.rs:146-152` against the same row, and both reports call their finding "half" of the key check. I coded them as two defects because the halves differ. A deletes the face-membership conjunct and keeps the record comparison. B drops seat 1 whole and keeps seat 0. Neither report mentions the other's axis, and a fix for one need not kill the other's mutant. Alternative coding: one defect, "the key-check row under-pins `used_on`", BILATERAL at MAJOR in both. Under it both candidates fail (a) and the tally is **0**.

2. **B M-1 part M9 against A S5.** I coded this BILATERAL because A S5 quotes the `parallel_face.rs:196-199` invariant and says no row would notice it break. A's support is weak: the mutant it cites (mutant A) did not touch that site, and its mutant C at the split mint tests a different thing. Alternative coding: UNILATERAL (B). M9 then passes (a) to (d) and the tally rises by one, to **3** (or to 1 if note 1's alternative is also taken).

3. **B M-1 part M10 against A m1.** A removed the check in `glued_use` and `settled`; B changed the panic to `None`. Different mutants at one site. I coded BILATERAL because A's C3 states "a failed check panics, never skips. Unpinned: m1". Alternative: UNILATERAL (B), tally plus one.

4. **A M1's second half against B S-4.** A says the glue row's "Red where" sentence is false; B says the row's `is_some()` cannot fail. I treated these as one defect (the row's use assertion has no teeth on the key check). If they are kept apart, A's second half is unilateral but still excluded by (b) as a doc/claim finding. No tally change.

5. **A n6 against B m-4.** Both say the PR's sweep of actors is incomplete, but their lists of sites are disjoint (verdict or bool readers against key-set readers). I matched by site, as in note 1, so each is unilateral. Alternative: one BILATERAL finding (NOTE against MINOR), which removes B's only unilateral MINOR. No tally change.

6. **Severity inversion.** The ground B rates MAJOR (rows 4 to 10) A rates MINOR or Style, and A adds a mitigation B could not see (sweep kills MG at `of_result`). A's own MAJOR is the one key-check gap B did not plant.

7. **Unnumbered content.** A's C1 and C2 sections and B's C12 section carry findings without ids (rows 18, 34, 36). I recorded them and gave them no severity; none is MAJOR, so none bears on the tally.

8. **Factual disagreements between the reports**, recorded and not resolved: whether `Probe` is `ScalarLanes` (row 30); whether the MG evidence owed is met (A: half missing; B: red as claimed); the doc-honesty rating (2 against 3).
