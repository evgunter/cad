# PR 8523 — blind correspondence coding (A vs B)

Instrument: `docs/DUAL-REVIEW-PROTOCOL.md` rules 5–7. Inputs read: `A.md`, `B.md`
in this directory, and nothing else about the pull request. No source file was
opened: every merge below is decided from the symbols the two reports name.
Rule 6(e) (fair pair) is not coded here.

## 1. Verdicts

| | Verdict (rule 5 ladder) | Rubric (idiom / tests / doc honesty) |
|---|---|---|
| A | APPROVE-WITH-FIXES | 4 / 3 / 3 |
| B | APPROVE-WITH-FIXES | 4 / 3 / 3 |

Both read the hosted gate on the frozen head as RED on rows they attribute to
main, and both end "Holding for a delta read".

## 2. Counts as each report labels them

| | MAJOR | MINOR | NOTE | Style |
|---|---|---|---|---|
| A | 1 (M1) | 8 (m1–m8) | 7 (n1–n7) | 9 (S1–S9), plus a "Class" line |
| B | 1 (item 1) | 11 (items 2–12) | 6 (items 13–18) | 12 bullets with a finding, plus a Q8 coverage line and a "Class" line |

Unlabelled material outside those sections: A has "Claims, briefly", "Gate",
"Spec deviations"; B has "Spec deviations" (with "Dispatch corrections") and
the gate reading under "Executed".

## 3. Correspondence table

Demonstration is recorded as each report states it. "unlabelled" means the
report gives no DEMONSTRATED / BY-INSPECTION word for that item.

### 3a. MAJOR, MINOR and NOTE findings

| # | Finding | A: item, severity | B: item, severity | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | The copy is not the plain build at `Dual<Interval>` (a D-rod filleted on one crease: 2 edges and 2 rows differ; the dual's enclosures are wider) | — | 1, MAJOR | UNILATERAL-B | code / contract-API, with a test-gap half (see section 6, item 1) | — | DEMONSTRATED BY EXECUTION (differing copy measured; a pushed row pins it) |
| F2 | The comparison `stored_differences` never reads an approximating surface's `OffsetCertificate` | M1 (first half), MAJOR | 6, MINOR; also B's verdict paragraph and rubric ("one arm uncovered") | BILATERAL — severity divergence MAJOR / MINOR | test-gap | DEMONSTRATED BY EXECUTION (red pushed row; the `approx_earned` tamper mutant survives every author row) | BY-INSPECTION (a probe was run, and on its fixture the certificate came out equal, so it showed no difference) |
| F3 | Copy-out drops the offset certificate's round count (`rounds`) on re-derivation | M1 (second half), MAJOR | 7, MINOR | BILATERAL — severity divergence MAJOR / MINOR | code | DEMONSTRATED BY EXECUTION (source `rounds: 7`, copy `rounds: 0`) | BY-INSPECTION, likely ("the fixture's count is 0, so I could not show a moved value") |
| F4 | The derive clones a certificate whose type names no `T`; the four compile-fail pins are `T`-generic only | m1, MINOR | 9, MINOR | BILATERAL — same severity | code / contract-API | DEMONSTRATED BY EXECUTION (scratch probe p2) | BY-INSPECTION |
| F5 | The derive keeps a tangent in a field that reaches `T` through another type parameter | m2, MINOR | 8, MINOR | BILATERAL — same severity | code | DEMONSTRATED BY EXECUTION (probes p1, p11) | DEMONSTRATED BY EXECUTION (scratch crate) |
| F6 | The `Approx` arm of the `Surface` map is built through accessors, not a destructure, so an added field is dropped silently; the "no `..`" sentence is false for it | m3, MINOR | 5, MINOR | BILATERAL — same severity | code (with a false PR-body sentence) | BY-INSPECTION | BY-INSPECTION |
| F7 | The filed finding names `cover.rs` as a reader; the production reader is in `clearance.rs` | m4, MINOR | 12, MINOR | BILATERAL — same severity | doc-or-claim-only | BY-INSPECTION + grep | unlabelled ("Confirmed", by reading) |
| F8 | The stated account of why a plain build differs from its copy covers the minority class (521 of 528 loci are "plain carries none") | m5, MINOR | — | UNILATERAL-A | doc-or-claim-only | BY-INSPECTION | — |
| F9 | No test row reaches a refusal; no `CopyOutError` variant is constructed by a test | m6, MINOR | — | UNILATERAL-A | test-gap | "DEMONSTRATED by grep" | — |
| F10 | `CopyOutError::Unlinked` folds unlike causes; the band's error is dropped; no `Display` | m7 (all but its last sentence), MINOR | 10, MINOR; plus Style Q7 ("no `Display`, states no standing") | BILATERAL — same severity | contract-API | BY-INSPECTION, likely | BY-INSPECTION, sure |
| F11 | The edge re-mint passes `Origin::Callers` where `policy_lane` defines `Origin::Kernels(site)` | m7 (last sentence), MINOR | — | UNILATERAL-A | code | BY-INSPECTION, likely | — |
| F12 | A mutant that drops the stated pair image survives the fast rows | m8 (first mutant), MINOR | 4 (first mutant), MINOR | BILATERAL — same severity | test-gap | DEMONSTRATED BY EXECUTION (surviving mutant) | DEMONSTRATED BY EXECUTION (surviving mutant) |
| F13 | A mutant that drops `null_faces` survives the fast rows | m8 (second mutant), MINOR | — | UNILATERAL-A | test-gap | DEMONSTRATED BY EXECUTION (surviving mutant) | — |
| F14 | A mutant that certifies every edge at the first edge's reach survives the fast rows | — | 4 (second mutant), MINOR | UNILATERAL-B | test-gap | — | DEMONSTRATED BY EXECUTION (surviving mutant) |
| F15 | A mutant that maps the carrier from `reading` rather than `stored` survives the fast rows | — | 4 (third mutant), MINOR | UNILATERAL-B | test-gap | — | DEMONSTRATED BY EXECUTION (surviving mutant) |
| F16 | A row's doc names "a row carried as it is" as its mutant, and that mutant leaves the author's fast rows green | — | 2, MINOR | UNILATERAL-B | test-gap | — | DEMONSTRATED BY EXECUTION (surviving mutant; B's pushed row is red under it) |
| F17 | An edge's `authority` replaced by `Derived` leaves the author's fast rows green | — | 3, MINOR | UNILATERAL-B | test-gap | — | DEMONSTRATED BY EXECUTION (surviving mutant; B's differential is red under it) |
| F18 | The cost claim is unguarded and lives only in the PR body | n4, NOTE | 11, MINOR; plus Spec deviations ("owed cost answers are in the PR body, not `work/`") | BILATERAL — severity divergence NOTE / MINOR | test-gap / claim (see section 6, item 5) | DEMONSTRATED (re-measured; the numbers agree with the claim) | unlabelled (re-measured; same order as the claim) |
| F19 | `Mapping::new` admits any sealed lift, so the map itself is not base-only; only `copied_out` fixes `ValueChannel` | n1, NOTE | 15, NOTE | BILATERAL — same severity | contract-API | DEMONSTRATED BY EXECUTION (probe p10) | DEMONSTRATED BY EXECUTION |
| F20 | The surface memo is per call: two bodies sharing one spline payload hold two after copying, and `chart_region` compares payload addresses | n2, NOTE | — | UNILATERAL-A | code (latent) | BY-INSPECTION, likely | — |
| F21 | `rekeyed` reads slotmap's opaque `as_ffi` layout; a free slot's version is not kept | n3, NOTE | 14, NOTE | BILATERAL — same severity | code | BY-INSPECTION, sure | unlabelled |
| F22 | New dependency edge: `geom-core`'s plain build now compiles `syn`, `quote`, `proc-macro2` (pinned, already locked) | n5, NOTE | 18, NOTE | BILATERAL — same severity | none stated (informational) | unlabelled | unlabelled |
| F23 | The PR body does not name what the merge re-ported | n6, NOTE | "Dispatch corrections", unlabelled severity | BILATERAL — NOTE / unlabelled | doc-or-claim-only | unlabelled | unlabelled |
| F24 | The merge commit's own change is the derive's where-clause; no in-tree type needs it | n7, NOTE | 17, NOTE | BILATERAL — same severity | none stated (informational) | unlabelled (read) | "read and exercised by my probes" |
| F25 | Derive shapes: several work and are pinned nowhere; loud failures include a field named `by` (E0308) | "Claims" 6 (unlabelled) and S9 (Style, likely) | 16, NOTE | BILATERAL — severity divergence Style / NOTE | test-gap (see section 6, item 6) | DEMONSTRATED BY EXECUTION (probe p8) | DEMONSTRATED BY EXECUTION ("run") |
| F26 | The reach read off the source brings nothing source-only into the copy | "Claims" 2 (unlabelled; idempotence row green) | 13, NOTE | BILATERAL — unlabelled / NOTE (see section 6, item 7) | none (a confirmation, no defect) | DEMONSTRATED BY EXECUTION (green pushed row) | DEMONSTRATED BY EXECUTION ("DEMONSTRATED equal": 60 edges, five bodies, both duals) |

Merges and splits made under rule 6(c):

- **A's M1 is split into F2 and F3**, because B raises the same two things as
  two separate items (6: the comparison does not read the certificate; 7: the
  count is dropped). They are two defects: one in the comparison instrument,
  one in copy-out. Both halves are bilateral, so the split does not change
  how M1 is coded against rule 6(a).
- **A's m7 is split into F10 and F11.** Its last sentence (`Origin::Callers`)
  is about the provenance origin of a re-minted edge, which is a different
  defect from the refusal type's shape, and B never mentions it.
- **B's Style Q7 bullet "`CopyOutError` has no `Display`" is merged into
  F10**: A says the same thing inside m7.
- **A's m8 and B's 4 are split per mutant** (F12–F15). Each survivor is a
  separate unobserved input; one of them is shared and the others are not.
  The other reading is in section 6, item 2.
- **A's S9 and A's "Claims" 6 are merged into F25** against B's item 16.
- **B's Spec-deviations line on the cost answers is merged into F18.**

### 3b. Style findings that correspond

| # | Finding | A | B | Coding |
|---|---|---|---|---|
| S-a | Two methods named `map_scalar` on `Surface` (one carries an approximating surface's certificate, one drops it); three ways to cross scalars | S1, sure | Q1 first bullet, sure | BILATERAL |
| S-b | `EdgeCurve`'s map re-spells `restated_spec()` | S2, sure | Q1 third bullet (first half), likely | BILATERAL |
| S-c | `by: &mut Mapping` mutates nothing; `Mapping` wraps one `&dyn Lift` | S3, sure | Q7 first bullet, sure | BILATERAL |
| S-d | The corpus row's floor `compared >= 34` and its `_ => vec![]` arm | S4, likely | Q3 second bullet, likely | BILATERAL |
| S-e | `stored_differences` compares `carrier` and `reading` by mapped numbers only, and is blind to what the map does not visit | S5, likely; "Class" line | Q3 first bullet, sure | BILATERAL |
| S-f | The surface-payload match is written twice in `copy_out.rs` (`copied_out`, `sharing`) | S7 (second half), likely | Q1 third bullet (second half), likely | BILATERAL |
| S-g | `copy_out.rs` reads `body.curves` and `body.pcurves` raw, which the `live` census cannot see | S8, unsure | Q2/Q4 bullet, likely | BILATERAL |
| S-h | "Total by the compiler" is overstated | "Class" line; rubric | Q5 bullet, sure | BILATERAL — a restatement of F4–F6, not a separate underlying finding |

Style items with no counterpart:

- A: S6 (`finished_differences` compares four fields by `Debug`; elision unchecked); S7 first half (a pointer cast to `usize` as a map key).
- B: Q1 second bullet (the `OnPair` match now stands in three files with a wildcard; `edge_earned` is a second re-certification recipe; the finish certifies each edge again); Q7 (`edge_wedge_reach` builds a `WedgeReach` per edge); Q2 (status sentence in the `copy_out.rs` module doc); Q6 (about 250 lines of comparison in `src` behind `test-support`); the `At<U>: 'static` leftover inside the Q7 `Mapping` bullet; the `<T, U>` signature remark inside the Q3 bullet.

### 3c. Unlabelled items (no MAJOR / MINOR / NOTE label)

- Two existing topo gates join the slow set in this PR, in a commit message only — B, Spec deviations ("Silent"); A —. UNILATERAL-B.
- Dispatch correction: knots are not plain cloned `f64` — B; A —. UNILATERAL-B. (A's "Claims" 1 says cloned `f64` numbers are already the base value, and does not raise the correction.)
- Gate reading: BILATERAL. Both name the same hosted run and the same five red rows. They diverge on one fact: A found no `work/green` row for the `pncad` audit row; B cites one by name.
- Reported deviations: each lists different ones. A: three types matched in `copied_out` rather than the trait; editor-core node values left to a later unit; the filed finding. B: `Mapping::shared` removed; the corpus hook not in the diff.

## 4. Tally candidates (rule 6 (a)–(d))

**F1 — B's item 1 — qualifies.** It is UNILATERAL-B and raised as MAJOR: A
never mentions a `Dual<Interval>` divergence and states the opposite for its
own bodies ("holds on my documents at both duals"; its `Dual<Interval>` row is
green on a box, a union and a one-edge fillet). It has no counterpart to merge
with. B states it as DEMONSTRATED, by a measured differing copy and a pushed
row. Its class is within rule 6(b) on the primary reading, which is the one
open point: see section 6, item 1.

**A's M1 (F2 + F3) — does not qualify. Clause (a) excludes it.** It is
BILATERAL with a severity divergence: B raises the comparison's blind spot as
MINOR item 6 and the dropped round count as MINOR item 7, and names the arm
again in its verdict paragraph. It would meet (b) and (d) on A's side (a red
pushed row and a measured `rounds: 7` against `rounds: 0`); B's two items are
BY-INSPECTION.

There are no other MAJORs.

## 5. Unilateral MINORs, each direction

Raised by A only:

- m5 (F8): the account of why a plain build differs from its copy covers the minority class.
- m6 (F9): no row reaches a refusal.
- m7, last sentence (F11): `Origin::Callers` on the edge re-mint.
- m8, second mutant (F13): `null_faces` dropped survives.

Raised by B only:

- 2 (F16): the "row carried as it is" mutant survives the row whose doc names it.
- 3 (F17): the `authority` → `Derived` mutant survives.
- 4, second mutant (F14): every edge certified at the first edge's reach survives.
- 4, third mutant (F15): the carrier mapped from `reading` survives.

Sub-points inside bilateral MINORs that only one side makes: in F10, B alone
says the walk-unreachable states should be `unreachable!` and that
`edge_wedge_reach` fails two ways; A alone says `half_edge_carrier`'s and
`surface()`'s errors are discarded for a fixed string and that there is no
recourse.

## 6. Unsure codings, with the two readings

1. **F1's defect class (this decides whether the tally has one entry or
   none).**
   - Reading taken: code / contract-API with a test-gap half. B reports a
     measured behavioural divergence from a design clause it quotes (DL1), and
     says every row and the corpus run are `Dual64` only.
   - Other reading: doc-or-claim-only, excluded by clause (b). B says the
     divergence is "not caused by this PR", that the copy still finishes, and
     that what is owed is "the claim scoped to Dual64 in the PR/docs, and the
     divergence filed".
2. **Granularity of the surviving-mutant findings (A m8, B 4).**
   - Reading taken: one finding per mutant, giving 1 bilateral, 1 unilateral-A
     and 2 unilateral-B.
   - Other reading: one finding, "the fast rows do not observe copy-out's
     inputs", giving a single bilateral MINOR. The counts then become
     16 / 4 / 3.
3. **A's M1 as one finding or two.** Taken as two (F2, F3) because B separates
   them. As one, it is a single bilateral row and the bilateral count drops by
   one. Either way it is bilateral.
4. **F9 against B's item 6.** B's probe reports a typed `ApproxUnfitted`
   refusal at `Interval` and `Dual<Interval>`, so B executed one refusal path.
   B does not say that no test row reaches a refusal, so F9 is coded
   UNILATERAL-A. The other reading is a passing bilateral mention.
5. **F18's class.** "Not guarded" reads as test-gap; "lives only in the PR
   body" reads as claim-only. Both reports say both. It is bilateral, so the
   tally is unaffected. The demonstration labels attach to the re-measurement,
   which agrees with the claim; the unguarded part is by inspection on both
   sides.
6. **F25.** B's item 16 lists derive behaviours without calling anything a
   defect; A's S9 says the working shapes are pinned nowhere. Coded BILATERAL
   on the shared observations. The other reading: A's "no rows of its own" is
   a UNILATERAL-A style item and B's 16 a UNILATERAL-B NOTE.
7. **F26.** Both are confirmations with no defect, reached by different
   checks (A: a copy copied again equals itself; B: the reach equals the base
   body's bit for bit). Coded BILATERAL on the shared subject. The other
   reading: B's 13 is a UNILATERAL-B NOTE.
8. **A's m6 demonstration label.** A writes "DEMONSTRATED by grep". A grep is
   not one of rule 6(d)'s listed forms. It is a MINOR, so nothing turns on it.
9. **Surviving mutants and rule 6(d).** The rule lists "a surviving mutant
   gone red". B's 2 and 3 have a pushed row that is red under the mutant. A's
   m8 and B's 4 have survivors and no row that turns them red; both reports
   still label them DEMONSTRATED, and they are recorded that way. All are
   MINOR.

## Totals

MAJOR / MINOR / NOTE-level rows (F1–F26): **16 BILATERAL, 5 UNILATERAL-A,
5 UNILATERAL-B.**
Severity divergences among the bilateral rows: F2 and F3 (A MAJOR / B MINOR),
F18 (A NOTE / B MINOR), F25 (A Style / B NOTE), F23 and F26 (one side
unlabelled).
Style rows: 8 bilateral (one a restatement); 2 A-only; 6 B-only.
Unlabelled: 2 B-only, plus the bilateral gate reading.
