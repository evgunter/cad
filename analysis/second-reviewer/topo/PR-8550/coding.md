# PR 8550: the blind coding

Coded from `A.md` and `B.md` alone, under `docs/DUAL-REVIEW-PROTOCOL.md`
rules 6 and 7 as `docs/SECOND-REVIEWER-PROTOCOL.md` rule 2 carries them
over. `PR-8550.md` (the mapping and the pre-note) was not read.

Coder: Opus 5.5 (subagent, 2026-12-09).

## Blinding exposure

The reports carry their dispatch-order labels in artefact names:

- A: target directory `topo-rv8550-R2-target`, mutant switch
  `RV8550_MUTANT`, test module `mod rv8550_r2`.
- B: target directory `topo-rv8550-R1-target`, mutant switch
  `R1_MUTANT`, rows prefixed `r1_`.

Under the protocol R1 is always the Fable reviewer, so the reports
expose A = R2 (the drawn arm) and B = R1 (Fable). They do not expose
the arm. This coding applies rule 6's criteria finding by finding and
does not lean on which reviewer is which, but the exposure is recorded
here so the row can flag it.

## Bilateral findings

| # | Finding | A | B | Severity divergence |
|---|---|---|---|---|
| 1 | The refusal side of the class reading is unpinned: cell reading, description reading, facing, edge samples, worn-outside rule and the curved arm's refusing side all survive mutation; the curved arm is pinned for availability only. | M2 (executed, mutants) | M2 (executed, mutants) | none (MAJOR / MAJOR) |
| 2 | A planar face with a curved edge is read at vertices plus `CERT_SAMPLES` interior samples, not bounded, so the class holds with a rim point past ε (`one_record.rs:435-445`). | m4 (executed, 1.015ε) | M1 (executed, 1.05ε, reachable at a real door) | **MINOR / MAJOR** |
| 3 | README `[topo.one-record.kept]` says "first-written"; the merge passes arena order, and the PR deleted the distinguishing sentence. | m5 (inspected) | m4 (inspected) | none (MINOR / MINOR) |
| 4 | The PR body's "untracked" for the slow-set reds is partly wrong: some census hits already have `work/` rows. | m6 (executed on base) | m3 (executed on merge-base) | none (MINOR / MINOR). They differ on which hits are untracked: A names `offset_axial.rs` only; B names `injective.rs` and `offset_axial.rs`. |
| 5 | The `Unread` text blames the input and offers "tighten ε" though `Unread` ranks `Limit`, and it conflates several causes (a failed cover ball prints "no bound" for a kind that has one). | NOTE (executed) | m2 (inspected) | **NOTE / MINOR** |
| 6 | `crates/sweep/src/revolve/partial.rs:319-325` maps other merge refusals to `unreachable!`, so a `ClassUnheld` there could panic. | NOTE (unsure, inspected) | inside m1 (a sub-bullet) | **NOTE / MINOR** (as part of B-m1) |
| 7 | Claim 1 holds: `retiring` and `Retired::new` private; all four minters go through `mint`. | NOTE (inspected) | NOTE (grep) | none. B adds that the claim as worded is over-broad (caller-stated doors leave faces on one record unread). |
| 8 | `displacement_over` is sound for sphere, cylinder and torus; its bounds are loose but equal the pair door's and are acceptable. | NOTE + within m1 (executed, randomized search) | NOTE Claim 3 / Claim 8 (executed, 1.74M points) | none (NOTE / NOTE). They **conflict on the cone**: see A-m1 below. |
| 9 | The 35 sweep closure rows pass at head at default ε, 1e-6 and 1e-12; commit `0e56a004fe` had exactly 38 closure failures, as the PR body says; the full three-ε sweep was not re-run. | NOTE (executed) | NOTE Claim 5 (executed) | none (NOTE / NOTE) |
| 10 | The DESIGN.md hunks are identical to PR 8544's. | NOTE (diff) | NOTE Claim 8 (md5) | none (NOTE / NOTE) |

## Unilateral findings, A only

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| A-M1 | **MAJOR** | The PR turns slow-set row `policy_lane::origin_census::every_production_edge_certification_names_its_origin` red: the new function `one_record::mint` (`ops.rs:7044`) collides with `"mint"` in the scanner's `DOORS` list (`policy_lane.rs:364-372`), and `one_record` is not in `NOT_DOORS`. CI's slow-set selection did not run it. | Executed: same test run against three trees, FAILED on the frozen head, ok on base `bf478b5cd9`, FAILED on A's branch. B states hosted CI is red "only through the three slow-set rows" and never mentions this row. |
| A-m1 | MINOR | The cone arm of `displacement_over` (`carrier_eq.rs` ~975-993) uses a line tilt, `min(|a1−a2|, |a1+a2|)`, which is unsound for a cone's directed axis. The bound reads 0 between opposite nappes where the true distance is 1.0. Inside `mint` the single-nappe cell reading backstops it, but that reading is unpinned. | Executed (`the_cone_bound_reads_zero_between_opposite_nappes`). **Contradicts B's Claim-3 NOTE**, which found no cone counterexample (worst 0.9919) over "tilted, flipped and slid axes". B mentions the cone only to call it sound, so the finding is coded unilateral. |
| A-m2 | MINOR | The glue silently skips a pair when no result face wears the kept record (`ops.rs:7024`, `wearing(kept)?`): moved faces get no reading and no refusal. Before the PR they were re-pointed onto the kept record. This is an unstated behaviour change on the P0 path. | Executed: a tripwire fired in at least four passing rows. Harm: unsure. |
| A-m3 | MINOR | The glue refusal depends on member order ("U then fill" refuses, "fill then U" builds), and its text "no record they wear holds every cell" is false there; the recourse does not mention order. | Executed (staircase probe). B's NOTE that the glue keeps the census record only touches the premise but raises neither the order dependence nor the false text. |
| A-n1 | NOTE | Claim 2 holds: the corners cover all loops, the facing turn is correct, and a 1.6ε description-only gap refuses in both facings. | Partly executed |
| A-n2 | NOTE | The `ClassUnheld` refusal texts are clean: none says "kernel defect". | Executed |
| A-n3 | NOTE | `worn_outside: false` is hard-coded in the Boolean glue and the test stand-in, so the rule is vacuous there. | Inspected |
| A-n4 | NOTE | "Input to blame" may mislabel a kernel fault when the glue verdict is Zero but a cell is definite because the kernel moved it. | Unsure, inspected |
| A-n5 | NOTE | A bump wall cannot reach the Boolean: `finished` refuses it. | Executed |
| A-n6 | NOTE | Another red row at A's baseline, `review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers`, cause not established, likely A's opt-level-1 build. | Executed, not checked on base. This is a disclosure, not a finding against the PR. |

A's "Dispatcher corrections" section restates A-M1 and is not counted
again.

## Unilateral findings, B only

| Id | Sev | Finding | Evidence |
|---|---|---|---|
| B-M3 | **MAJOR** | The fix can still answer in the kernel-defect wording it was written to retire. `half_dome(5, 0.1)` through `merge_coplanar_faces` refuses `OneRecordUncertified` with "this is a kernel defect": the class reading holds at the band edge and the write gate escalates. README `[topo.one-record.act]` and three error/method docs state "held ⇒ certifies ⇒ kernel defect" without qualification. The implementer filed the behaviour as P3 (`work/topo/a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate.md`). | Executed. A never mentions the band-edge escalation or `OneRecordUncertified`; A's NOTE "refusal texts are clean" concerns `ClassUnheld` only. |
| B-m1 | MINOR | A `ClassUnheld` raised in the Boolean's output merge is wrapped as `BooleanError::Merge` (`boolean/mod.rs:10175`): kind `Merge`, ladder `Err(Aborts)`. An input-to-blame refusal therefore stands as a kernel abort on that route. The same nesting appears in `SplitFinishError::Merge` and `StepImportError::Merge`. | Likely, inspected. The glue route was executed and is typed correctly. The revolve sub-bullet is coded bilateral (#6). |
| B-m5 | MINOR | `kept_of`'s doc (`one_record.rs:133-137`) still says it "reads no value… cannot choose by rounding", but it now chooses among value-filtered records; an in-band candidate is silently passed over. | Inspected |
| B-n1 | NOTE | The forged-record row's refusal reads "faces whose every link reads one carrier" although the link was forged. | — |
| B-n2 | NOTE | Per-operation compounding is not built (filed P1, disclosed), so the P0 row is only half closed and the PR body should say so. | — |
| B-n3 | NOTE | The Boolean glue keeps the census record only; this is a disclosed deviation. | — |
| B-n4 | NOTE | `half_dome(4, 0.1)` at 1.0ε refuses on a third path (an "Escalated" join of two edges). | Executed |

## Rule 6 tally: the unilateral MAJORs

### A-M1: the origin-census row turned red by `mint`

- **(a) Unilateral, raised MAJOR**: yes. B does not mention this row; B
  asserts the opposite, that hosted CI is red only through three
  rows that are not this PR's.
- **(b) Defect class**: yes, code / test-gap. The PR's code turns a
  repository census row red; this is a broken test row on merge, not
  a doc or claim reading. The part about the PR body ("three red
  rows, none this PR's") is a claim error that follows from the
  defect and is not counted separately.
- **(c) Dedup**: one defect, the name collision with `DOORS`. A's
  "Dispatcher corrections" restates it, and it counts once. It
  shares no root with any bilateral finding.
- **(d) Demonstrated by execution**: yes, a red probe. The same test
  binary FAILED on the frozen head and was ok on base `bf478b5cd9`;
  the violation text names the site.
- **(e) Fair pair**: see the fair-pair section. Nothing found makes the
  pair unfair.

**Result: TALLIED.** This is one A→B tally finding, a real,
demonstrated, blocking defect (a red row on main) that review B let
through. Its fix is trivial (a rename, or a `NOT_DOORS` entry), but
the criteria do not weigh fix size.

### B-M3: the kernel-defect wording is still reachable

- **(a) Unilateral, raised MAJOR**: yes.
- **(b) Defect class**: **no, doc/claim-only on what is new.** The
  runtime behaviour (the band-edge escalation that prints the
  kernel-defect text) is the implementer's own filed and disclosed P3
  row, so a review that missed it did not let an unknown defect
  through. What the review adds is that README `[topo.one-record.act]`
  and three docs state "held ⇒ certifies ⇒ kernel defect" flatly,
  which is false, plus an argument that the P3 rank is too low. Both
  are claim findings. B links it to B-M1 ("reachable a second way"),
  but B-M1 is bilateral, so that route cannot carry a tally either.
- **(c) Dedup**: the root is the implementer's filed P3 row (the mint
  and the gate read with different instruments), and in part the
  bilateral #2.
- **(d) Demonstrated by execution**: yes for the behaviour
  (`half_dome(5, 0.1)`); the doc falsity is shown by that run.
- **(e) Fair pair**: as below.

**Result: RECORDED, NOT TALLIED** under (b), and under (c) in so far
as it traces to the disclosed P3 row. An adjudicator who reads the
false contract text on four public error types as contract-API rather
than doc could argue (b) the other way. Even then the defect it
describes was disclosed before review, which fails the
"would have let through" test of a tallied finding. I code it out.

### The bilateral severity split (#2), not a tally candidate

B raised the curved-edge sampling gap as MAJOR and A as MINOR. Being
bilateral, it fails (a). It is the pair's main severity divergence,
and the item rule 7 of the second-reviewer protocol keeps the reports
for: B showed reachability at a real door (`a_disc_declared_on_its_hosts_plane_merges_across_the_circle`)
and argued it bites on classes of three or more; A measured a 1.5%
under-read and called it small.

## Fair pair

Both reviews completed and delivered full reports on the same frozen
head, `d6d99c79e6`. Neither report discloses an orchestrator
relaxation. Disclosed operational issues:

- **Disk full, both lanes.** The shared volume filled machine-wide
  (A: 0 MB during its Build B; B: os error 28 killed two builds).
  - B re-ran both killed builds after freeing its own incremental
    directories.
  - A freed its own `incremental/` directory. A's editor-core closure
    build died and was **not re-run locally**, so A relied on the CI
    check-runs for those 3 rows.
  - This is an asymmetry in local coverage, not in what the two were
    permitted to do. Both reports cover the 3 editor-core rows by
    citing CI.
- **A's self-kill.** Early on, A killed its own first build with a
  `pkill -f` pattern while holding the build slot, and reports that
  nothing of another lane's ran under it. A re-ran.
- **A's baseline is not byte-identical.** It is the head plus env
  switches that are inert when unset; disclosed. A-M1's red was
  confirmed on the frozen-head tree itself.
- **Symmetric omissions.** Neither re-ran the full three-ε sweep
  (both say it was too slow on the shared slot).
- **Lane isolation.** A reports no glimpse. B saw another lane's cargo
  command lines in the build-slot status and process table
  (`cargo test -p topo -p geom-brep --no-run`, `cargo test -p sweep -p
  editor-core --test all --no-run`). These are process names, not
  findings, and I judge them no glimpse of review content under
  rule 3.

My reading: the pair is **fair under (e)**. No review was interrupted
or truncated in the rule's sense, since the build kills were recovered
or covered by CI and the reports are whole. The orchestrator, who
holds the dispatch record, should confirm that no relaxation was
granted to either lane.

## Counts

- **Bilateral: 10.**
  - 1 MAJOR/MAJOR (#1).
  - 1 split MINOR/MAJOR (#2).
  - 2 MINOR/MINOR (#3, #4).
  - 2 split NOTE/MINOR (#5, #6).
  - 4 NOTE/NOTE (#7–#10).
- **Unilateral A (B missed):** MAJOR 1 · MINOR 3 · NOTE 6.
- **Unilateral B (A missed):** MAJOR 1 · MINOR 2 · NOTE 4.
- **Tally:** **1**, A→B (A-M1). B→A: 0 (B-M3 recorded, excluded under
  (b)/(c)).
- **Disagreement of fact:** 1, the cone arm of `displacement_over`
  (A-m1 unsound, executed, vs B's Claim-3 sound, sampled). It is
  coded unilateral A, MINOR.
- **Style.**
  - Bilateral 4:
    - Q1, a second "does this record hold" reading: the plane arm
      beside `plane_pair_bound`, and step-import's reading.
    - The "fix reproduces the defect it closes" shape (A's style
      section; B's M3).
    - Q4, stale text (counted under #3 / B-m5).
    - `Unread` carrying several causes under one name (A's Q2/Q3/Q6;
      B-m2).
  - Unilateral A 0. A's extra Q1 instances, `attach.rs:721`
    `edge_on_plane` and the torus special case in `displacement_over`,
    are sub-points of the bilateral Q1.
  - Unilateral B 2:
    - `ClassReading`'s non-carriage argued at length at its
      declaration (Q2/Q6).
    - The stale `work/importgate/step-imports-round-one-record-join-reads-axes-not-cells.md`
      (Q4).
  - Both read `one_record.rs` whole and other touched files around
    their hunks only (Q8).
- **Verdicts:** A APPROVE-WITH-FIXES; B APPROVE-WITH-FIXES.
- **Executed vs read:** both executed (probes, runtime mutants, base
  comparisons).
