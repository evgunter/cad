# Blind coding: reports A and B on PR 11690

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-MAJOR 1 and 2, A-1 to A-5 (MINOR) and A-N1 to A-N6. B's are B-M1 and B-M2 (MAJOR), B-m1 to B-m4 (MINOR) and B-N1 to
B-N8. A's style bullets have no numbers, and are numbered here in report order.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| MAJOR 1 | MAJOR | a cavity that breaks out through its outer shell passes tier 3: check 10 is silent on `Unread` | code | yes | UNILATERAL | B says "a cavity breaking out … not built" |
| MAJOR 2 | MAJOR | the point-in-face door answers "on the boundary" up to about 100 ε off an edge, and tier 3 loses `CycleOffFaceSide` | code | yes (check 6's half by inspection) | UNILATERAL | near B-N2, the same room read otherwise (section 4) |
| 1 | MINOR | "exact to first order on both sides" does not hold inside a long or flat spheroid at the band's scale | claim | yes | BILATERAL (part) | B-N1 **NOTE** |
| 2 | MINOR | a spheroid face with a hole is refused (`VolumeUncomputable`), and the PR does not say so | claim | yes | UNILATERAL | |
| 3 | MINOR | two rows of `spheroid_region.rs` claim what they cannot hold | test-gap | not said (author-disclosed; cause by reading) | BILATERAL (part) | B-M2 **MAJOR**, first bullet |
| 4 | MINOR | at ε 1.37e-12 long and flat spheroids refuse where both spheres pass | code | yes | BILATERAL (part) | B-m1 MINOR, same severity |
| 5 | MINOR | 13 mutants of the new readers that no row catches | test-gap | yes | BILATERAL (part) | B-M2 **MAJOR** |
| N1 | NOTE | the body calls `off_spheroid` the edge certificate's reading | claim | no | UNILATERAL | |
| N2 | NOTE | `coefficient_span` is listed as moved here and is not | claim | no | UNILATERAL | |
| N3 | NOTE | the base does not build (key `geom` twice), repaired without a word; the four red rows could not run on it | claim | yes | UNILATERAL | near B-N8 (section 7) |
| N4 | NOTE | a bowl whose hollow goes out through its own bottom passes tier 3 (a declared limit) | code | yes | UNILATERAL | B's like probe was stopped (section 4) |
| N5 | NOTE | `aim_narrows` leaves the spheroid out though its crests are read | code | no | BILATERAL | B-S5 (style, no severity) |
| N6 | NOTE | two worktrees share crate hashes in one target directory | none (process) | not said | UNILATERAL | |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | MAJOR | a sound thin-walled spheroid bowl is refused by the embedding, and its sphere's twin is embedded | code | yes | UNILATERAL | A's claim 8 says 189 of 189 embedded (section 4) |
| M2 | MAJOR | 16 of 24 mutants pass every spheroid row; three rows' docs name a mutant that they cannot go red on | test-gap | yes (the mutants); author-reported (the rows) | BILATERAL (part) | A-5 **MINOR**, A-3 **MINOR** |
| m1 | MINOR | at ε 1.37e-12 sound bodies are refused that their twins pass, some at 10:1 | code | yes | BILATERAL (part) | A-4 MINOR, same severity |
| m2 | MINOR | the rolling radius is held by no row, and its mutant is past the distance at 100:1 | test-gap | yes | UNILATERAL | near A style 5 (section 7) |
| m3 | MINOR | a sphere's `SpherePolarRate` margin is re-associated, so claim 9 fails to the bit | code | no | UNILATERAL | A's claim 9 says the contrary (section 4) |
| m4 | MINOR | nothing drawn past 10:1; the far row is 60 m at the fine ε, undisclosed | test-gap, and claim | no | BILATERAL (part) | A style 5 and a line of A-3 (no severity of its own) |
| N1 | NOTE | "exact to first order" is true and is all that is true; the bound's loss measured | claim | yes | BILATERAL | A-1 **MINOR** |
| N2 | NOTE | the room that the contraction loses is `M/m` | code | yes | BILATERAL | A's claim 3 (no severity) |
| N3 | NOTE | near a pole a true parallel is refused as `ResidualExceeded`, as on the sphere and the base | code | yes | UNILATERAL | |
| N4 | NOTE | an edge well inside the band can be refused | code | yes | UNILATERAL | |
| N5 | NOTE | at ε 1e-6 a spheroid with a curvature radius of tens of ε is refused as a sliver | code | yes | UNILATERAL | A's refusals at that ε are others (section 4) |
| N6 | NOTE | the clearance half of claim 1 could not be asked of a built body | none (the review's own limit) | not said | UNILATERAL | |
| N7 | NOTE | `Shrink::conic` builds its circle from one semi-diameter | code | no | UNILATERAL | |
| N8 | NOTE | four `sweep` rows are red and were not run on the base | claim | no | UNILATERAL | near A-N3 (section 7) |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 `spheroid_region.rs:13-17` promises a refusal that the code does not make | UNILATERAL | A-MAJOR 2; B-S15 finds another fault in the same doc |
| 2 the comment at `validate.rs:10430` went stale | UNILATERAL | |
| 3 five ways to read a spheroid as a sphere | BILATERAL (part) | B-S2; both list `PoledChart`, the other sites differ |
| 4 `20.0 * turned` is a bound that no answer can break | UNILATERAL | near B-S9, the other arm of the same row |
| 5 the populations stop at 10:1 | BILATERAL | B-m4 MINOR |
| 6 23 lines of proof over the code of `off_spheroid` | BILATERAL (part) | B-S7 |
| 7 mutants named in doc comments, two of them untrue | BILATERAL | B-M2, first bullet |
| 8 sphere's names on what takes both kinds | UNILATERAL | |
| 9 `unreachable!` at `chart_region.rs:3450` | UNILATERAL | near B-S22, another site |
| 10 `face_surface` binds only to return | UNILATERAL | |
| 11 `chart_first_exit` takes the spheroid out by hand | UNILATERAL | |
| 12 `onto` has two meanings | UNILATERAL | |
| 13 `stand_off` returns a size that is no measure | UNILATERAL | near B-S13, another function |
| 14 comments not reflowed | UNILATERAL | |
| 15 no mesh row at equal radii | UNILATERAL | |
| 16 a moved line in `work/pydoor/log.md` | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 `m²/M` spelled twice | UNILATERAL | |
| S2 the squash has four spellings | BILATERAL (part) | A style 3 |
| S3 two places decide which sphere | UNILATERAL | |
| S4 a third copy of the lesser radius | UNILATERAL | |
| S5 `aim_narrows`' roster is stale | BILATERAL | A-N5 NOTE |
| S6 `face_normal`'s `# Errors` still lists a spheroid | UNILATERAL | |
| S7 23 lines of proof; two terms not tested apart | BILATERAL (part) | A style 6 |
| S8 the factor σ is dropped without a reason given | UNILATERAL | A-1 names the effect, not the comment |
| S9 the allowance `1e-6` is a hundred times too wide | UNILATERAL | near A style 4 |
| S10 the first-order row's slack is 2000 at 10:1 | UNILATERAL | |
| S11 a row restates spheres at equal radii only | UNILATERAL | |
| S12 "wherever the sphere's is" is no conditional in the row | UNILATERAL | |
| S13 `chart_distance` is now a lower bound in two arms | UNILATERAL | near A style 13 |
| S14 logs name doors that are gone | UNILATERAL | |
| S15 the module doc does not say how much room is lost | UNILATERAL | near A style 1 |
| S16 `unprojected`'s name | UNILATERAL | |
| S17 the mesher's finished body: not done, not scheduled | UNILATERAL | |
| S18 STEP's row has no schedule | UNILATERAL | A lists the owed row as reported, with no fault |
| S19 costs and first-order claims have no register | UNILATERAL | |
| S20 the head is not gated | UNILATERAL | |
| S21 the reason for a contraction has no row | UNILATERAL | |
| S22 `unreachable!` in `PoledChart` | UNILATERAL | near A style 9 |
| S23 the outset is scaled inline | UNILATERAL | |
| S24 a square beside a length | UNILATERAL | |
| S25 the pair of arms: is the first slot read | UNILATERAL | |
| S26 `pcurve_cache.rs` past 17 000 lines | UNILATERAL | |
| S27 the self-touch hole sits in a row with no test | UNILATERAL | |

B also lists, under "Spec deviations" and with no severity, a local `stretched` that remains against the body's sentence.
A does not have it. It is not counted.

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-MAJOR 1, a cavity that breaks out passes tier 3 | MAJOR | code | yes, `validate_geometric` returns `Ok`; the spheres' twin is refused |
| A-MAJOR 2, "on the boundary" for a point off the edge | MAJOR | code | yes, wrong answers at the door and a finding lost; no unsound body passes by it today |
| A-2, a holed spheroid face is refused, undisclosed | MINOR | claim | yes |
| A-N1, the edge certificate does not read the bound | NOTE | claim | no |
| A-N2, `coefficient_span` | NOTE | claim | no |
| A-N3, the base does not build | NOTE | claim | yes |
| A-N4, a bowl through its own bottom passes | NOTE | code | yes |
| A-N6, shared crate hashes | NOTE | none | not said |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-M1, a thin bowl is not embedded | MAJOR | code | yes, refused beside an embedded twin |
| B-m2, the rolling radius is unheld | MINOR | test-gap | yes, live mutant, past the oracle's distance at 100:1 |
| B-m3, the re-associated margin | MINOR | code | no |
| B-N3, near-pole parallels refused | NOTE | code | yes |
| B-N4, edges inside the band refused | NOTE | code | yes |
| B-N5, slivers at ε 1e-6 | NOTE | code | yes |
| B-N6, the clearance half not asked | NOTE | none | not said |
| B-N7, `Shrink::conic` | NOTE | code | no |
| B-N8, four red rows not run on the base | NOTE | claim | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-1: a curve 20 ε inside reads as on the spheroid at `pcurve_cache.rs:16103`, the fault that the body says is gone | MINOR | code, and claim | yes |
| A-3: the cause in one row, an assertion of `20·turned` that is always true | MINOR | test-gap | not said |
| A-4: `Sym` refuses 18 of 27, all at 100:1; no text says where the limit is | MINOR | code, and doc | yes (the runs) |
| A-5: two survivors that B did not try: the spheroid dropped from `globe`; `onto` returning its point | MINOR | test-gap | yes |
| B-M2: five survivors that A did not try: `contain_on_anywhere`, `roll_least` (B-m2), `expand`, `hessian_first_term`, `coax_lever_greatest` (the author's own) | MAJOR | test-gap | yes |
| B-M2: a third row's doc, `implicit.rs:1905`, names a mutant that is not past the distance | MAJOR | test-gap (doc) | author-reported |
| B-m1: refusals at 10:1, inside the PR's range: `Interval` (10, 1) and (1, 10); `f64` (5, 50) and a tilted (1, 10) | MINOR | code | yes |
| B-m4: the far row is 60 m at the fine ε, and the PR's table does not say so | MINOR | claim | no in the heading; the 985 m runs are given |

## 3. Bilateral headline and severity

**The reports share no blocking code defect.** Each raises a blocking code fault that the other does not have: A two on
the side of unsound acceptance, B one on the side of refusing sound bodies. The leading shared finding is that the rows
do not hold the new readers, by surviving mutants: MAJOR in B, MINOR in A. Both give APPROVE-WITH-FIXES.

Severity differs in:

- the surviving mutants: MINOR in A (5), MAJOR in B (M2);
- the rows whose docs name mutants that they miss: MINOR in A (3), inside a MAJOR in B (M2);
- "exact to first order": MINOR in A (1), NOTE in B (N1);
- populations that stop at 10:1: style in A (5), MINOR in B (m4);
- the room lost, `M/m`: a line of the claims table in A, NOTE in B (N2);
- `aim_narrows`: NOTE in A (N5), style in B (S5).

Same severity: A-4 and B-m1, both MINOR.

## 4. Contradictions on a fact

1. **What the door says in the lost room** (claim 3). A-MAJOR 2: at 1:100, points 12 ε to 90 ε off an edge are "on the
   boundary", and only from 200 ε refused. B-N2: a point "is still refused" out to 83 to 86 times the band's far end,
   which is 830 ε to 860 ε at its band. Both say that no point reads the wrong side, and both have the factor `M/m`. B
   does not say how it counted an "on the boundary", so it may have put it among the refusals.
2. **Did an unsound body pass?** (claim 1) A: broken, by a cavity breaking out and, as declared, by a bowl through its
   own bottom. B: "No unsound body was accepted by anything I ran". Not a clash of measurements: B says that it built
   neither. The two general verdicts cannot both be quoted without that.
3. **Can such a body be made by restating?** A moved the stored heights of a cavity, and of a bowl's hollow, and tier 3
   passed both. B: restating a wall "moves it off its own seam meridian, which tier 3 rightly refuses for the edge", and
   it stopped `unsound_bowl_inner_through_outer` for that. The way of moving may differ.
4. **Claim 9, bit for bit.** A: held, 2858 readings on base and head, "Identical, margins included", spheres among them.
   B-m3: broken to a rounding on a sphere's `SpherePolarRate`, by reading; about a third of random operands differ. A
   ran and B read. Whether A's readings record that margin is not said.
5. **Where the finest ε begins to refuse** (claim 2). A: held to 10:1, with every `f64` refusal at ratio 30 or 100, and
   every `Interval` one at 100. B: refusals at 10:1 too: `f64` (5, 50) 6 of 15, `Interval` (10, 1) 3 of 10 and (1, 10) 1
   of 10. Sizes and shapes may differ. The `f64` totals are near: 96 of 540 in A, 98 of 540 in B.
6. **By what they refuse there.** A: 78 `VolumeUncomputable` and 18 `AnalyticRung3`. B: all 46 of its flat ones at `f64`
   are `AnalyticRung3(KernelLimit)`. Grids differ; perhaps only apparent.
7. **Do the twins pass at `Interval`, ε 1.37e-12?** A: on 26 of 31 refusals one twin refuses too. B: every sphere in its
   grids passes. A's twins have radius `a` and `c`, and B's radius 1, so both can be true.
8. **Is "exact to first order" true?** (claim 4) A: "broken in part". B: "true", and claim 4 "held". They agree that the
   bound never exceeds the distance and on the scale, `R = m²/M`; they differ on how the sentence is read.
9. **How much the bound loses inside.** By A-1's table and `R`: 1 m × 1 cm at ε 1e-6, 10 ε inside is 0.1 `R` and keeps
   0.047; 100 m × 1 m at 10 ε is 1e-3 `R` and keeps 0.385. B-N1 gives, "at worst over the latitudes", 0.07 at 0.1 `R`
   and 0.54 at 1e-3 `R`. At 1e-4 `R` they agree (0.875 and 0.88). A's are under B's worst; the latitudes sampled may
   differ. (The conversion is the coder's, reading A's sizes as radii.)
10. **What a loose bound can do.** A-1: a curve 20 ε inside "reads as on the spheroid" at the pcurve door. B-N1: a looser
    bound from below "refuses more, and accepts nothing". A adds that other checks caught every such body, and B's edges
    accepted by door and certificate together are within 0.90 ε, so the runs agree; the two sentences do not.
11. **Is the outset's mutant on the safe side?** A: the outset without `M/m` turns "a bound that errs safely into one that
    does not". B: `outset_unscaled` "may be equivalent or on the safe side", not settled. B leaves open what A states.
12. **Embedding** (claim 8). A: 189 of 189 sound bodies `Embedded`, seven pairs to 100:1. B: thin bowls refused, and at a
    wall of 0.2 also (10, 1) and (100, 1). A does not say that it had bowls, or of what thickness.
13. **What refuses at ε 1e-6, `f64`.** A: 135 of 540, all at ratio 1.000001. B: 20 of 540, all slivers of small radius.
    Different grids; A's "all" leaves no room for B's if it had such sizes.
14. **Cost of tier 3** (claim 11), spheroid over sphere. `f64` 0.9 to 6 in A and 0.95 to 2.0 in B; `Dual64` 1.0 to 3.5
    and 1.3 to 1.8; `Interval` 1.2 to 3.3 and 1.2 to 1.6. A calls its 6 the noisiest; both boxes were loaded.
15. Apparent only, among the mutants. A has "the wrong factor in the shrink" caught, and B's `expand` survives: B changed
    the factor and the image's radius together. A has the Hessian without its normal part caught, and B's altered first
    term survives: another term.

They agree on claims 3 and 7, on the bound never passing the distance, on the curvature reading, on moved edges and
flipped senses being refused, and that claim 10 is broken at least in part.

## 5. Tally, rule 6 (a) to (e)

**Three candidates, three separate defects**, subject to (e):

| candidate | (a) unilateral, MAJOR | (b) class | (c) dedup | (d) by execution |
|---|---|---|---|---|
| A-MAJOR 1 | yes | code | own defect | yes, tier 3 returns `Ok` |
| A-MAJOR 2 | yes | code | own defect | yes, a wrong answer at the door; the check-6 half is by inspection |
| B-M1 | yes | code | own defect | yes, refused where the twin is embedded |

B-M2 is no candidate: it is bilateral, with A-5 and A-3 as MINOR. Its unmatched mutants are the same finding.

For (e), what the orchestrator has to weigh. Neither report says that the review was cut short. A's first builds ran
outside the build slot, and the memory limit killed two `rustc` processes, "one of mine and one that looks to have been
the other reviewer's". B's first build was killed for memory once, and the rest ran at one job. B stopped some of its own
probes and left out `Sym` and the base; A ran both. Neither says that its method was relaxed, and neither discloses a
glimpse of the other's findings.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 13 (2 MAJOR, 5 MINOR, 6 NOTE) | 14 (2 MAJOR, 4 MINOR, 8 NOTE) |
| bilateral | 5 (0, 4, 1) | 5 (1, 2, 2) |
| of these, in part | 4 (1, 3, 4, 5) | 3 (M2, m1, m4) |
| unilateral | 8 (2, 1, 5) | 9 (1, 2, 6) |
| unilateral, demonstrated | 5 (MAJOR 1, MAJOR 2, 2, N3, N4) | 5 (M1, m2, N3, N4, N5) |
| style items, counted apart | 16 | 27 |
| style, bilateral / unilateral | 4 / 12 | 3 / 24 |
| mutants run | 17 of its own | 24 (one of them the author's) |
| mutants red | 4 | 8 |
| mutants surviving | 13 | 16 |

The rows differ. A ran 15 `topo` and 16 of 20 `sweep` rows, with 18 in `geom-brep` or 154 others for some mutants. B ran
93 rows in four crates for each, stopping at the first failure.

Survivors in both, 11. The same mutation: the chart's channels, the cap, the lever `one_sphere_least`, the outset, the
pole slivers, the turn's slack, the normal off the surface, the contact gradient (8). Another form or site: the crest, the
least radius over a run, the metre divisor (3). In A only: 2. In B only: 5.

## 7. Where I was unsure

- A-MAJOR 2 against B-N2: both are about the room `M/m` in `spheroid_region.rs`. A refusal in place of "on the boundary"
  would mend A's and leave B's as it is, so they are coded as two. Were they one, A-MAJOR 2 would be bilateral with a
  NOTE and the tally candidates would fall to 2.
- A-N3 against B-N8: likely the same four red rows ("`probe` rows" in A, "`sweep` rows" in B), not run on the base. A's
  fault is the broken base and the silent repair, B's the missing run. Coded as two; as one, in part, each report would
  have 6 bilateral findings, and 7 (A) and 8 (B) unilateral.
- B-m2 against A style 5: rows at 100:1 would mend both, but A never names the rolling radius or its mutant. Coded
  unilateral. B-m2 is also one of B-M2's survivors, and B counts it apart, so it is counted apart here.
- A-3 and A-5 both match B-M2, which is counted once in B and as two in A.
- B-m4, B-N2 and A-N5 are bilateral only through passages of the other report that carry no severity. Were those not to
  count, A would have 4 bilateral and 9 unilateral, and B 3 and 11.
- A style 4 against B-S9: the same row and the same kind of fault (an allowance too wide), in two arms. Coded as two.
- A-2 is coded "claim", since A calls the refusal true and faults the body's silence. It could be "code".
- B-m1's `f64` refusals at 10:1 are coded as an unmatched rest because A states that there were none; they could as well
  be the same defect at another size.
- A-MAJOR 1 is on code that the PR does not change, and A cites a tracker row on check 10's silence. The report blames
  the PR for making such bodies reach it; the coding takes that as said.
