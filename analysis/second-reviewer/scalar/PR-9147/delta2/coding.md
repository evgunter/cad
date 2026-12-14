# Coding: PR 9147 second delta read (rulings 1, 2, 3, 5), head 900679ed4

Criteria: `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7. Source read only
`crates/topo/src/boolean/face_reading.rs:817-905` at 900679ed4
(`walk_joined`), to settle whether A-F2 and B-E3 are one defect.

## Fairness

**FAIR.** Same brief, same head (A: `900679ed4`, B: `900679ed`). Neither
says it was interrupted, truncated, lost or ran under a narrowed method.
- The not-executed lists are scope choices of the same kind. A skipped the
  tour/`[render]`, the full fast set, the 1000 km fixtures run directly,
  Sym/Probe, and the new steep/shallow pair and offset twins. B skipped the
  fast set, the full suites per ε, the tour, the gates and the report comment.
- Both saw the earlier round's other-label material through the fix list
  the brief sends them to, so the exposure is symmetric. Both deny reading
  the other label's branch, `analysis/` or the orchestrator branch.
- B's "Deviations" entry for `L` is the PR's deviation, not B's method's.

## BILATERAL

**BL1. `L` sums `|Pᵢ| + |Oᵢ|` per coordinate, so parts inside the box
refuse (ruling 3 threshold).** Kind: code.
- A-F1: MINOR, DEMONSTRATED. 610 m parts beside their origin refuse
  `Meter{spline_composite_posed}`; new row red at head; 131-fixture oracle.
- B-E1: MINOR, DEMONSTRATED. Rounding measured at worst 2.85 u·box against
  a floor of 16; 937-fixture dump under the alternative `L`, no miss.
- Same trigger and cause; no severity divergence; remedies differ (C1).
  A's (480, 360, 0) sub-point (a sine-0.9 bracket widened to 2·10⁻⁸ m) is
  merged here, since its cause is the same.

**BL2. A joined shallow bracket never reads `Inside`, so its crossing
refuses `RUN_ACROSS_THE_TRIM` (ruling 1).** Kind: code.
- A-F2: MINOR, DEMONSTRATED. Start 30Kε inside the face, root 50Kε
  inside: refuses at y ≥ 1, and at every y with slope ×30.
- B-E3: NOTE, DEMONSTRATED. 720-case scan per ε: 335 start-outside cases
  refuse; with the start 50 escalations inside the face, 91 refuse.
- Same trigger and cause: the bracket's end is the span end, which never
  reads inside the span. Source confirms it: `face_reading.rs:897` admits
  only `inside(lo) && inside(hi)`, and :898 refuses the rest.
- **Severity divergence (MINOR / NOTE).** A reads the bracket as deciding
  the crossing (every candidate is inside the face), so the ruling's
  `Pierce … In` is dead for joined brackets and this over-refuses. B reads
  the refusal as owed by the ruling, since the bracket never stands inside
  the span. Both agree the offset row's y ≥ 1 refusal is right.

**BL3. The door proving a band bracket's ends instead of deciding them is
an equivalent mutant at f64 (ruling 5).** Kind: test-gap.
- A-F3: NOTE, DEMONSTRATED (a 1203-fixture door scan, mutant green).
- B-E4: NOTE, BY-INSPECTION (argued from what the walk mints), though B
  too reports the mutant green, 515/515. Evidence-class divergence only.

**BL4 (split from BL2, a judgement call: its cause is the error mapping).
The refusal surfaces as `InvalidInput { operand: B }`, blaming the
operand.** Kind: code. Both say it predates the pass; A raises it inside
MINOR F2, B inside NOTE E3, neither rates it alone. Coded NOTE-level,
DEMONSTRATED (it surfaced in both probes).

## UNILATERAL A

None. A's style Q4 restates F2 (BL2).

## UNILATERAL B

**UB1. E2: a joined bracket's reach is unpinned.** MINOR, DEMONSTRATED,
test-gap. Zero reach where `joined` is set: 515/515 green; the from-below
assertion covers `Closing::Band` only. A mutated `Band`'s reach only and
never mentions `Joined`'s.

**UB2. E5: ulp-start torus at ε 2e-13 refuses with a point window
`(end, end)`.** NOTE, DEMONSTRATED, code. The exact root stands 2.4 bands
inside the span. Outside the rulings and predates the pass (same at
`ad27299cd`); A never ran ε 2e-13.

**UB3. A sentence of the PR body's equivalence argument is false as
written:** "Decided past the band … is the exact sign". NOTE,
BY-INSPECTION, doc. Split from BL3 because its cause is the body's text.

**UB4. A ruling-1 observation with no severity:** six joined brackets per
ε miss the exact root by 0.0005 band at ε 1e-9 (form and residual part by
rounding a few floats past the span end). DEMONSTRATED, code. Not listed
as a finding; B still holds ruling 1. Recorded NOTE-level.

## Contradictions

**C1. The remedy for `L` (BL1).** Unchecked (numerical, not sameness).
- A: `Lᵢ = max(|lo|, |hi|, |Oᵢ|, |lo−Oᵢ|, |hi−Oᵢ|)` keeps every row green,
  and the 1 km cylinders still refuse (`|P−O| ≈ 1000 + r`).
- B: `L = maxᵢ max(|Pᵢ|, |Oᵢ|)` reds only
  `the_shallow_fixtures_hold_the_models_root`, the 1 km-cylinder pin. B
  reads that refusal as not owed: its tilted 1 km cylinder and 1 km sphere
  are admitted, and "`P − O` rounds at its operands' sizes".
- Facts agree: both report that `max(|P|, |O|)` reds that row (A's
  "six-fixture row", inferred from both naming the same rows red under the
  same two mutants; unchecked). They disagree on whether `|P−O|` belongs
  in `L`, and so whether the 1 km cylinder's refusal is owed.

**C2. Is BL2's refusal right?** A says it over-refuses; B says it is right
by the ruling. The code matches its own doc comment ("`lo` and `hi`
inside the span … or the root refuses"), and both reports agree on the
mechanism. The source cannot say whether the ruling meant joined brackets
to reach `Pierce … In`. A difference of reading, not of fact.

**C3. The body's equivalence argument (BL3).** A: "right at f64". B: right
for walk-minted brackets, one sentence false (UB3). Unchecked (PR body).

**C4. Form and residual parting at the span end.** A's door scan: "did
not occur"; B sees it in six joined brackets per ε (UB4). Different
fixtures, and door sign versus enclosure, so not a direct contradiction;
unchecked. It bears on BL3's "can a row tell them apart".

## Style (outside the severity tally)

- **A-S1. Q3, sure: no row forces `closed`'s `Escalated` inside the knot
  arm.** The forced-error rows reach the arm's error only through the
  past-box `Meter`. UNILATERAL A, test-gap, BY-INSPECTION (no mutant
  reported). B's ruling-2 mutant does not touch it.
- **A-S2. Q4, likely: `walk_joined`'s `Pierce In` unreachable for joined
  brackets.** Restates BL2 (bilateral substance).
- **B-S1. Q3, sure: the reach-from-below pin stops at `Band`.** Restates
  UB1 (unilateral). Not merged with A-S1: different trigger and cause.
- **B-S2. Q6, likely: `L`'s sum is an unneeded narrowing.** Restates BL1
  (bilateral substance; A raises it as a finding).
- **B-S3. Q1, unsure: `Closing`'s three cases are mirrored by the door's
  private `Read` enum (`certify.rs:3215-3219`).** UNILATERAL B, code,
  BY-INSPECTION.

## Tally

| Unilateral | A | B |
|---|---|---|
| MAJOR | 0 | 0 |
| MINOR | 0 | 1 (UB1: DEMONSTRATED, test-gap) |
| NOTE | 0 | 3 (UB2, UB3, UB4) |

**Tally (rule 6 a–e): 0 / 0.** Neither raises any MAJOR; no call below moves it.

Judgement calls:
1. **Merging A-F2 with B-E3 (BL2, confirmed in source).** Splitting them
   would make unilateral A MINOR 1 (code, DEMONSTRATED) and add one
   unilateral B NOTE. The tally stays 0 / 0.
2. **A-S1 as style.** As a finding it would make unilateral A MINOR 1;
   being BY-INSPECTION, 6(d) still keeps it out.
3. **UB4 unrated.** A root-missing bracket could read as weightier, but
   6(a) counts severity as raised.
4. **BL4 and UB3 splits.** No move: BL4 is bilateral; UB3 is doc, 6(b).
