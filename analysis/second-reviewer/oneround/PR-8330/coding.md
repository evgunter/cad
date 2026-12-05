# Blind coding of reviews A and B, PR 8330

Source: `A.md` and `B.md` only. Correspondence is coded, not correctness.
Verdicts: A = NOT-MERGEABLE-AS-IS (1 MAJOR); B = APPROVE-WITH-FIXES ("No MAJOR").
Ids: `A-M1`, `A-m1..m10`, `A-n1..n5`, `A-S1..S9`; `B-1..9`, `B-S1..S10`. I added three
ids for unnumbered B text: `B-U1` (paragraph after the claims table), `B-SIL1`, `B-SIL2`
(the two SILENT bullets), and `B-C12seed` (a remark inside the C12 row).
`A-M1` is A's finding; "M1..M12" elsewhere in both reports are the PR's own mutants.

## 1. Findings

BI = BILATERAL, UNI = UNILATERAL. Severity is the reviewer's own label.

| Id | Sev. | Claim (one line) | Coding |
|---|---|---|---|
| A-M1 | MAJOR | Two long slabs leaning apart with a wall between, tool on the wall: all six ops built on base, all refuse `NoRecordHolds` on head; 33 of 310 "walled" results cross; falsifies C7 | UNI. CONTRADICTED BY THE OTHER: B says "No MAJOR", C7 "stands (executed)", "0 ok→refusal" over 996 bodies. B's listed census families contain no walled body |
| A-m1 | MINOR | Open torus case: the reader is the face cover (B torus box grows to the whole ring after the act); the work row misnames the glued pair | UNI. Same open case (C4) as B-8, but B names a different mechanism and says "I did not find the reader"; B marks C4 "stands (read)", A "answered (executed)". Row misnaming: A only. Judgment call (see below) |
| A-m2 | MINOR | Wedge and hundred-deep rows match `Ok(_) => {}`; claimed empties/volumes in no assertion | BI with B-6. Same severity |
| A-m3 | MINOR | Ten `flat_wedge_*` offer rows deleted; the `CornerBound` offer on those poses now unexecuted | UNI. CONTRADICTED BY THE OTHER: B C10(d) "stands (read)", the ten poses "are all inside the wedge row's k = ±0.5 sweep" |
| A-m4 | MINOR | `decided_glue`/`verdict_of`: a held pair whose verdict does not form is dropped silently | UNI. (B-S10 is the same fail-loud class at another site, `OneRecordTokens`; not merged) |
| A-m5 | MINOR | Two sets with overlapping moved closures act twice on one face, ending in `unreachable!` | UNI |
| A-m6 | MINOR | `Seed::Deferred` chart agreement pinned by no gate row; mutant R14 survives 11,028 tests | UNI. (B-1 is the `Seed::Acted` arm; B-9 is kin, not the same claim) |
| A-m7 | MINOR | README `[topo.one-record.merge]` states an unapproved decision (`OutputRunOnRecords`) and is untrue of a fold step (interim 2) | BI with B-4 (+ B-S6). Same severity. B adds a second decision (typed unheld-run refusal "under both regimes"): B only |
| A-m8 | MINOR | Three shortcuts unscheduled: (a) one-key surgery in PR body only; (b) interim 2's removal; (c) `Seed::Acted` has no row | (a) BI with B-U1 (B gives it no severity). (b), (c) UNI |
| A-m9 | MINOR | Stale text, five places: hundred-deep row name; wedge row comment; `GluedPairs::settled` doc; `OneRecord` doc; "is refused" where the code panics | Bullet 1 BI with B-6 (last sentence) and B C8. Bullets 2–5 UNI; on bullet 5, B C6 says the row "states the limit honestly" with no reservation |
| A-m10 | MINOR, SILENT | Partial revolve maps `RunUnheld` to `RevolveError::MergeUndecided`: a new public refusal the PR body does not list | UNI |
| A-n1 | NOTE | One pose builds in one operand order and refuses in the other (base refused both) | UNI |
| A-n2 | NOTE | PR body's fuzzer seed is not the hosted run's (`0x40d3…` vs `0x6c9e…`) | BI with B-C12seed (unlabelled; B says "not … as briefed") |
| A-n3 | NOTE | A third inherited slow-set red (`germ_circle_torus::…placed_by_its_arc`) | UNI |
| A-n4 | NOTE | `torus_pair_witnessed` reads the kept face too; doc says `on` "is not read over" | BI with B-3 (+ B-S5). SEVERITY DIVERGES: A NOTE ("the Zero stays sound", C3 "stands"); B MINOR ("wrong `NoRecordHolds`", C3 "partly falsified") |
| A-n5/R1 | NOTE | Closure-unread mutant caught only by the sweep peg row; no planar row has a closure larger than its set | BI with B-2. SEVERITY DIVERGES (NOTE vs MINOR). Outcomes differ: A red on one row and C2 "closure … pinned"; B "survives", "nothing pins" |
| A-n5/R4 | NOTE | "Result's chart turn under ∖ dropped" mutant caught only by one 35 s holdings row | BI with B-1 (apparently the same mutation). SEVERITY DIVERGES (NOTE vs MINOR). Outcomes contradict: A red (C5 "R4 red"); B "survives", branch "reached 0 times out of 423" |
| A-n5/R9 | NOTE | Reversed member-record order caught only by the margin row | UNI |
| B-1 | MINOR | `Seed::Acted` ∖ restatement never reached; Mk2 survives 184 rows + census; the deviation's ∖ half is moot | BI with A-n5/R4 as above; B's "never reached" is CONTRADICTED by A's R4 red |
| B-2 | MINOR | Nothing pins the door's closure reading (`Set::kept`); Mk1 survives | BI with A-n5/R1 as above |
| B-3 | MINOR | Torus reading reads over the record's face as well as the moving face | BI with A-n4; severity diverges |
| B-4 | MINOR | `.merge` re-wording omits interim 2 and adds two decisions that are Ev's | BI with A-m7 |
| B-5 | MINOR | Census prose stale in `tables.rs:127`, the peg row header, and a work row still listing deleted `used_on_every_moved_face` | UNI (same class as A-m9, no shared site). Third bullet CONTRADICTED BY THE OTHER: A C11 "No tree text still promises a deleted name" |
| B-6 | MINOR | Newly building bodies checked only loosely (`Ok(_) => {}`); hundred-deep row name inverted | BI with A-m2 and A-m9 bullet 1 |
| B-7 | NOTE | `Held` is `Copy` and proves no particular record | BI with A-S2. Category diverges: B NOTE, A style item |
| B-8 | NOTE | Lead for the torus case: a reader comparing a B key against an A key across arenas; reader not found | UNI (same open case as A-m1, different claim) |
| B-9 | NOTE | Curved census byte-identical base/head; nothing tests the curved door's own reading | UNI |
| B-U1 | none ("likely") | One-key surgery scheduled only in the PR body; the unit row does not name it | BI with A-m8(a) |
| B-SIL1 | SILENT, "Minor" | Half revolve falls back to reading the start cap against the end cap's record; spec names one direction | UNI (A-S9 concerns the same function but a different claim) |
| B-SIL2 | SILENT | `Retired::new` keeps its open callers (spec says it "loses" them); `Held` gates only `retiring` | Merged with B-7 for the `Held` half (BI with A-S2); the spec-deviation half is UNI |
| B-C12seed | none | Hosted seed differs from the one "briefed" | BI with A-n2 |

Dedup performed: B-S5 into B-3; B-S6 into B-4; B-SIL2 (part) into B-7; A's "SILENT in
effect: M1" and "C7 FALSIFIED" into A-M1; A's SILENT m10 is A-m10. A-n5 split in three
because each mutant has a different counterpart.

Judgment calls that move counts but not the tally: (i) A-n5/R1↔B-2 and A-n5/R4↔B-1
are coded BI because both name the same code line and the same thinness, though A
reports the mutant red on one row and B reports it surviving; coded the other way they
are two UNI-B MINORs contradicted by A and two UNI-A NOTEs. (ii) A-m1 and B-8 are
coded UNI because the claimed mechanisms differ; coded by topic they are one BI item
with severity MINOR vs NOTE.

### Style

| Id | Claim | Coding |
|---|---|---|
| A-S1 / B-S1 | Holding predicate / closure loop written three times; candidate build and retirement build twice | BI (same three sites) |
| A-S2 | `Held` proves less than its doc says | BI with B-7 (NOTE) |
| A-S3 / B-S3 | Acted operands leave through a mutex slot on the glue, cloning both operands | BI |
| A-S4 | `carrier_pair_decided` and `zero_against` stand side by side | UNI A |
| A-S5 | Only interim 3 says in code that it is interim | UNI A |
| A-S6 | `decided_glue` is about 270 lines | UNI A |
| A-S7 | `a_set_no_record_holds_…` ignores `undecided` | UNI A |
| A-S8 | `first_held` also names an unrelated closure | UNI A |
| A-S9 | Half-revolve "no in-box body reaches" is stated in the PR body only | UNI A |
| B-S2 | `verdict::Over` is a one-variant enum | UNI B |
| B-S4 | Three-walls row asserts the kept record only at a = 0.7 | UNI B |
| B-S7 | One-key-surgery "no test reaches" is a measurement with no guard | UNI B (kin to A-m8a, A-S9) |
| B-S8 | `Set::chained` is a hand-rolled O(n²) union-find | UNI B |
| B-S9 | `unread-carrier-use.counts` counts call sites, predates the PR | UNI B |
| B-S10 | Silent `continue`s in `OneRecordTokens::act` / `of_result` | UNI B (kin to A-m4) |

## 2. The tally

MAJORs in the two reports: **A-M1** only. B's MAJOR section reads "None."

**A-M1: ENTERS the tally.**
- (a) Unilateral and MAJOR: yes. Labelled MAJOR by A. B never describes the walled
  class and affirms the opposite (C7 "stands (executed)", "0 ok→refusal").
- (b) Class code / contract: yes, with a caveat. Located at `glue.rs`, `decided_glue`
  (the `NoRecordHolds` return); the claim is a base→head behaviour change of the
  public ops (built → refuse) and A proposes a regression row. Caveat, in A's words:
  "the code may be as intended; what is false is the report to Ev that the rule costs
  no body that built." I read that as a behaviour finding whose consequence is also a
  false claim, not a finding only about wording. If it is read as claim-only, the
  tally is 0.
- (c) Dedup: one defect; its three appearances (M1, C7, "SILENT in effect") count once.
- (d) Demonstrated by execution: yes. Command shown (`cargo nextest run -p sweep -E
  'test(/zz_review_probe::review_probe_walled$/)' --run-ignored all --no-capture`),
  output shown (base `BUILT f=10 … v=104.000000 t3ok`; head `ERR NoRecordHolds {…
  undecided: true }`), extent measured (33 of 310). Marked "DEMONSTRATED". A's
  proposed row was not itself run: "I ran the body through my probe, not this exact text."

**B: nothing to check; no MAJOR raised.**

**Tally = 1 (A: 1, B: 0).**

## 3. Unilateral MINORs

A only, whole findings: **6**. m1 (topic shared with B-8), m3 (contradicted by B
C10d), m4, m5, m6, m10. Partly unilateral: **2**. m8 parts (b), (c); m9 bullets 2–5.

B only, whole findings: **1**. B-5 (one bullet contradicted by A C11). Also B-SIL1,
a SILENT deviation B calls "Minor". Partly unilateral: **1**. B-4's second decision.

## 4. Severity divergences on bilateral findings

- A-n4 NOTE vs B-3 MINOR (torus witness reads both faces); C3 "stands" vs "partly falsified".
- A-n5/R1 NOTE vs B-2 MINOR (closure reading at the door); mutant red vs surviving.
- A-n5/R4 NOTE vs B-1 MINOR (∖ restatement at the result); mutant red vs surviving and unreached.
- A-S2 style vs B-7 NOTE (`Held`).
- A-m8(a) MINOR vs B-U1 unlabelled; A-n2 NOTE vs B-C12seed unlabelled.
- Same severity: A-m2/B-6, A-m7/B-4, A-m9 bullet 1/B-6 (all MINOR).
- Claim statuses that differ: C3, C4, C7, C10(d). Both mark C10(e) and C11 falsified.

## 5. Interruption, truncation, or sight of the other's work

Neither report stops mid-section; both end with complete "executed / read only" lists.
Coverage limits each states:
- B: "glue.rs read to l. 1100 of 1342" (A: read "end to end, 1,342 lines").
- B: "A process slip, disclosed": a cleanup glob moved tracked probe files; "The first
  walks run is void", rerun after restoring.
- B: MINOR 3 "BY-INSPECTION (no torus body built)"; MINOR 4 "the history is shallow".
- B's mutants are Mk1, Mk2, Mk3, Mk6; Mk4 and Mk5 appear nowhere.
- A: C10(a) "not re-run in full"; "The slow set was not run under" R14; the hosted log
  was "read by a helper and spot-checked by me"; m4 is BY-INSPECTION; m5 "not reached
  by a body". A's mutants are R1, R2, R4, R7, R8, R9, R14 ("seven"); the other numbers
  appear nowhere.

Sight of the other's work: both deny it (A: "Nothing glimpsed"; B: "No other review …
was fetched, opened or seen"). Neither cites the other's ids, probes or mutant names
(A `R*`, `review_probe.rs.txt`, `mutants.py.txt`; B `Mk*`, `probes/…`, `mutants.sh`).
Shared structure (C1–C12, Q1–Q8, the three rubric rows) is consistent with a common
brief; B says "as briefed". Both score the rubric 3/3/3, and both rubric lines open
"The PR body is unusually candid". That is the one shared phrase I found; the text
does not show where it comes from.
