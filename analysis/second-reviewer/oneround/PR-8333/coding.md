# PR-8333: blind coding of reports A and B

Source: `A.md` and `B.md` only. Both verdicts: NOT-MERGEABLE-AS-IS. Ids are each report's own; A's style items are written A-S1..A-S17, B's are S1..S16 in its text. B numbers its MAJORs M1..M3 and then starts its MINORs at 3, so **B-M3 and B-3 are different findings**. Unnumbered items get a made-up id (A-L1c, B-L9b, B-L12b, B-run). Correctness of findings is not judged.

## 1. Findings

| id | sev (own label) | claim | coding |
|---|---|---|---|
| A-M1 | MAJOR | A face with no boundary edge refuses every touch inside it (`face_reach_below` gives `NoEdge`, then `Curved(Unreadable)`); the base decided it | BILATERAL with B-M2; same severity |
| B-M2 | MAJOR | same: lone-vertex-only face, `tangent_sectors` base `Ok`, head `Err(Curved(Unreadable))` | BILATERAL with A-M1 |
| A-M2 | MAJOR | Corners beside a much shorter or longer edge, `Rest` on the base, refuse `InBand` on the head; a drawn direction takes the lesser arm | BILATERAL with B-M1; same severity. Merged: A-L9, B-L9 first item |
| B-M1 | MAJOR | same: every direction drawn in a sector is levered at the sector's shortest edge; window is `escalate / h` | BILATERAL with A-M2 |
| A-M3 | MAJOR | `recourse_roster::every_decided_name_is_read` red on the head, green on the base (`settle_at_bounds` is an undeclared carrier); the hosted run did not select it | BILATERAL with B-M3; same severity. Merged: B-L13 |
| B-M3 | MAJOR | same test, same failure text | BILATERAL with A-M3 |
| A-M4 | MAJOR | The acceptance is not pinned: 8 of 12 mutants of "both bounds" / "lesser arm" survive topo's `ci` set | BILATERAL with B-4 and B-5a; **severity diverges (MAJOR / MINOR)**. Merged: A-S13, B-S12 |
| B-4 | MINOR | same: 15 of 18 mutants survive | BILATERAL with A-M4 |
| B-5 | MINOR | (a) `departure_feed_rows` cannot go red when a bound is dropped; (b) its stated far distance `√101` is wrong (`√(101+1/99)`) | (a) BILATERAL, merged into B-4 / A-M4 (A's mutant D, B's mutant O). (b) UNILATERAL B |
| A-5 | MINOR, SILENT | `Dir::side` / `settle_side` / `off_reach` read at the probe's own arm, never the lesser of two; L2 falsified in its letter | UNILATERAL A. **CONTRADICTED BY THE OTHER**: B's L2 "Stands as built … every decision site I read goes through `settle_at_arm` … at the lesser arm" |
| A-6 | MINOR, SILENT | The lane's differential base `5f13b8434` is not main; it holds the lane's own commits (A: 551 lines) | BILATERAL with B-3; same severity |
| B-3 | MINOR, SILENT | same (B: +458 −99 over 5 files); the claim survives a re-run from `2417cd6b9a` | BILATERAL with A-6 |
| A-7 | MINOR | The door's main entry `Distance::departure(Rise(Vec3), n: Vec3, arm)` takes bare vectors; `UnitVec3::squared` normalizes whatever it gets; L3 falsified | BILATERAL with B-9; same severity |
| B-9 | MINOR | same | BILATERAL with A-7 |
| A-8 | MINOR | `settle_at_bounds`' doc ("the one implementation … every both-bounds reading comes through it") is untrue: `read_off` and `decide_at_levers` call `agreed` directly | BILATERAL with B-13; **diverges (MINOR / NOTE)** |
| B-13 | NOTE | same, plus: nothing gates its callers | BILATERAL with A-8 |
| A-9 | MINOR, SILENT | `rest::on_carrier` no longer answers for a curved bound; undisclosed | BILATERAL with B-12; **diverges (MINOR / NOTE)** |
| B-12 | NOTE, SILENT | same (drawn rays and curved bounds) | BILATERAL with A-9 |
| A-10 | MINOR, SILENT | Three deferrals have no file: `outward` as `UnitVec3`; the two-cubes body; the centre-depth row | BILATERAL with B-8; same severity, same three items |
| B-8 | MINOR | same | BILATERAL with A-10 (B does not label it SILENT) |
| A-11 | MINOR, SILENT | The acceptance's decision counts by reader, and refusals/Zeros per lever function, are absent from the PR body | UNILATERAL A (documentation) |
| A-12 | MINOR, SILENT | No oracle fuzz reads the direction picture; every fuzzer still builds `Cone<T, Point3>` | UNILATERAL A (test-gap). B ran the same fuzzers on both trees and does not raise it |
| A-13 | NOTE | The slack rule returns Zero where the approved `AllZero` sentence proves none; pre-existing | BILATERAL with B-11; **diverges (NOTE / MINOR)** |
| B-11 | MINOR | same, plus: it carries over to `Reading::charged`, where no coincidence was decided | BILATERAL with A-13 |
| A-14 | NOTE | L8(a): the nappe centre's arm `l` is longer than the nappe's depth along its axis; "in-band to definite" is incomplete | BILATERAL with B-10; **diverges (NOTE / MINOR)** |
| B-10 | MINOR | same, BY-INSPECTION, "a strain, not a defect" | BILATERAL with A-14 |
| A-15 | NOTE | `off_reach` measures the slack at the probe's own arm; `zero_over` at the lesser of the arc's two | UNILATERAL A. B's L2 text says both divide "by the smallest length" and are sound, which reads the opposite way |
| A-16 | NOTE | On `Dir` a crossing is "confirmed" by the same reading twice (`near(q)` is `q`); cause of 45 `InBand → Crossing` moves | UNILATERAL A. Nearest in B is S6 (another repeated read, at `Cone::winds`), a different site |
| A-17 | NOTE | Five slow-set source walks are red on main itself | BILATERAL in part with B-run: B tables three of the five (`face_normal`, `pcurves`, `live`) as red on both trees; not `boolean…offer_rows` or `euler…a_fan_mev_rebases` |
| B-run | unnumbered | Besides the three above: two `geom-brep` window-oracle slow rows failed (one red on the base too, one a per-run seed) | UNILATERAL B for these two rows |
| A-18 | NOTE | The L2 counterexample is decided correctly (offset +0.073); opposite directions' middle is NaN and refuses | BILATERAL, no defect: B's L2 text (+0.0729) and B-6's last sentence agree |
| B-6 | MINOR | `Dir::mid` / `references` is ill-conditioned for a wedge near half a turn; at f64 the mid reads decidedly off its own plane | UNILATERAL B. A reports only the exact-opposite NaN case |
| B-7 | MINOR | "Excluded by type" is not: a link of points takes horns and lobes, and `one_material` reads a horn-only one as `Rest` | BILATERAL with A-L1c / A-S4; **diverges (MINOR / caveat and style)**. The L8(d) lines disagree: A "stands … an improvement", B "not excluded by type" |
| A-L1c | caveat, no label | `Link::of_tangent` is generic, so a `Link<T, Point3>` with horns type-checks and `one_material` would not read them | BILATERAL with B-7 |
| B-14 | NOTE | `Dir::row` and `apex_rows::ex` are an uncounted second spelling of a row's stated arm | UNILATERAL B |
| B-15 | NOTE | Counts of moves between refusals and newly decided bodies; no `Rest ↔ Crossing` flip in 22,842 bodies | BILATERAL in kind, no defect: A gives its own move table in A-M2 (93 moves, 77 toward a decision) |
| B-16 | NOTE | The re-baselined apex row is right | BILATERAL, no defect: A's L6 says the same |
| B-L9b | unnumbered | A curved bound's tangent levered at its edge's far distance fits neither approved sentence; already has a home | UNILATERAL B |
| B-L12b | unnumbered | The second unit should also inherit `Reading.own` | UNILATERAL B |

SILENT labels: A marks 5, 6, 9, 10, 11, 12; B marks 3 and 12. Shared: A-6/B-3 and A-9/B-12.

### Style

| id | claim | coding |
|---|---|---|
| A-S1 / B-S1 | `fan` and `turned` are one builder written twice | BILATERAL |
| A-S2 / B-S3 | Straddle names declared twice and spelled as bare literals (A "four times", B "five") | BILATERAL |
| A-S3 / B-S7 | `second_order::second` opens with `let _ = rd;` then reads `rd.band` | BILATERAL |
| A-S4 / B-S10 | `tangent()` and its guards on a link of points; the split is not carried by the type | BILATERAL (same defect as B-7) |
| A-S5 / B-S4 | `Picture` methods only one impl can mean | BILATERAL |
| A-S9 / in B-9 | The doors row counts constructor names, not a property | BILATERAL |
| A-S10 / B-S2, B-S7 | `rise_sign` and `toward` are the same body (B: seven spellings); `parting` is a one-line forward | BILATERAL |
| A-S12 / B-S13 | `cover-kind-match.readers`' two new reasons (A: unguarded; B: not the mechanism) | BILATERAL, same text flagged, different objection |
| A-S13 / B-S12 | Row docs promise more than the row pins | BILATERAL (merged with A-M4 / B-4) |
| A-S14 / B-S15 | `one_material` / `one_material_tangent`: not written twice, told apart by name only | BILATERAL |
| A-S16 / B-S9 | `link.rs` has accumulated (8,074 lines); the apex reader wants its own module | BILATERAL |
| A-S6 | `Pictured` beside `Picture` with `#[expect(private_bounds)]` | UNILATERAL A |
| A-S7 | Docs on `Sector`, `Link::pieces`, `Sector::bounds`, `Cone` still speak points | UNILATERAL A (same class as B-S8, other sites) |
| A-S8 | `Dir`'s doc says "holds no point" above the field `far` | UNILATERAL A |
| A-S11 | `reach_below` takes two positional `bool`s | UNILATERAL A |
| A-S15 | A 110-column comment line; `unread` built early | UNILATERAL A |
| A-S17 | `UnitVec3::squared` re-normalizes `outward` inside loops | UNILATERAL A |
| B-S5 | `Picture::offset` is metres in one impl, a pure number in the other | UNILATERAL B |
| B-S6 | `ArcReach` is meaningless for `Dir` and still walked | UNILATERAL B |
| B-S8 | `link.rs`'s and `second_order.rs`'s headers describe the file before this unit | UNILATERAL B (same class as A-S7) |
| B-S11 | The unit row carries a stale "Progress" paragraph | UNILATERAL B |
| B-S14 | `Dir::row` / `row_line` are test constructors in the production type | UNILATERAL B |
| B-S16 | `settle_at_bounds`' genericity over `E` has one user | UNILATERAL B |

## 2. The tally

**Result: 0 findings enter the tally (0 from A, 0 from B).** Every MAJOR in either report fails (a): the other report raises the same defect.

| MAJOR | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) demonstrated by execution in the text | enters |
|---|---|---|---|---|---|
| A-M1 | NO: B-M2 raises it, also MAJOR | code | one defect with B-M2 | yes: `cargo nextest run -p topo -E 'test(rv_a_corner_resting_inside_a_whole_sphere_face)'`, base `Rest`/`Crossing`, head `Unread(Curved(Unreadable))` | no |
| A-M2 | NO: B-M1, also MAJOR | code | one defect with B-M1 | yes: battery table (10 `Rest → InBand`, 14 decided-to-refused readings) and the `class.rs` lift table; probe files named, no command line printed | no |
| A-M3 | NO: B-M3, also MAJOR | code / contract | one defect with B-M3 | yes: the nextest command, `FAIL … recourse_roster.rs:310`, base PASS | no |
| A-M4 | NO: B-4 raises it as MINOR (with B-5a), so it is BILATERAL | test-gap | one defect with B-4, B-5a, A-S13, B-S12 | yes: 12-mutant table, 8 survive, over `cargo nextest run -p topo --profile ci` | no |
| B-M1 | NO: A-M2, also MAJOR | code | one defect with A-M2 | yes: the lift-by-post-height table; 60 of 450 and 59 of 15,552 bodies rested on the base and refuse on the head; no command line printed | no |
| B-M2 | NO: A-M1, also MAJOR | code | one defect with A-M1 | yes: probe base `Ok(1 pieces)`, head `Err(Curved(Unreadable))`; no command line printed | no |
| B-M3 | NO: A-M3, also MAJOR | code / contract | one defect with A-M3 | yes: the same command, FAIL text, base PASS | no |

A-M4 is the one MAJOR whose counterpart is not a MAJOR. It passes (b), (c) and (d) and is excluded on (a) alone, because B-4 states the same defect with its own mutant table.

## 3. Unilateral MINORs

**A only: 3**
1. A-5: `Dir::side` at one arm (contradicted by B's L2 "stands as built").
2. A-11: decision counts absent from the PR body (documentation).
3. A-12: no oracle fuzz reads the direction picture (test-gap).

**B only: 2**
1. B-6: `Dir::mid` ill-conditioned near half a turn (measured values shown).
2. B-5(b): the `√101` far distance is wrong. This is a residual sub-claim; the rest of B-5 is bilateral.

## 4. Severity divergences on bilateral findings

1. Unpinned acceptance / surviving mutants: A-M4 **MAJOR**, B-4 (+B-5a) **MINOR**.
2. `settle_at_bounds` doc overclaim: A-8 MINOR, B-13 NOTE.
3. `on_carrier` silent change: A-9 MINOR, B-12 NOTE.
4. Slack rule's Zero: A-13 NOTE, B-11 MINOR.
5. Nappe centre's arm `l`: A-14 NOTE, B-10 MINOR.
6. Point link can hold horns: A a per-claim caveat plus style item (A-L1c, A-S4, "likely"), B-7 MINOR and DEMONSTRATED; opposite L8(d) verdicts.
7. Slow walks red on main: A-17 a numbered NOTE, B an unnumbered table in its run section.

Same severity on both sides: A-M1/B-M2, A-M2/B-M1, A-M3/B-M3, A-6/B-3, A-7/B-9, A-10/B-8.

## 5. Interruption, truncation, or sight of the other's work

**Truncation.** Neither report is cut off; each ends with a complete "What I executed, and what I only read" section. Internal counts add up (A: 4 MAJORs, 12 mutants with 4 red and 8 surviving; B: 18 mutants with 3 red and 15 surviving).

**Signs of re-ordering or partial work in B.**
- B's MINORs start at 3 after MAJORs M1..M3, so "M3" and "3" coexist. That numbering fits a state with two MAJORs when the MINORs were numbered.
- B's mutant letters run A..O, Q, S, T; P and R are absent, though the stated count of 18 matches the rows.
- B stopped a full slow-set run on purpose at 256 of 860 ("I stopped it").
- Rows R1..R5 "were not compiled verbatim"; R6 and R7 were "NOT run against the mutants".

**Stated gaps in A.**
- `link.rs` not read end to end; the A-M2 cause "not traced decision by decision", with "a second lesser arm … I did not identify".
- The hosted log was "read … by a helper", and the 21 slow walks are "the helper's list". The helper is not described as a reviewer.
- A did not run `run-gates.sh` (B did). A ran default ε only.

**Sight of the other's work.** No evidence in either text.
- A states isolation at the top; B states it at the end. B adds one disclosed exposure: log lines 1608–1628 on main "printed as one-line headings … name no review of this PR".
- Neither cites the other's ids, probes or figures.
- The probes differ: for the edgeless face, A rests a corner on a built ball and B calls `tangent_sectors` directly. The mutant sets and base-diff figures differ too (12 vs 18; 551 lines vs +458 −99).
- Shared vocabulary (DEMONSTRATED, SILENT, L1..L13, Q1..Q8, the rubric) and shared hosted-run figures (10,833; 2,809; 23 of 2,970; 7,191) read as coming from one dispatch and one job log.

## Counts

Defect pairs in the main table (deduped): **13 BILATERAL**: 3 MAJOR/MAJOR, 1 MAJOR/MINOR, 3 MINOR/MINOR, 2 MINOR(A)/NOTE(B), 2 NOTE(A)/MINOR(B), 1 caveat(A)/MINOR(B), 1 NOTE(A)/unnumbered(B, partial). Three more bilateral rows carry no defect (A-18, B-15, B-16).

| | MAJOR | MINOR | NOTE | unnumbered | style |
|---|---|---|---|---|---|
| UNILATERAL A | 0 | 3 (A-5, A-11, A-12) | 2 (A-15, A-16) | 0 | 6 |
| UNILATERAL B | 0 | 2 (B-6, B-5b) | 1 (B-14) | 3 (B-L9b, B-L12b, B-run) | 6 |

Style: 11 of A's 17 items and 10 of B's 16 are bilateral.
