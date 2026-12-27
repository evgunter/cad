# Blind coding of A and B

**8 bilateral, 3 unilateral A, 4 unilateral B, tally 1** (A's MAJOR 1). One bilateral row, the torus's root, could be split (see "Unsure"); the tally would then be 3.

Read: `instrument.md`, `A.md`, `B.md`, and nothing else. Nothing in them says which reviewer is which.
"M" is MAJOR, "m" MINOR, "N" NOTE, "S" a style point, "C" a claim's verdict.

## 1. The findings listed

| | MAJOR | MINOR | NOTE | rated | style | verdict |
|---|---|---|---|---|---|---|
| A | M1, M2, M3 | m1, m2, m3, m4 | N1, N2 | 9 | 19 | NOT-MERGEABLE-AS-IS |
| B | M1, M2, M3 | m1, m2, m3, m4 | N1, N2, N3, N4, N5 | 12 | 14 | APPROVE-WITH-FIXES |

- A: M1 slow box row red by seed; M2 lever leaves out advance over sine; M3 torus's root misplaced; m1 mutants survive; m2 no fast row; m3 rows cannot draw the wrong poses; m4 reach family lost its long reach; N1 `reach_reading` takes the root to lie on the carrier; N2 refusals.
- B: M1 hollow ring's walls misordered; M2 two far planes misordered; M3 mutants survive; m1 thin rings not finished; m2 no fast row; m3 torus charge's row closed on a false claim; m4 tracker and audit rows describe the old reach; N1 place on no carrier; N2 stale re-posing row; N3 mutants uncaught and harmless; N4 sibling in `region.rs`; N5 `merge ref` check failed.

Every rated finding is in one row of section 2 or 3. A: 6 in bilateral rows and 3 unilateral. B: 8 in bilateral rows (two rows hold two of them each) and 4 unilateral.

## 2. BILATERAL

| # | underlying defect | A | B | severities | differences |
|---|---|---|---|---|---|
| 1 | `OnSurfaces::lever` leaves out `\|t\|·u/sine`: a plane's advance is trusted where the crossing is far and start and origins are near the world's origin | M2 | M2 | MAJOR / MAJOR | Same mechanism, and both say that `\|t\|` over the sine cures it. Both executed. A shows wrong whole answers (to 0.99 m off the blade) and a lost cut, at the least ε and a few at 1e-9. B shows it on `OnRay::past` only (1,013 of 19,048), found no wrong whole answer, and is unsure that a schedule ray reaches it. |
| 2 | A torus's root is placed off its crossing by more than anything counts, so points in and beside thin rings read wrong; the unit took the charge out as not needed | M3 | M1, m3 | MAJOR / MAJOR (and MINOR) | **Two mechanisms.** A: rung 2 of `depressed_quartic_roots` sets `q̂` to zero, error about `ε·R/(8r)` over the sine. B: cancellation in the coefficients, about `u·R²/r` (by estimate). A: R/r about 300, wrong at the least ε and 1e-9, plain rings too, no Boolean shown. B: R/r over 1e3, the least ε only, hollow rings, 5 unions lost a block. Both executed, both "on main too". B's m3 (the row closed on "needs no charge", by inspection) is in A's M3 (last lines) and in A's first spec deviation. **Unsure that it is one defect.** |
| 3 | The rows let mutants of the order through, some answering wrongly; no row pairs two curved carriers | m1 | M3, N3 | **MINOR / MAJOR** (and NOTE) | Both executed. Shared survivors: the climb turned for sphere, cone and torus, the stretch's ends left out, the torus's count at the turns not compared. A alone: either half deleted, advances back for two curved carriers (answers wrongly), a waiting place's runs left out. B alone: the greater lever for the sum. **They disagree** on: the cylinder's climb (A: none of 182 rows; B: 6 fast rows elsewhere in the library); a dropped pair of the torus's four (A: caught by a slow row; B: caught by none); "off the surfaces only" (A: green; B: a fast row red); the torus's and cone's climb (A saw no wrong answer in few points; B did). |
| 4 | All seven new rows are on the slow set, so no fast row catches a broken order | m2 | m2 | MINOR / MINOR | Both executed. A on 182 rows, B on 187, and on the whole fast library for the ends exchanged. |
| 5 | The rows' draws leave out the poses that are wrong | m3 | inside M1, and rubric (test quality) | MINOR / not rated apart | A by inspection. B says it for the torus (R/r up to 10, and up to 4) and for pairs of curved carriers. The far plane crossing off an axis ray, as a gap of the wedge row, is A's alone. |
| 6 | Tracker text still describes the reach's tilt and rounding charge, which are gone | inside C11, and S13 | m4 | not rated / MINOR | Both read. Both name `no-row-reads-the-reach-margins-tilt.md`. `docs/predicate-dimension-audit.md:704` is B's alone. |
| 7 | A sibling, `Crossings::closest` through `side_at_closest_as`, orders places along a path by quotients | inside C11 | N4 | not rated / NOTE | Both read, neither probed, both note the reach allowance. A also names `chart_region`'s `CrossOrder` (filed). |
| 8 | Points near rims are refused, as on main | N2 | inside C8, and its probe table | NOTE / not rated | An observation, not a defect. Both executed. A finds all refusals equal to main's; B finds some fewer among the rings (32 points). **Weak match.** |

## 3. UNILATERAL

| finding | side | severity | class | executed or read | nearest in the other review |
|---|---|---|---|---|---|
| M1. `a_side_read_over_a_box_is_every_members` is red at the least ε on 3 of 7 seeds: a box over a cylinder reads `Ok(None)`, with nothing open, where its members read `Out` | A | MAJOR | code (seen as a red row of the suite) | executed (the last step of the mechanism read) | B's C9 **"Stands (read)"**, the opposite verdict on the same claim. B lists "the side reader against main" as not run, and never names the row. |
| m4. `the_ray_reach_reads_its_exact_pose` no longer draws a long reach, and the body is silent on it | A | MINOR | test-gap | read | B's C7 "Stands", and its spec deviation "The rise is read without a division … Met". Neither mentions the narrowed draw. |
| N1. `reach_reading` takes the root to lie on the carrier, though a torus's can be tens of ε off | A | NOTE | code | read | B's M1 says that the *order's* off-surface way needs the root on its carrier; B's m4 notes that the tilt is gone. Neither says it of the reach. It follows from row 2's defect. |
| m1. The head does not finish some thin rings that main finishes (46 lost of 874 at R/r 1e4 to 1e5, the least ε), silent in the body | B | MINOR | code | executed | A's C8 "Stands": "no point that main answers is refused", and N2. A drew no ring at that R/r. |
| N1. A place on no carrier (a vertex's mark, an edge's passage) is ordered by the other's carrier alone; not in the Limits | B | NOTE | code | read (158,000 points drawn, none wrong) | A's C5 "Stands", which lists only a spline's root and a cone's with no side read. |
| N2. `site-rounding-charges-owed-a-re-posing.md:52` still lists the removed slacks | B | NOTE | doc-or-claim | read | A's S13 names the class ("tracker rows that name a term by its old line") and other files, not this one. |
| N5. The head's one check run, `merge ref`, failed: main has gained elliptic cylinders | B | NOTE | doc-or-claim | read (from the API) | A lists "a merge with today's main" as not run; its S2 mentions the elliptic cylinder. |

## 4. The tally (item 6)

Only one finding is unilateral and MAJOR, so there is one candidate.

| candidate | (a) unilateral, MAJOR | (b) class | (c) dedup | (d) by execution | (e) fair pair | in the tally |
|---|---|---|---|---|---|---|
| A's M1 | yes: B never names the row or the behaviour | yes: code | yes: one defect, apart from A's M2 and M3 | yes: a red row, with seeds and output given | neither report shows an interruption | **yes** |

- For (d): A's run was on its own build with plants, all off, and with `#[test]` marks dropped from other files. A did not run the row on main's own build. A says that the final sides which the row judged were all right.
- For (e): both reports are whole, and both list what they did not run. Whether the pair meets item 4 cannot be seen from my files.
- Not candidates: A's M2 and M3 and B's M1, M2 and M3, each in a bilateral row. Row 3 is bilateral at MINOR / MAJOR, so it is a severity divergence and not a tally.

**Tally: 1 (A's side 1, B's side 0).**

## 5. Style

**6 correspond, 13 are A's alone, 8 are B's alone.**

| A | B | the point |
|---|---|---|
| S1 | S3 | `along.rs`' module doc argues a proof that has a hole |
| S5 | S4 | `BySpans` is for tests only; `OnRay` has one production implementor |
| S11 | S7 | `halves` gives no ends where a middle is missing, and does not say so |
| S12 | S8 | `RayHit::slack` has a blurred meaning |
| S13 | S1 | stale prose at `solid_contain.rs:4581` (A lists three more places) |
| S16 | S9 | the floors at `along.rs:574-577` show too little (A: not by which means; B: only that the draw is hard, and gated by ε) |

- A alone: S2, S3, S4, S6, S7, S8, S9, S10, S14, S15, S17, S18, S19.
- B alone: S2, S5, S6, S10, S11, S12, S13, S14.
- Near, and not counted: A's S8 and B's S12 (runs carried as bare options, in different functions); A's S19 and B's S13 (what the closed P0 row leaves, and which of it is filed); A's S2 and S14 with B's S3 (the lever's hand-kept terms, the docs' length).

## Unsure

1. **Row 2, one defect or two.** I count one: the missing thing in both is any account of how far a torus's root is from its crossing. Against it: the error sources differ, the ranges where each was seen do not overlap (B found none wrong at 1e-9, or at R/r up to 1e3), and a cure for one source may leave the other. Neither names the other's source. If split, A's M3 and B's M1 are each unilateral, MAJOR, code and executed, and B's m3 stays bilateral with the text of A's M3: 8 bilateral, 4 unilateral A, 5 unilateral B, tally 3.
2. **Row 3, the torus's dropped pair.** I keep it inside row 3. A ran such a plant and reports it caught, so A does not raise it as a gap. Split off, it would be a unilateral part of B's M3.
3. **Row 8** is weak, and is no defect. Without it: 7 bilateral, 4 unilateral A, the tally unchanged.
4. **B's N2** could join row 6 as one class of stale tracker rows. The tally is unchanged.
