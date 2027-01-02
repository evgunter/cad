# Blind coding: reports A and B on PR 12459

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-m1 to A-m6 (its MINOR 1 to 6) and A-n1 to A-n6 (its NOTE 1 to 6). B's are B-M1 (MAJOR), B-m1 to B-m3 (MINOR) and B-n1 to
B-n5 (NOTE). Style items are A-S1 to A-S15 and B-S1 to B-S9, by the reports' own numbers.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | the touch row asks no plane past the wall; a mutant that builds wrong bodies passes it | test-gap | yes (mutant live; 30 wrong bodies in the probe) | UNILATERAL | |
| m2 | MINOR | no geom-brep row holds the side that `conic_bend_side` returns, nor that `Tangent` is charged at `reach` | test-gap | yes (mutants) | BILATERAL (part) | B-m2 MINOR, same severity |
| m3 | MINOR | the long-rim sweep row does not see the side; it holds two volume identities only | test-gap | yes (mutant) | BILATERAL (part) | B-S2 (style, no severity); a clause of B-m2 **MINOR** |
| m4 | MINOR | shallow caps and nicks that a ball builds are refused of a spheroid, against the title | claim | yes | UNILATERAL | near B-M1 (same headline, other defect; section 7) |
| m5 | MINOR | a touch that main refused as undecided ends in `ClassificationInvariant` | code | yes | BILATERAL | B-n2 **NOTE** |
| m6 | MINOR | three docs still argue from the removed witness | doc | no (by inspection) | BILATERAL (part) | B-m3 MINOR, same severity |
| n1 | NOTE | a side may be the edge's minority side outside the caller's premise, which the doc does not state | doc | in part (inspection, with a measurement) | UNILATERAL | near B's claims 1 and 9 (section 7) |
| n2 | NOTE | 139 of 19,955 tied draws are refused though clear | code | yes | UNILATERAL | B's claim 1 points the other way (section 4) |
| n3 | NOTE | unions that the boolean returns and the whole at-rest door refuses: a hair clear of a plane or an edge, other kinds, rods | code | yes | BILATERAL (part) | B-m1 **MINOR** (the rods); B's claim 4, no severity (a hair clear of a plane); near B-M1 (section 7) |
| n4 | NOTE | ten rod answers moved from an undecided reading to `ResultInvalid` | code | yes | BILATERAL (part) | B-n2 NOTE, same severity |
| n5 | NOTE | `Bend::length`'s module sentence is loose | doc | no (by inspection) | UNILATERAL | |
| n6 | NOTE | the body's 206 of 576 against A's 322 of 2,664: agree in kind | claim | yes | UNILATERAL | |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | **MAJOR** | the union of a spheroid and a small plate that it touches is refused by `validate_pseudomanifold`, where a ball's passes; "Every pose above builds at rest" is false | claim, over a behaviour of the code (section 5 (b)) | yes | UNILATERAL | near A-n3 NOTE: same door and same words, another pose (sections 5 and 7) |
| m1 | MINOR | long rods that now build are refused by the validator, `CensusUnsupported` | code | yes | BILATERAL (part) | A-n3 **NOTE**, its last bullet; A's claim 3 |
| m2 | MINOR | no row that reads a circle or an ellipse holds the margin of the exact rise | test-gap | yes (mutant) | BILATERAL (part) | A-m2 MINOR, same severity; A-m3 |
| m3 | MINOR | five places state the bound or the witness that was removed | doc | no (by inspection) | BILATERAL (part) | A-m6 MINOR, same severity; A-S15 (style) |
| n1 | NOTE | the charge can be more than a thin disc is thick; not disclosed | code | yes, on a port and on the head's function; "no body was reached" | UNILATERAL | |
| n2 | NOTE | some refusals are now a later stage's: `ClassificationInvariant`, `ResultInvalid` | code | yes | BILATERAL (part) | A-m5 **MINOR**, A-n4 NOTE |
| n3 | NOTE | a cone's touch off by 1 ε gives `UnrecordedContact`, on main too | code | yes | UNILATERAL | |
| n4 | NOTE | the reds at 1e-6 were not run; `work/green/` has one as red from before | claim | no | BILATERAL (part) | A's "Not executed", first bullet, no severity |
| n5 | NOTE | the closing row and the log disagree on the date | doc | no (by inspection) | UNILATERAL | |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 docs that argue from the old witness | BILATERAL | B-m3, B-S3; its own m6 again |
| 2 `extent` is not read for a conic | BILATERAL | B-S7 |
| 3 the rule's test is not at the rule's layer | BILATERAL (part) | B-m2; its own m2 again |
| 4 `ChargeLever` and `PierceLever` carry one lever | UNILATERAL | B-S4 names `ChargeLever` for another fault |
| 5 sphere-or-spheroid matched twice | BILATERAL | B-S5 (B adds `census.rs:4025`, A the radius spelled two ways) |
| 6 `Toward::cap`'s pair and `Bend::Ball`'s tuple | UNILATERAL | |
| 7 `above` is handed a ratio | UNILATERAL | |
| 8 the touch row's doc promises cases that it does not ask | UNILATERAL | its own m1 and n3 again |
| 9 the slack of 2e-3 at `conic_bend.rs:446` | BILATERAL | B-S6 |
| 10 the thinner sampling at `curvature_arm.rs:505` | UNILATERAL | |
| 11 the long-rim row holds less than the body says | BILATERAL | B-S2; its own m3 again |
| 12 the old-against-new table has no register | BILATERAL (part) | B-m2, last sentence (the oracle "is in the PR's body and not in the tree") |
| 13 `BendBounds::Planar` literals by hand | UNILATERAL | |
| 14 `Sphere(AgainstPlane)` said of a spheroid | UNILATERAL | near B-S9, other sites |
| 15 `conic_bend.rs:45-62`, `:134` still speak of the carrier's bound (A: "unsure") | BILATERAL | B-m3, second bullet **MINOR** |

| B style | coding | counterpart |
|---|---|---|
| S1 a suite of touches with one size of plate | UNILATERAL | its own M1 again |
| S2 the long rim's row asserts only sums | BILATERAL | A-m3 **MINOR**, A-S11 |
| S3 a premise was removed and its citations stayed | BILATERAL (part) | A-m6, A-S1; `cross.rs:1709`, `:2042` are B's alone |
| S4 two radii beside one point | UNILATERAL | |
| S5 sphere or spheroid matched in several places | BILATERAL | A-S5 |
| S6 a slack of 2e-3 against a semi-axis of 0.01 | BILATERAL | A-S9 |
| S7 `extent` is read by one arm in three | BILATERAL | A-S2 |
| S8 empty `impl` blocks | UNILATERAL | |
| S9 "Sphere" where a ball is meant; an unwrapped line | UNILATERAL | near A-S14, other sites |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m1, no plane past the wall in the touch row | MINOR | test-gap | yes, `neg_touch` green; topo's lib rows not run |
| A-m4, shallow caps and nicks | MINOR | claim | yes, balls beside them; on main too |
| A-n1, the unstated premise | NOTE | doc | in part (162 of 12,838 untied draws) |
| A-n2, clear cases still refused | NOTE | code | yes |
| A-n5, `Bend::length`'s sentence | NOTE | doc | no |
| A-n6, the body's counts | NOTE | claim | yes; not a defect |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-M1, a touch on a small plate | **MAJOR** | claim, over code | yes, 13 of 72 drawn up and 81, 70 and 89 random unions; balls beside them, none |
| B-n1, the charge on a thin disc | NOTE | code | yes, on the function; no body |
| B-n3, the cone's touch | NOTE | code | yes, one case; on main too |
| B-n5, the two dates | NOTE | doc | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m2: the sides exchanged, and `Tangent` asked at `along`, pass every geom-brep row; the second passes the sweep rows too | MINOR | test-gap | yes |
| A-m3: under the exchanged sides no built body changes, and the fault surfaces as a refusal | MINOR | test-gap | yes |
| A-m6: `bound_side.rs:103-105` | MINOR | doc | no |
| A-n3: a brick's edge 20 or 1000 ε clear (39 of 48, 39 of 51), not so for a ball | NOTE | code | yes |
| A-n3: a lentil, a waisted body, a boss (27 answers) | NOTE | code | yes |
| A-n4: that it is rods, tilted across the rim, which end in `ResultInvalid` | NOTE | code | yes |
| B-m1: rods refused at ε 1e-9 (24 of 476), and that the class is filed | MINOR | code | yes |
| B-m2: a side told by the curvature alone, with no margin, passes all 25 sweep rows and every conic's unit row | MINOR | test-gap | yes |
| B-m3: `conic_bend.rs:9`, `:38`, `:42` (A has the like only as an unsure style item) | MINOR | doc | no |
| B-n2: eight rods in `ClassificationInvariant`, a second message of it, ten nicks and four corners in `ResultInvalid` at 1e-6 | NOTE | code | yes |
| B-n4: `every_torus_touch...` is on `work/green/` from before | NOTE | claim | no |

## 3. Bilateral headline and severity

**One MAJOR in all, B-M1, with no counterpart coded. Both reports give APPROVE-WITH-FIXES.** All three of B's MINORs have a
counterpart in A, and four of A's six have one in B. What both lead with is that the rows do not hold how the exact rise is
turned into a side (A-m2, B-m2), and that prose still describes what was removed (A-m6, B-m3).

Severity differs in:

- an in-band touch that ends in `ClassificationInvariant`: MINOR in A (m5), NOTE in B (n2);
- new rods that the validator refuses: NOTE in A (n3), MINOR in B (m1);
- the long-rim row that holds sums only: MINOR in A (m3), style in B (S2), though B-m2 also names the row;
- the docs of the curvature bound in `conic_bend.rs`: style and "unsure" in A (S15), part of a MINOR in B (m3);
- the spheroid a hair clear of a plane, left undecided by the validator: NOTE in A (n3), a line of claim 4 in B;
- the PR's own oracle, which is not in the tree: style in A (S12), the last sentence of a MINOR in B (m2).

Same severity: A-m2 and B-m2, A-m6 and B-m3 (MINOR); A-n4 and B-n2 (NOTE).

If the orchestrator reads A-n3 and B-M1 as one defect, that is the widest split: NOTE against MAJOR.

## 4. Contradictions on a fact

1. **Are the validator's refusals of spheroids all main's?** (claims 3, 4 and 7)
   A, claim 7: "The only reds are NOTE 3's, which are the validator's and main's"; A-n3: "this is not of this change".
   B-M1: a spheroid within ε of a small plate is answered here and then refused, and "Main refused all of these at the
   boolean"; claim 7: "nearly all on main too". A's touches are against "a half space", so it did not meet B's pose: A's
   sentence is true of its draws and too wide if B is right.
   *Settles it*: B's egg (radii 1 and 2/3, the plate `[-0.3, 0.3] x [2/3, 8/3] x [-0.3, 0.3]`, ε 1e-9) through `union` and
   `validate_pseudomanifold` on both trees.
2. **Does a spheroid 40 ε clear of a plane validate?**
   A-n3: refused at 12 ε and 20 ε, 40 of 60 each; "The PR's row samples 40ε, where all 60 pass". B, claim 4: "Of planes
   10.5 to 100 ε clear, the validator leaves many undecided (249 of 381 at 1e-9)". Both can be true if B's refusals are the
   nearest ones, or have a near side. They agree that main does the same, and on a ball at 12 ε.
   *Settles it*: B's 381 by distance and by the size of the brick.
3. **Does a brick near the wall, but clear of it, validate?**
   A-n3: a brick's edge "20ε or 1000ε clear of the wall: 39 of 48 and 39 of 51" refuse, and a ball has it "not for the
   edge". B-M1: "The same egg 1e-7, 1e-3 or 0.05 clear of the same plate validates, on both trees" (100 ε and up). An edge
   in one and a face in the other, so both can be true; B gives no count for clear edges.
   *Settles it*: A's edge cases and B's egg through one probe, with the pair of faces that each refusal names.
4. **Do the new rods pass the validator at ε 1e-9?** (claim 3)
   A: "**held** for my 322 at 1e-9", with `validate_pseudomanifold` among its checks. B: "broken for `validate`", 24 of 476
   at 1e-9. B's example has a rim of 89.49 and a lean of 1.0463e-5; A's rims stop at 80. At 1e-6 both find it, at other
   rates: 8 of 154 answers in A, 170 of 1,103 bodies in B.
   *Settles it*: B's example through A's probe, and the least rim and the greatest lean at which B's 24 occur.
5. **Which refusal do the rods get?**
   A: "`CensusUnsupported { CellOfPair … }`". B: "`CensusUnsupported` of two edges (`Unsettled(Meter { row:
   EdgePairPose::Basin })`)". It may be one refusal quoted at two depths, or two. The match of A-n3 and B-m1 rests on it.
   *Settles it*: the whole refusal of one of A's eight.
6. **How many answers end as a kernel fault, and where?** (claim 8)
   A-m5: "One case of the 1,260 that ran" (four answers), a touch just off the seam, and no rod; its claim 8 gives
   `ClassificationInvariant` to MINOR 5 alone. B-n2: "12 touches and 8 rods at ε 1e-9", with two messages, and "main gives
   each kind elsewhere (84 touches of the first)". A does not say that main gives it at all. The first message is the same
   in both. A's "12 touches" (refusals whose kind changed) is another count, which takes in the seam's.
   *Settles it*: B's 20 cases by pose, and A's rods searched for the word.
7. **What ends in `ResultInvalid`?**
   A-n4: ten rods, and it names no nick. B-n2: "Ten nicks and 4 corners at 1e-6", and it names no rod. A drew 584 nicks at
   1e-6. Different draws, or not reported.
   *Settles it*: both tallies by family and ε.
8. **Does the exact rise still refuse clear edges?** (claim 1)
   A-n2: 139 tied draws refused that are "wholly within half the band or wholly past twice the escalation on one side".
   B: "no one-sided edge 30 ε clear was refused". Both are true if A's are in the band, or between twice the escalation and
   30 ε.
   *Settles it*: the heights of A's 139.
9. **How far does an edge stand on the side that was not told?**
   A, claim 1: "none stands more than 0.09ε on the other". B: "0.12 ε". Maxima of two populations (120,000 and 900,000);
   A's figure is no bound.
   *Settles it*: B's worst edge through A's sampler.
10. **Does a `Tangent` ever stand out of the band?**
    A, at 1.37e-12: four edges "0.5% to 1.6% over ε", put down to the sampler's rounding. B: the tallest is "0.99996 ε".
    Both conclude that none does.
    *Settles it*: A's four by B's closed form.
11. **Would the row's sums miss a wrong side?**
    B-S2: the two parts "add up to the whole also when a half space is read on the wrong side for both", and the integral
    would be the remedy. A-m3: with the sides exchanged "no built body" changed (608 the same, 20 refused), so an integral
    would not go red either. B's is an argument about the identity and A's a run; both hold that the row does not see it.
    *Settles it*: the row with the integral added, under `flip`.
12. **Which mutants of the side are caught?** Apparent only. A's `flip` is red on a sweep row that main had and passes all
    177 geom-brep rows. B's "no margin" passes all 25 sweep rows and reds geom-brep rows "of splines and spirics". Other
    mutations: A's would have to spare the splines' arm.
    *Settles it*: the two `mutants.patch` files.
13. **Shallow caps** (claim 4). An omission, and not a denial. A-m4: 105 of 240 caps 12 ε deep are refused, where a ball
    builds 24 of 24. B: "held, off the seam, but for M1", and "every one past 10 ε **that is answered** is clear or cut",
    with no count of those not answered; its "Not reported" list has M1 and m1 only. Both refuse between 1 and 10 ε.
    *Settles it*: B's unanswered cuts past 10 ε, by depth, with a ball beside them.
14. **Are the reds at 1e-6 all topo's?** B-n4: "All three are topo lib rows". A: "the three topo reds at 1e-6 that the body
    names", and also `no_certified_miss_on_a_graze` of geom-brep, red at 1e-6 "as the body says".
    *Settles it*: the PR's body.
15. **The smallest radius in the unit row** (`conic_bend.rs:446`). A-S9: "radii from millimetres up: at a radius of 1 mm the
    slack is twice the radius". B-S6: "a semi-axis of 0.01", so a fifth of it.
    *Settles it*: the row's draw.
16. **Style question Q6.** A raises two items under it (S11, S12). B: "Q6 found nothing past
    M1", though B-m2 itself says that the oracle is not in the tree. A judgement more than a fact.

They agree that no wrong body and no wrong side was found, that no decided answer of main's changed, that every refusal is
typed and none panics, that the charged radius is under every radius read, and that the cap's two mutants survive all that
was run, with topo's own row for them not run by either.

## 5. Tally, rule 6 (a) to (e)

**One candidate, B-M1.** A raises no MAJOR, and B raises no other.

| clause | the rule's words | B-M1 |
|---|---|---|
| (a) | "UNILATERAL, and raised as MAJOR" | Raised as MAJOR: yes. Unilateral: **yes as coded**, and open to the contrary reading below. |
| (b) | "code / test-gap / contract-API — doc- or claim-only findings are recorded but excluded" | **Open.** For claim-only: B's verdict calls it "One headline claim is false", "What it hides is a typed refusal of the validator, and no wrong geometry"; what it cites is three pieces of prose and the row; "nothing got worse". For code or test-gap: its title is a behaviour ("does not build at rest, and a sphere does"), a valid touch is refused at the whole at-rest door, and it says "Why no row sees it". |
| (c) | "findings tracing to one underlying defect count ONCE" | One count. B-S1 is the same defect. B-m1 is another refusal (`CensusUnsupported`, of rods). |
| (d) | "a red probe … or a measured wrong value" | **Met** on B's word: `validate_pseudomanifold` refuses the egg on the plate, 13 of 72, and 81, 70 and 89 random unions, with balls as control. What is red is a refusal and not a wrong value. |
| (e) | "pairs where either review was interrupted or truncated …, or which fail item 4, are excluded" | Nothing in either report says outage, kill or lost session, and neither discloses a glimpse. **To check** (below). |

On (a). *For unilateral*: A never puts a spheroid on a small plate, never reports a refused union at a touch, and says that
the reds that it has are main's; the false sentence ("Every pose above builds at rest") is not in A. B itself keeps the two
apart: it puts the planes that are a hair clear in claim 4, outside M1. *For bilateral*: A-n3 reports the same call, on
unions of a spheroid and a brick, with the same kind and the same words (A: "a curved face of one is within reach of the
other"; B: the same, and "the kernel cannot yet tell whether curved faces of two parts touch"), and its bullet on edges has
M1's mark, that a ball does not have it. If one repair of that reading in the census mends both, they are one defect, M1 is
bilateral at NOTE against MAJOR, and there is no candidate. Neither report traces the reading, so this cannot be settled
from them. A narrowed sentence in the work row would mend M1's claim and nothing of A-n3.

On (e). Both reports say that they were cut short in what they drew (A by "the shared build slot", B "for lack of time"),
and not that the review was truncated. On topo's lib rows their grounds differ: A "could not build them (limits)", "past my
disk limit"; B "was told not to build" them. If only one of them had that instruction, rule 4's test ("do the two reviewers
now differ in what they were permitted to do") has to be asked of the briefs.

**Outcome: one candidate. (c) and (d) are met; (a) is met as coded; (b) and (e) are the orchestrator's.**

## 6. Counts

| | A | B |
|---|---|---|
| findings | 12 (0 MAJOR, 6 MINOR, 6 NOTE) | 9 (1 MAJOR, 3 MINOR, 5 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 6 (0, 4, 2) | 5 (0, 3, 2) |
| of these, in part | 5 (m2, m3, m6, n3, n4) | 5 (m1, m2, m3, n2, n4) |
| unilateral (MAJOR, MINOR, NOTE) | 6 (0, 2, 4) | 4 (1, 0, 3) |
| unilateral, demonstrated | 4 (m1, m4, n2, n6), and n1 in part | 3 (M1, n1, n3) |
| style items, counted apart | 15 | 9 |
| style, bilateral / unilateral | 8 / 7 | 5 / 4 |
| tally candidates | 0 | 1 (M1) |
| mutants run | 17 | 16 (counted from the prose; B gives no total) |
| mutants red | 12 | 13 (one of them, "no margin", on rows of splines and spirics alone) |
| mutants surviving | 5 | 3, or 4 with "no margin", which no row of a conic holds |

B's 16: six of the rise, three of the charged radius, four that red the sweep suites, and three green.

Both ran the three sweep suites (25 rows) and rows of geom-brep (177 by A, 31 by B), and neither ran topo's lib rows, so
every "surviving" is short of those.

Survivors in both, 2: the cap's width and its lean (the match is the coder's, by description). In A only, 3: `tangent_along`,
`along_reach` (near-equivalent, by A's word) and `neg_touch`. In B only: the touch's curvature, and "no margin" on conics.

## 7. Where I was unsure

- **B-M1 against A-n3**, the one that moves the tally (section 5, (a)). As one defect: B has 6 bilateral and 3 unilateral
  (no MAJOR), A's count does not change, since A-n3 is bilateral already, and there is no candidate.
- **B-M1's class.** "Claim" alone takes it out by (b); "code" or "test-gap" keeps it in. No count of section 6 but the
  candidate's depends on it.
- **B-M1 against A-m4.** Both say that the title's parity with a sphere is not true. One is a cut that the boolean refuses,
  on main too; the other a touch that it answers and the validator refuses. One narrowed title might mend both as claims,
  and no one repair of the code would. Read as one claim, they are MINOR against MAJOR, A has 7 bilateral and 5 unilateral,
  B 6 and 3, and there is no candidate.
- **A-n3 is several things under one number.** It is coded once. Were its rods not B-m1's (contradiction 5), it would still
  match claim 4 of B on the planes that are a hair clear, a line with no severity; B-m1 would then be unilateral (B 4 and 5).
  Were a line of the claims table not to count either, A would have 5 and 7.
- **A-m2, A-m3 and B-m2.** A splits by layer (geom-brep, sweep) and B does not. One geom-brep row that checks
  `conic_bend_side` on drawn conics against their points would mend A-m2 and the most of B-m2, and not A-m3. The mutants
  differ: exchanged sides and `Tangent` at `along` in A, no margin in B. As separate defects, A-m2 and B-m2 would both be
  unilateral (A 5 and 7, B 4 and 5). A-m3 is bilateral by B-S2; with style not counted and B-m2's clause not enough, A
  has one bilateral less.
- **A-n4 against B-n2.** The same complaint (a later stage's refusal), with `ResultInvalid` on rods in A and on nicks and
  corners in B. As two, A has one bilateral less, and B-n2 still matches A-m5.
- **A-m5 against B-n2** is coded as one by its first message, its ε and its family. B gives no pose, so that A's case is
  among B's kind is a reading.
- **A-n1 and A-n2** touch lines of B's claim 1 (0.12 ε on the other side; nothing 30 ε clear refused) and of claim 9 ("the
  caller's condition"). B raises neither as a fault, so both are coded unilateral. Counted by those lines, A has 8 and 4.
- **B-n4** is a statement of what was not run. It is bilateral only through A's list of the same. Without it, B has 4 and 5.
- **A-n6** reports an agreement and no defect. Left out, A has 11 findings and 5 unilateral.
- **A-S12** is matched to B's sentence on the oracle of 4,001 points, taken to be of the same table. A-S14 and B-S9 are
  coded as two, since the sites differ; as one, each side has one more bilateral style item.
- A-S1, A-S3, A-S8, A-S11, B-S1 and B-S3 repeat the report's own findings, in whole or in part, and are counted only as
  style.
