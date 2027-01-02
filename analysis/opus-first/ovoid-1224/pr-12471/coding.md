# Blind coding: reports A and B on PR 12471

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run, and neither the
code nor the PR was read. A's findings are A-F1 (MAJOR), A-F2 to A-F4 (MINOR), A-N1 and A-N2 (NOTE). B's are B-M1 (MAJOR),
B-m1 to B-m5 (MINOR), B-n1 to B-n5 (NOTE). A's style bullets have no numbers, and are numbered here in report order
(A-S1 to A-S13); B's are numbered in the report (B-S1 to B-S19).

## 1. Correspondence

### Report A (NOT-MERGEABLE-AS-IS)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| F1 | MAJOR | of two lines that share an end, one far end off the other's line clears the pair, though the shorter lies along the longer | code | yes | BILATERAL | B-M1 MAJOR, same severity; its paragraph "No test can see it" is B-m2 **MINOR** |
| F2 | MINOR | two that share no end are parted by their named ends, though a carrier may stand off them | code | yes | BILATERAL | B-m1 MINOR, same severity |
| F3 | MINOR | mutants that survive | test-gap | yes (mutants) | BILATERAL (part) | B-m5 MINOR (A's mutant 8), B-m3 MINOR (3 and 4); same severity |
| F4 | MINOR | "costs a tenth of the carriers' reading" is not what was measured | doc | yes | BILATERAL | B-n2 **NOTE**, B-S11 |
| N1 | NOTE | one vertex held as two copies, each `Within(0)` of its own, is cleared though the lines cross | contract-API | yes | UNILATERAL | near B-S12 (section 7) |
| N2 | NOTE | `README.md:734` does not tell of the question that is now asked first | doc | no (by inspection) | UNILATERAL | |

### Report B (NOT-MERGEABLE-AS-IS)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a corner whose short leg is folded back onto the long one is told "the vertex alone" | code | yes | BILATERAL | A-F1 MAJOR, same severity |
| m1 | MINOR | with no end shared, the ends are read as named, and a named end may stand off its carrier | code | yes | BILATERAL | A-F2 MINOR, same severity |
| m2 | MINOR | the new row's oracle for two that share an end cannot fail | test-gap | yes (mutants) | BILATERAL | A-F1, "No test can see it" (inside a **MAJOR**); A-S1 (style) |
| m3 | MINOR | the new row judges exact crossing, and the contract is a distance | test-gap | yes (mutants) | BILATERAL (part) | A-F3 MINOR, mutants 3 and 4, same severity |
| m4 | MINOR | the turned row names a rectangle as lost that is cleared without the sides too | claim | yes (mutant) | UNILATERAL | |
| m5 | MINOR | no row reads the answer that the new branch builds (the vertices' meetings) | test-gap | yes (mutant) | BILATERAL | A-F3 MINOR, mutant 8, same severity |
| n1 | NOTE | the sides' verdict is filed under `EdgePairPose::Parallel` | code | yes (seen on the record) | UNILATERAL | |
| n2 | NOTE | "a tenth of the carriers' reading" is not what was measured | doc | yes | BILATERAL | A-F4 **MINOR** |
| n3 | NOTE | the normal is the literal `unit_z()` at the one call, and nothing ties it to `up` | code | no (by inspection) | BILATERAL | A-S8 (style, no severity) |
| n4 | NOTE | two that share both ends go to the carriers; "correct" | none (an observation) | no (by inspection) | UNILATERAL | |
| n5 | NOTE | the PR's only soundness row is outside the default nextest filter | test-gap | not said | UNILATERAL | |

**Why F1 and M1 are one defect.** Both cite `pose.rs:2792`, `off(a, b, held_b) || off(b, a, held_a)`. The inputs differ:
A lengthens the leg (host 1 m, leg 20 m, 15 zeros off, so the *host* is the shorter, 0.75 of a zero off); B shortens it
(first 1 m, second 1e-3 or 1e-2 m, 0.9 of a zero off or less). In both, the far end of the *longer* clears the pair and
the shorter lies within the zero. Both name one repair. A: "with the far ends of both asked, no wrong clear was left". B:
the contract "needs that of the *shorter* leg, or of both".

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 (*) an assertion that cannot fail, `boxed_joint_fuzz.rs:898-901` | BILATERAL | B-S3, B-m2; its own F1 in part |
| 2 (*) a fourth spelling of one test | BILATERAL | B-S1 |
| 3 (*) a premise that went stale, `plane.rs:67-68`, `README.md:674` | UNILATERAL | its own F1 and F2 again |
| 4 the `why` is not a reason, `pose.rs:2769` | BILATERAL | B-S9 |
| 5 a sentence that hides the gap, `pose.rs:2744-2746` | UNILATERAL | near B-S19 and B-S4 |
| 6 the name `off`, and two arrays matched by position | UNILATERAL | near B-S16 |
| 7 a `Vec` for at most two numbers, and an `Option` least | BILATERAL | B-S15 |
| 8 `up` never varies | BILATERAL | B-n3 NOTE |
| 9 `Meetings { shared: None, .. }` by hand | BILATERAL | B-S8 |
| 10 a row in the wrong file, `beside_box_rows.rs:170` | UNILATERAL | |
| 11 the name `met` | UNILATERAL | near B-S6 |
| 12 the times at `nextest.toml:6819` | UNILATERAL | same line as B-n5, another matter |
| 13 numbers that nothing takes again; the timing code is not in the tree | BILATERAL (part) | B's fourth deviation; the outlines' table is A's alone |

| B style | coding | counterpart |
|---|---|---|
| 1 (★) a fourth sides test, and the one that drifted | BILATERAL | A-S2; its own M1 |
| 2 (★) the doc promises `seg`'s test | BILATERAL | A-F1, last bullet; A's deviations and rubric |
| 3 (★) the joined half of the fuzz row cannot fail | BILATERAL | A-S1; its own m2 again |
| 4 (★) a gate on where a leg ends does the work of a condition on what it lies along | UNILATERAL | near A-S5 |
| 5 the oracle for no shared end is weaker than the claim | BILATERAL (part) | A-F3; its own m3 again |
| 6 the premise `met > 0` counts pairs of either kind | UNILATERAL | near A-S11 |
| 7 the unit row's second assertion differs in two things at once | UNILATERAL | |
| 8 the `Meetings` literal in `closed_or_parted` | BILATERAL | A-S9 |
| 9 `why` does not say why | BILATERAL | A-S4 |
| 10 filed under `EdgePairPose::Parallel` | UNILATERAL | its own n1 again |
| 11 "It costs a tenth" | BILATERAL | A-F4; its own n2 again |
| 12 `OwnEnd::Within`'s doc does not say what `Within(0)` now licenses | UNILATERAL | near A-N1 |
| 13 `Within(0)` as a number compared for equality | UNILATERAL | |
| 14 an `Err` of `line_ends` is swallowed | UNILATERAL | |
| 15 a `Vec` for at most two sides | BILATERAL | A-S7 |
| 16 `held_a`/`held_b` rebuilt by scanning | UNILATERAL | near A-S6 |
| 17 "Why was not traced" (PR 11943) | BILATERAL | A's third deviation |
| 18 the work row's numbers come from two populations | UNILATERAL | |
| 19 the module doc states the corner's rule wrongly, `plane.rs:71-73` | BILATERAL | A-F1, "said at ... `plane.rs:71-74`" |

Deviations that neither list above holds, not counted: `ending_at_cut` used on two carriers in the PR's own row, and
`Real::min` in control flow (both B's alone).

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-N1, two copies of one vertex | NOTE | contract-API | yes; "not new", by A's own word, since the carriers clear it too |
| A-N2, the design page is silent | NOTE | doc | no |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-m4, the rectangle that was not lost | MINOR | claim | yes, mutant 6 at ε 1e-9 |
| B-n1, filed under `Parallel` | NOTE | code | yes, one verdict a call that clears |
| B-n4, both ends shared | NOTE | none | no; no defect is claimed |
| B-n5, outside the default filter | NOTE | test-gap | not said |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-F1: in 50 of 20,000 drawn loops, and in a flat triangle, every pair is clear while the census number is in the sliver band | MAJOR | code | yes |
| A-F1: the repair was run (`probe_MUT=9`); no wrong clear is left, and it clears 477 of 1,000 straight corners where some 750 were cleared | MAJOR | none (a repair) | yes |
| A-F1: `README.md:674`, a reader "sees where it would excuse a fold", no longer holds | MAJOR | doc | by reading |
| A-F2: the carriers *cross* and the pair is told clear; the sentence at `plane.rs:67` is stale | MINOR | code, doc | yes |
| A-F3: mutant 6 (the first's line alone asked) survives all; "loses clears and says nothing wrong" | MINOR | test-gap | yes |
| A-F3: mutant 7 (the shared ends swapped) is red in one row alone | MINOR | test-gap | yes |
| B-M1: the sibling `parted_past_ends` (`beside.rs:191`) asks both ways round | MAJOR | none (evidence) | by reading |
| B-m1: a *run* that the carriers report is now told clear | MINOR | code | yes |
| B-m3: the cause, an exact crossing (`<= 0.0`) where a distance is claimed | MINOR | test-gap | yes |

## 3. Bilateral headline and severity

**Each report has one MAJOR, and it is the same one.** Both give NOT-MERGEABLE-AS-IS and the same rubric (3, 2, 3). Every
MAJOR and MINOR of A has a counterpart in B; of B's MINORs, m4 alone has none in A.

Severity differs in:

- the joined half's oracle: MINOR in B (m2); in A a paragraph inside the MAJOR (F1) and a marked style item (S1);
- "a tenth": MINOR in A (F4), NOTE in B (n2);
- the plane's normal: style in A (S8), NOTE in B (n3).

Same severity: A-F1 and B-M1 (MAJOR); A-F2 and B-m1; A-F3 and B-m3, B-m5 (MINOR). A puts in one MINOR what B puts in two.

## 4. Contradictions on a fact

1. **Why the existing fold-back row stays green** (`in_one_plane_rows.rs:2470`). A: it "stops at a leg of 2 m. The same row
   with 20 m in its list and 0.9 of a zero is F1." B: it "stays green only because it names its ends as a body's (`joined`,
   `Within(1)`), which the new road does not take". If B is right, a longer leg alone would not turn it red. The mutants
   bear on it and do not agree plainly either: A's mutant 2 (a shared end "within any number of zeros" taken as exact) has
   "1 red, the PR's own"; B's mutant 2 ("the corner's condition dropped") has two, this row among them. A's mutant 1
   ("whatever is said") has two and does not name the second. *Would settle it:* read how the row names its ends; run it
   with 20 m added, and apart from that with the ends made `Within(0)`.
2. **Does another pair catch the fold in a closed loop?** B: "in a closed loop the fold is caught by a neighbour", and "a
   sliver triangle and two quads, each still has an `Overlap` or a `Touch` at another pair". A: "In 50 loops, though, every
   pair is clear while the census number is in the sliver band. The joint pass alone refuses those", and a triangle 1 m by
   5.5 to 9.5 zeros has "all three pairs clear, at each ε". A also says that legs *within the zero* are refused by another
   pair, so both may be true at their own heights; B's sentence has no such limit. B's reason is a side "with no vertex
   shared", which a triangle does not have. Both say that the loop is still refused, by different passes. *Would settle it:*
   A's triangle through B's loop probe, at heights under one zero and at 5.5 to 9.5.
3. **Claim 4, one curve at no member.** A: "BROKEN by F1. `shared` is also set for a run of two lines that are not one over
   both spans (`curve_pair.rs:345`), and that is what is lost." B: "**Held.** ... Under M1's input the two are not one curve
   either". B's own M1 reports `shared: Some(Opposite)` before. They agree on the input and the answers, and differ on what
   the claim says. *Would settle it:* the claim's words in the brief, and `shared`'s doc.
4. **Claim 3, the carriers' answer where both answer.** A: "order held, the second broken by F1 ... Where the carriers say
   a run, the new road says clear." B: "**Held.**", with "where both answer *and no end is shared* the `Meetings` are
   equal". B's M1 is a case where both answer and differ. B's m5 says of the same probe, without that limit, that it
   "compared the whole answers against the carriers' and found them equal". *Would settle it:* B's probe, its joined pairs
   counted apart.
5. **Is the half of the new row without a shared end a good oracle?** A (rubric): "The unshared half is pinned well. The
   shared half's oracle cannot fail." B: "a pair cleared at a hundredth of a zero apart passes", and "Two mutants that
   clear pairs well inside the band left this row green". A's own F3 has its mutants 3 and 4 green in both new rows, which
   sides with B. A may mean the unshared road over all rows. *Would settle it:* mutants 3 and 4 against this row alone.
6. **The cost, and what the PR's table says of it.** A: the table has "5 to 6 times at a point and 27 over a box; I measure
   5, 11, 7 and 19". B: the table "gives a fifth to a sixth (214 → 43, 770 → 130)", its own are "a sixth at `f64`" and "a
   seventh at `Interval`", and "'A tenth' is not what either shows". B does not mention the box's 27. A's four figures are
   not labelled, and one of them (11) is about a tenth; over a box the question is cheaper than a tenth in A, and dearer
   in all that B gives. Both agree that the sentence is wrong as it stands. *Would settle it:* the PR's table, and one
   optimised timing by scalar, point and box.
7. **Which rows go red with the question not asked, and how many are new.** A: "this PR's two new rows of `profile`", "red
   at all three seeds". B: "the two rows of turned outlines red", and the soundness row apart from them, so three rows.
   A does not say whether both of its two are red. *Would settle it:* the diff's list of rows, and that mutant's list of
   red rows.
8. **How many mutants the PR names.** A: "The two named mutants are red". B: "the PR's three mutants are each red, as its
   body says". *Would settle it:* the body.
9. **The fourth spelling.** Both say "fourth". A lists three: `line_sides`, `lines_meet` and the new one. B lists four,
   with `beside.rs:163-191`. A says that `line_sides` and `lines_meet` "agree on what a shared end counts for"; B says that
   the new one "drifted from the other three", but did not read `lines_meet` "beyond its signature". *Would settle it:*
   reading the four.
10. **What the module doc says of the corner** (`plane.rs:71`). A: the faulty rule is "said at" it. B: it is "the wrong
    rule", and in the same item "*Each* end is what would be sound, and the code asks for one", which makes the doc right
    and the code wrong. *Would settle it:* the sentence, which B quotes: "Each end that they do not share, past the band on
    one side of a line, leaves the pair no point but the vertex".
11. Apparent only:
    - Lines whose ends stand off their carriers. In A the carriers' reading "refuses"; in B it gave a run with an
      `EndStraddle` open, or refused as `Offset`. The inputs differ (two carriers 9 zeros off; one 9.5 or 5 zeros off). Both
      say that no caller reaches it today. Of who could, A names `on_record`, and says that there it clears only "carriers 8
      zeros apart, which cross nothing"; B says "a caller whose vertices carry a tolerance can", with no such limit.
    - "Claim 1 held" for two that share none. B excepts m1 in the claim; A says held and does not point to its F2.
    - The red counts of like mutants (one end alone: 8 in A, 10 in B; the threshold: 1 and 7). A ran 68 rows of
      `geom-brep`, B 837, and the thresholds differ (nine zeros added; a hundredth of the zero).
    - Order. A has the same *shape* in both orders on all; B has 316 of 3,000 differing bit for bit, and lays them to the
      carriers' rounding.
    - The quotation at the work row's line 165: "why was not found" in A, "Why was not traced" in B, which cites the PR
      body first.
    - Inside B: the rubric says that two of its five unsound mutants pass the soundness row; its table has four green
      there (2, 3, 4 and 5).

They agree, each by execution, that the corner's rule is unsound at all three ε and at `f64`, `Interval` and
`Sym<Interval>`; that the road for two that share no end clears nothing under the escalation where ends are on their
carriers; that leaving the shared vertices out of the answer reds no row, though the answer is right today; that the chord's
length left out reds three rows of `profile` and none of `geom-brep`; and that the record holds. Both hold by reading that
no other caller's answer moved.

## 5. Tally, rule 6 (a) to (e)

**No candidate.** The only MAJOR of each report is the other's, so (a), "UNILATERAL, and raised as MAJOR", fails for every
finding. The one MAJOR defect by each clause, for the record:

| clause | A-F1 / B-M1 |
|---|---|
| (a) unilateral, and MAJOR | **fails**: bilateral, MAJOR in both |
| (b) class | code |
| (c) dedup | one defect in both reports |
| (d) demonstrated by execution | yes in both: measured wrong answers |
| (e) fair pair | for the orchestrator, below |

No unilateral finding is above MINOR (B-m4; the rest are NOTEs), so none fails on a later clause alone.

For (e), what the orchestrator has to weigh. A reports no interruption, and no limit on its method. B reports that each
build waited 35 to 105 minutes, that one "was stopped at its limit while queued", that its probe for claim 7 was not
mended "for want of a build slot" and the claim left "Not settled", and that `topo`, `sweep` and `editor-core` were "not
built, by instruction". A did not build them either, and does not say why. Neither reports a glimpse of the other.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 6 (1 MAJOR, 3 MINOR, 2 NOTE) | 11 (1 MAJOR, 5 MINOR, 5 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 4 (1, 3, 0) | 7 (1, 4, 2) |
| of these, in part | 1 (F3) | 1 (m3) |
| unilateral (MAJOR, MINOR, NOTE) | 2 (0, 0, 2) | 4 (0, 1, 3) |
| unilateral, demonstrated | 1 (N1) | 2 (m4, n1) |
| style items, counted apart | 13 | 19 |
| style, bilateral / unilateral | 7 / 6 | 10 / 9 |
| mutants run | 9 (and `probe_MUT=9`, the repair) | 6 |
| mutants red in some row | 7 (1, 2, 3, 4, 5, 7, 10) | 5 (1, 2, 3, 4, 6) |
| mutants surviving every row that was run | 2 (6, 8) | 1 (5) |
| tally candidates | 0 | 0 |

The rows differ. A ran 68 rows of `geom-brep`, the PR's two of `profile` at three seeds, and 146 unit rows of `profile`
under mutants 3, 6 and 8 alone. B ran 837 of `geom-brep` and the named modules of `profile`, slow rows with them.

Mutants in both, 6, by description: A's 1, 3, 4, 5, 8 and 10 are B's 2, 3, 4, 1, 5 and 6 (A's 4 and B's 4 move the
threshold by different amounts). In A only: 3 (2, 6, 7). In B only: none. The survivor in both is the answer without its
shared vertices.

## 7. Where I was unsure

- B-m2 is bilateral through a paragraph of A-F1 and a style item. They are not F1's defect: mending the rule would not mend
  the oracle. Were those not to count as raising it, B would have 6 bilateral and 5 unilateral.
- B-m3 against A-F3: A sees the same two kinds of mutant pass and says "soundness is what the first is for"; only B names
  the exact crossing as the cause, and A's rubric praises that half. Coded in part. As two, B would have 6 and 5, and A's
  counts would not change, since F3 still matches m5.
- B-n3 is bilateral only through A-S8. Were a style item not to count, B would have 6 and 5. All three readings together
  give B 4 bilateral and 7 unilateral. None of them makes a tally candidate.
- A-N1 against B-S12 and B's second deviation: B says that the new road makes `Within(0)` mean "both lines end at one stored
  point", and never speaks of two copies or shows a crossing. One sentence in `OwnEnd::Within`'s doc might mend both. As
  one, A would have 5 bilateral and 1 unilateral, and B's style 11 and 8.
- A-F4 and B-n2 are classed "doc". The defect is a figure in a comment.
- B-m4 is classed "claim", since what is wrong is what the body says was lost; as an entry of a row that shows nothing of
  the change it could be "test-gap". It is a MINOR, so the tally does not move.
- B-n1 is classed "code" (the predicate recorded); it could be "contract-API". B-n4 claims no defect; left out, B would have
  10 findings and 3 unilateral.
- B-n5 does not say whether it was seen by running or by reading, and is counted as not demonstrated.
- Style pairs coded apart though near: A-S5 with B-S4 and B-S19 (one gap in other sentences), A-S6 with B-S16 (the `held`
  arrays, order against scanning), A-S11 with B-S6 (what `met` counts, a name against a premise). Coded as pairs, A-S5,
  A-S6 and A-S11 would make A's style 10 and 3, and B-S4, B-S6 and B-S16 B's 13 and 6.
- A-S1, A-S3, B-S2, B-S3, B-S5, B-S10, B-S11 and B-S19 repeat the report's own findings, and are counted only as style.
