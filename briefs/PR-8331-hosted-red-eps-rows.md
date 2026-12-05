# PR 8331 — the hosted `test (app)` red on `c02b6b71e7a` is the unit's own

From the TESSLANE orchestrator, 2026-12-05. Run 47541256389, job 145740546863, step 13 (ε 1e-6 and 1e-12 rows of the crates and test files the diff touches). The default-ε pass was green (5,304 rows). This joins the fix list; **push nothing yet**.

Two of the unit's new rows fail there, both at `crates/mesh/src/chords.rs:1465` ("the pair unions"), where the fixture's union does not answer at that ε:

- ε 1e-6: `chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance`:
  `Escalated { decision: Coincidence(VertexOnCurvedFace, Moot), diag: Indeterminate { margin: MarginDiag(Value(-1.400000000095769e-6, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate: Some("bool_vertex_face_side") } }`
- ε 1e-12: the same row, and `chords::tests::the_schedule_is_the_same_whichever_side_asks_first`:
  `ResultInvalid { findings: NotFinished { findings: [Pcurve { finding: Certify { half_edge: HalfEdgeKey(10v1), error: Escalated { check: AzimuthPeriod, sample: 0, cause: Indeterminate { margin: MarginDiag(Value(1.2496670365180762e-12, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("pcurve_azimuth_period") } } } }] } }`

Hosted nextest stops at the first failure per run, so these two are a floor, not the list.

## What is owed

1. Run `mesh` whole and the `sweep` test files the diff touches at `CAD_TOLERANCE_EPS=1e-6` and `1e-12` with `--no-fail-fast` on your head, and report every row of the unit's that fails there.
2. For each: the union refusing at that ε is the kernel's answer for that pose, not the schedule's. A row whose subject is the schedule should not be at the mercy of a boolean at a distance the ε row cannot resolve. In order of preference: build the fixture so the boolean is not in the way (the edge and its two faces minted directly, or the distances the row sweeps kept above what the ε row resolves, with the finer distances a default-ε leg); failing that, stand the row down loudly at the ε rows it cannot be built at, the way the tree does it elsewhere (`kernel_limit::at_row`, `test_utils::vacuity::stood_down`), saying what is not asserted. Never a bare `return`.
3. Say whether either refusal is already a row on the owning program's slate (the `bool_vertex_face_side` escalation at a vertex a circle's width from a curved face; the `pcurve_azimuth_period` check at 1.25e-12 against a 1e-12 band). If not, file it there with the pose.
4. Your pre-push list did not run the unit's rows at the ε rows; say so in the report and add those legs to it.

This goes in the same single push as the fix list.
