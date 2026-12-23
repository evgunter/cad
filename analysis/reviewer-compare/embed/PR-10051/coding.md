# Blind coding, pair 10051 (A against B)

"Ungraded" = raised in a mutant list, claim line or aside with no severity of its own. DEMO = demonstrated by execution; INSP = by inspection.

| # | Finding | Coding | Class | A | B | Evidence |
|---|---|---|---|---|---|---|
| 1 | A long part beside a curved trim takes hundreds of pieces up to the whole budget, dearer than main, against the stated cost | BILATERAL | code / doc | MINOR (M1; doc) | MINOR (M1; code, cost) | DEMO both |
| 2 | `trim_low` read from above survives every row | BILATERAL | test-gap | MINOR (M5) | MINOR (M2, 1st half) | mutant DEMO both; wrong clear INSP in A, DEMO in B |
| 3 | The slot row's "red where a stop is dropped" (`feet_rows.rs:301`) is false | BILATERAL | test-gap / claim | MINOR (M3; test gap) | MINOR (M3; doc or claim) | DEMO both |
| 4 | No hosted test run on the head; the body carries no counts | BILATERAL | claim | ungraded (gate) | MINOR (M4) | INSP both |
| 5 | Station's distance not held in the set (`holding` dropped) survives | BILATERAL | test-gap | ungraded (green mutant) | inside M2, MINOR | DEMO both |
| 6 | Vertex stops dropped survives | BILATERAL | test-gap | ungraded (green mutant, "near equivalent") | inside M2, MINOR | DEMO both |
| 7 | Disclosed survivor: one piece at the band | BILATERAL | test-gap | ungraded (green mutant) | inside M2, MINOR | DEMO both |
| 8 | Disclosed survivor: the cone's nearer line / box on both cone forms | BILATERAL | test-gap | ungraded (green mutant) | inside M2, MINOR | DEMO both |
| 9 | Debug panic near a cone's apex (pre-existing) | BILATERAL | code | NOTE (N1) | NOTE (N3) | DEMO both |
| 10 | A clear is good only to within the stop's certified error (both: disclosed, as on main) | BILATERAL | contract-API | ungraded (claim 1) | NOTE (N1) | INSP both |
| 11 | Valid parts past the band still end refused, as on main | BILATERAL | code | ungraded (in M1, M2) | NOTE (N4) | DEMO both |
| 12 | Knobs with no row: `STEEP`, `RUN_STATIONS` (B adds `FEET_PIECES`) | BILATERAL | test-gap | ungraded (two green mutants) | style, likely (S8) | A DEMO; B DEMO for `STEEP`, INSP for the rest |
| 13 | Module's first page names neither the window test nor the feet run | BILATERAL | doc | ungraded (claim 13) | style ★, sure (S1) | INSP both |
| 14 | Bare pairs of lengths with different meanings; a swap compiles | BILATERAL | code | style, sure | style, likely (S5) | INSP both |
| 15 | `of_the_part` restates the condition that chose the set; nothing ties the two | BILATERAL | code | style, sure | style ★, sure (S2) | INSP both |
| 16 | `free`, `side`, `near`: three near-identical doors, `near` being `free` then `side` | BILATERAL | code | style, likely | style ★, likely (S3) | INSP both |
| 17 | `side_of_station` is `witness` under another name | BILATERAL | code | style, likely | style, likely (S4) | INSP both |
| 18 | `feet_rows::read` has its own trim loop, not the caller's | BILATERAL | test-gap | style, sure | style, likely (S12) | INSP both |
| 19 | `Option<Option<_>>` twice, each with a lint exception | BILATERAL | code | style, likely | style, sure (S9) | INSP both |
| 20 | The doc of `by_feet` is longer than the function | BILATERAL | doc | style, likely | style, unsure (S11) | INSP both |
| 21 | The measured counts in that doc have nothing that re-takes them | BILATERAL | doc | style, likely (same item as 20) | style, sure (S7) | INSP both |
| 22 | "A band or two off" misstates where the dear zone starts: tens of thousands of bands | UNILATERAL A | doc | MINOR (in M1) | - | DEMO |
| 23 | The stated cost bound leaves out the stop count (160-gon, 15.3 s against 6.1 s) | UNILATERAL A | doc | MINOR (M2) | - | DEMO |
| 24 | The box of the feet, second set of `feet_of`, switched off survives | UNILATERAL A | test-gap | MINOR (M4) | - | DEMO |
| 25 | Prose made stale: `clearance.rs:710`, `cell_region.rs:779`, `:823`, `:966`, five open tracker rows | UNILATERAL A | doc | MINOR (M6) | - | INSP (`:779` DEMO) |
| 26 | `stop_clear` is now asked of `apart` too, so the near-gap telemetry records a margin that is not a stop's own | UNILATERAL A | code | NOTE (N2) | - | INSP |
| 27 | `within_by_surface` builds `near_piece`'s value inline | UNILATERAL A | code | style, sure | - | INSP |
| 28 | The closed tracker row still reads as a plan | UNILATERAL A | doc | style, likely | - | INSP |
| 29 | One stop left out (last; also first) survives; the last gives 10 wrong answers on the probe | UNILATERAL B | test-gap | - | MINOR (M2, 2nd half) | DEMO (no wrong verdict for the first) |
| 30 | Near set read at half its reach survives | UNILATERAL B | test-gap | - (lists it as red) | inside M2, MINOR | DEMO (no wrong verdict) |
| 31 | The window clear now precedes the boundary's `InBand`, so a verdict can move within ε | UNILATERAL B | code | - | NOTE (N2) | INSP |
| 32 | `cell_region.rs:850-878` says four surfaces need no reach check; the code applies one to all | UNILATERAL B | doc | - | style, unsure (S6) | INSP |
| 33 | Row names and docs in `part_distance.rs` still speak of "the projection" as a reading | UNILATERAL B | doc | - | style, likely (S10) | INSP |

Judgement calls:
- **A's M1 is split into 1 and 22.** Both reports measure the dear part beside a curved trim, at different gaps (A at 1.3e-4 to 1e-3 of the radius, B at 1 to 3 bands). Only A says the stated range is wrong. Kept whole, M1 is bilateral and 22 goes.
- **B's M2 is split into 2, 5 to 8, 29 and 30**, one row per surviving guard. The guards in 5 to 8 and 30 take M2's MINOR, though B could show no wrong verdict for them.
- **29 and 30 are unilateral although A names related mutants.** A has "only the first arc" dropped, and the near set at half reach, red in `cell_region`'s rows and in no feet row, so it raises neither as a gap. If those lines count as a mention, both are bilateral. See contradictions 1 and 2.
- **11 is bilateral on a general reading.** A says of its own parts that they are refused and that main refuses them too; B gives a count and another example.
- **25 is kept as one row** (five sites, one class, all A's). 25 and 33 are both stale prose, at different places, so they are two defects.
- **24 and 8 are different mutants**: the box off altogether, against the box on both cone forms.
- **Folded into 4**: B alone adds that the branch conflicts with main. It is a state of the branch, not a defect of the head.
- **Not coded**: what either report only says it did not test (closed surfaces, posed windows, `Interval` bodies).

## Counts

| | Total | MAJOR | MINOR | NOTE | style |
|---|---|---|---|---|---|
| Bilateral | 21 | 0 | 8 | 3 | 10 |
| Unilateral to A | 7 | 0 | 4 | 1 | 2 |
| Unilateral to B | 5 | 0 | 2 | 1 | 2 |

33 findings. Bilaterals are counted at the higher severity given. Rows 1, 2 and 3 are MINOR on both sides; 4 to 8 are ungraded against MINOR; 9 is NOTE on both; 10 and 11 are ungraded against NOTE; 12 and 13 are ungraded against style; 14 to 21 are style on both.

## Tally candidates

**None qualifies.** Neither review raised a MAJOR, so every finding fails (a). Narrow misses:
- **29 (B's M2, 2nd half)**: unilateral, test-gap, demonstrated with wrong clears under the mutant. Fails (a) on severity alone.
- **24 (A's M4)**: unilateral, test-gap, surviving mutant. Fails (a) on severity.
- **30 (in B's M2)**: unilateral, test-gap, surviving mutant. Fails (a) on severity, and A has the mutant red.
- **22, 23 (A's M1 in part, M2)**: unilateral and measured. Fail (a) on severity and (b) as doc-only.

(d) asks for "a surviving mutant gone red"; neither report shows a new committed row turning 24, 29 or 30 red. B's probe catches 29.

(e): neither report records an interruption or truncation. A leaves twelve body rows without a verdict under its own 25 s cap. Whether either reviewer's method was relaxed (item 4) is not in the reports, so that half of (e) is unchecked.

## Contradictions of fact

1. **Near set at half its reach**: A, "red in `cell_region`'s rows only"; B, "green on every row". B's rows are the 23 of `feet_rows` and `part_distance::rows`; A also ran `cell_region`'s. B's "every row" is then too wide.
2. **First stop dropped**: A, "Dropping only the first arc is red in `cell_region`'s own rows and in no feet row"; B lists "the first stop left out" as green on every row, and says of one stop left out that "no committed row is red". Same likely cause; the mutants may also differ (first arc, first stop). A did not report dropping the last.
3. **The apex panic's tracking**: A, "already on main and tracked" (it names the row); B, "Not this PR's; worth a row".
4. **The apex panic, head against main**: A, main "panics at 4 of 20 placements and this head at 2 of the same 4"; B, "base panics on the same parts". Different samples; B does not say whether base panics on more.
5. **How much dearer than main**: A, "up to 3 times main's time on some of these parts"; B, "~6–8 s in a debug build, where main handed it on in ~0.4 s" (whole read 13.0 s against 0.42 s). Different gaps, so not a denial, but A's figure understates the worst case B measured.
6. **Where the dear part lies**: A, "a band or two off" is false and "the dear zone starts at tens of thousands of bands"; B puts it "one to three bands off" and says the doc "names this part as 'the dear one'", without questioning the range. A gap in B, not a denial.
7. **Apparent only**: decided by the head and not by main, 1,182 (A) against 30 (B). A compares the readings alone with main's placement capped; B compares whole reads.
8. **Apparent only**: decided by main and not by the head, 16 (A) against 0 (B). A's 16 are the feet run alone, and "the cells then decided every one".
9. **Apparent only**: the rows' trim loop, "a literal 1024 for `RUN_CUTS / 4`" (A) against "1,024 cuts, not the ask's `RUN_CUTS/4` with its seam branch" (B). A treats the numbers as equal; B's point may be only the seam branch.
