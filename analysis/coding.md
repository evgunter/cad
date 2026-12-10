# Blind correspondence coding: `sym/valuation` at `1179ef43f4`, reports A and B

Instrument: DUAL-REVIEW-PROTOCOL rule 6 (BILATERAL / UNILATERAL, severity
divergence, tally (a)-(e)), coded blind per rule 7. Inputs: `A.md` and `B.md` only.
I read the source at `1179ef43f4` (`sym/scalar.rs`) only to settle two
same-defect questions (A S5 against B's "slot read past its arity").
Both verdicts: APPROVE-WITH-FIXES. A: MAJOR 0, MINOR 4, NOTE 4, style 8.
B: MAJOR 0, MINOR 5, NOTE 5, style 4 bullets (about 9 items).
Coding grain: one row per underlying defect. Where one side splits a defect the
other bundles, the row says so. DEM = demonstrated by execution; INSP = by inspection.

## BILATERAL

| # | Defect | A (sev, evidence) | B (sev, evidence) | Sev. diverges? |
|---|---|---|---|---|
| B1 | `Sym::lifted` (`scalar.rs:302`, `pub(super)`, any closure) lets a `sym` sibling write a number its node does not re-value to. The item's "no other code in the tier ... can write a pair" is false | MINOR-1 (+S6), DEM (probe `lifted(\|_\| 2.0)`) | m3, DEM (probe `lifted(\|_\| 42.0)`) | no (MINOR/MINOR) |
| B2 | EX2's exception list (`meet_readings`, `free_identity`) omits `lifted` and the hull: an unratified spec deviation with no followup | MINOR-1 (2nd half), MINOR-2, "Spec deviations"; INSP | n3 (part), "Spec deviations"; INSP | yes: MINOR (A) vs NOTE (B) |
| B3 | `hull` (`scalar.rs:446`) is numbered by `enclosure_hull` through `minted`, outside `number`/`pair`. `minted`'s doc (`:311`) and the struct doc (`:36-40`) contradict it | MINOR-2, INSP | m5 bullets 1-2, INSP | no (MINOR/MINOR) |
| B4 | Stale `Inv` prose (`manifest.rs:30`, `:283`; `quotient.rs:69`), which the item's sweep says "stand" | MINOR-3, INSP | m5 bullet 4, INSP; adds `tests/sym_rule_f_rows.rs:122` | no (MINOR/MINOR). B's instance set is a superset |
| B5 | `SymNode::literal`'s doc (`sym.rs:1384`), "the one spelling" of a literal, is false: `from_f64`/`zero`/`one` intern via `Sym::of(Lit, ..)` (`scalar.rs:345`) | S2 (style), INSP | m5 bullet 3 (MINOR) + style bullet 1, INSP | yes: style (A) vs MINOR (B) |
| B6 | Claim 4: the quotient's rule-H denominator settlement (`sym.rs:3864`) has no geom-core guard | MINOR-4 (M7 half), DEM (surviving mutant M7) | n5, DEM (surviving mutant 11); argues it looks unobservable | yes: MINOR (A) vs NOTE (B) |
| B7 | Claim 3: no geom-core row guards that readings are invisible to the algebra/walks; only editor-core's slow columns would notice | MINOR-4 (M5 half: walks meeting groups, mutant survives, DEM). Also per-claim 6: under M6 "no geom-core row sees" `difference_dot`/belly/quartic made opaque | m1, DEM (mutant 12 survives; mutant 6 seen only via `sin_of_a_twelfth`) | no (MINOR/MINOR). Coded at defect grain (the claim-3 test gap). The mutated behaviour differs: A's surviving mutant breaks the walks' arity, B's breaks `form_in`'s reading branch. A's M6 remark matches B's m1 exactly but carries no severity |
| B8 | The quotient's early walk is not `Mul(a, Inv(b))` step for step: `Inv`'s own linearise, reduction and budget pass is gone. "Unchanged" is measured on the corpus, not structural | NOTE-3, INSP (unsure) | n1, INSP (unsure) | no (NOTE/NOTE) |
| B9 | `dag_size` (and, per B, `closure`) counts a reading beside its plain child. Diagnostic only | NOTE-4, INSP | n2, DEM (probe: 17 vs 18) | no (NOTE/NOTE) |
| B10 | `Posed::of` (`scalar.rs:73`) is a hand-kept census of the enum | S3 (style) | style bullet 1 (style) | no |

Shared observation, not a finding against the unit: both saw editor-core `sym_9`
red against its pin at head (symbolic 1489) and on main (A: in M5's sub-bullet; B: claim 5).

## UNILATERAL A

| # | Finding | Sev. | Evidence | Notes |
|---|---|---|---|---|
| A1 | `identity_over_free` (`scalar.rs:429`, any closure) is a second forging door: number 1.0 on a node that re-values to 6.0 | MINOR (inside MINOR-1) | DEM (probe) | B names only `lifted`. A sub-instance of B1's defect class, but a distinct door, so recorded here |
| A2 | The revalue guard row and editor-core `revalue_mirrors_every_op_as_sym_builds_it` are tautological now that build and re-value share `number`: M4 and M9 are killed only by the op table | NOTE-1 (+S8) | DEM (mutants M4, M9) | Borderline. B's teeth table measures the same facts (mutants 3, 4 and 8 green in the revalue row) but raises no deficiency ("every numbering mutant dies") |
| A3 | The `harmonic_belly` guard samples set `phase = (0,0)` (`scalar.rs:505`), so an `x[11]`/`x[12]` swap is invisible to both rows | NOTE-2 | INSP | |
| A4 | `combine`'s `Reading`/`Group` arms (`sym.rs:3969-3970`) are dead, a second spelling of "a reading's form is its child's" | S1 | INSP | |
| A5 | The group layout is spelled twice, in `group` (`:202`) and `operands` (`:169`) | S4 | INSP | Adjacent to B's m4 "operand order kept by hand", which concerns a different pair (`sym.rs` flatten against `number`'s unflatten) |
| A6 | `of`'s arity check and `operands`' group check are `debug_assert` only, so a release `Sym::of(Reading, ..)` can store a non-group | S5 (unsure) | INSP | Same lines as B's "second slot read past its arity" (`:170`) but a different complaint; not merged |
| A7 | `number(Sin)`/`number(Cos)` each run the full `sin_cos`, so re-valuation pays twice | S7 (perf) | INSP | B's n4 cost items are other sites |

## UNILATERAL B

| # | Finding | Sev. | Evidence | Notes |
|---|---|---|---|---|
| U1 | `register_equal` on a reading no longer reaches its plain formula (`sym.rs:5335`, `scalar.rs:350`). At the merge-base they were one node. The item states only the other direction | MINOR (m2) | DEM (probe; run 48643027883) | No shipped registrant hits it today |
| U2 | `Sym::reading`/`Sym::of(Reading, ..)` take the plain node on trust: `reading(SinOfATwelfth, x, &[])` puts 0.5 on a node whose form is `x`'s. The operand order is kept in step by hand across `sym.rs:5562-5585` and `scalar.rs:140-153` | MINOR (m4) | DEM (probe) | Not A's forgery (B1/A1): here re-valuation agrees with the number, and the form is what disagrees |
| U3 | EX2 calls a literal and π inputs, but the code numbers them through `number` (`scalar.rs:116`) | NOTE (n3 part) | INSP | |
| U4 | Unmeasured cost: three `Vec`s and five interns per `difference_dot`; `sin_of_a_twelfth` computes a `sin_cos` it discards (`sym.rs:5630`) | NOTE (n4) | INSP (unsure) | |
| U5 | The item's raw-slot list omits `sym.rs:4225` and `sym.rs:4366-4389` (both correct reads) | unlabelled (claim 7) | INSP | doc-only |
| U6 | `reading` would be harder to misuse if `scalar.rs` built the plain formula (four callers hand-build it) | style | INSP | design suggestion behind U2 |
| U7 | Three node-building spellings in one module; `Reading`'s second slot is read past its arity (`scalar.rs:170`); `form_in`'s `unwrap_or_else` (`sym.rs:4368`) | style (unsure) | INSP | the arity point is adjacent to A6 |
| U8 | `report::explain_node` prints a reading without its payload (`report.rs:293`); the revalue row's `tau` entry cannot fail on parting (`revalue.rs:186`) | style | INSP | |

## Tally candidates (rule 6)

- (a) No MAJOR in either report, so no finding meets the first criterion and the tally
  for this pair is **0 in each direction**. This is a measured zero, not missing data,
  subject to (e).
- (e) Fair pair, for the orchestrator to confirm: neither report says it was
  interrupted or truncated. B says its local `cargo` build never finished and was
  withdrawn, and that every geom-core probe ran hosted instead. B received no method
  relaxation. B also force-pushed two scratch refs; that is a process breach, not a
  truncation. A says it read `sym.rs` only around the hunks, and B says the same
  ("at the hunks and walks only"). Nothing here fails (e) on the face of the reports.
- Unilateral MINORs recorded (rule 6, last sentence):
  - A to B: A1 (`identity_over_free` forgery; contract-API; DEM).
  - B to A: U1 (`register_equal` direction; contract-API; DEM) and U2 (`reading`
    trusts its plain node; contract-API; DEM).
  - All three are code or contract-API class and demonstrated. They would be the
    candidates had either side rated them MAJOR.
- Severity divergences among the bilateral findings:
  - B2: MINOR vs NOTE.
  - B5: style vs MINOR.
  - B6: MINOR vs NOTE. B6 is a demonstrated test gap that A rates MINOR and B rates
    NOTE, arguing it is unobservable.

## Headline

The two reviews converge closely. They reach the same verdict
(APPROVE-WITH-FIXES, 0 MAJOR), and ten underlying defects are bilateral: the
`lifted` door falsifying the seal claim, EX2's unnamed exceptions, the hull's
off-function numbering and its contradicting docs, stale `Inv` prose, the false
`SymNode::literal` doc, the unguarded claim-3 and claim-4 behaviour (each shown by
its own surviving mutants), the quotient's lost per-node `Inv` work, `dag_size`'s
double count, and the `Posed::of` census. Both executed heavily, with hosted
corpus runs at three ε, probes and mutant batteries. The differences are at the
margins and run in both directions:
- A alone found a second forging door (`identity_over_free`) and showed that the
  revalue rows' equality half is now tautological.
- B alone demonstrated two contract-level behaviours: registrations on a reading
  no longer reach its plain formula, and `reading` accepts any plain node.
- Severity labels diverge on three shared findings. The largest is the quotient's
  rule-H settlement gap: MINOR in A, NOTE in B.

No finding qualifies for the tally, so the pair records 0/0.
