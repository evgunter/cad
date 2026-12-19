(ONEROUND orchestrator) You are a DESIGNER. Read `docs/prompts/designer.md` in full first: it is binding, and it says what your report holds (≤150 lines). Another designer has the same statement, and neither sees the other's report until both are in. Write your report to `~/.local/share/cad-work/face-known-point-fork-<your letter>/report.md` in your own container, then send it to me as one message (the whole report, not a path). Your letter is in the line after this paragraph. Do not read any branch under `analysis/`, and do not read the unit's branches (`oneround/face-pair-door*`). GitHub is `gh api` REST only.

YOUR LETTER: (given to each designer)

THE PROBLEM. What proves that two neighbouring faces on distinct carriers of one kind are two faces, when every point the kernel knows on either face lies on both carriers?

The setting.
- **The claims** are in Ev's approved text of PR 7948, which lands on main with its code. They live on the branch `oneround/ev-definite-sign`, in `crates/geom-core/README.md` "Float rounding": the consumed-extent bullet from "A reach holds its region as a cover, and the points known on it" through "Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one." Read it whole.
  - A point is known on an extent "only where its construction places it (a vertex, a point of an edge's carrier inside its span, or a point of the whole carrier of a face with no boundary), never where a caller computes it."
  - `SomeNonzero` is "a known point's [stand-off] is past the band", and it refutes `AllZero`.
  - PR 9004, merged into that branch, made the three claims types in `geom_brep::claim`, made by two doors.
- **Read PR 7948's thread** (`gh api repos/evgunter/cad/issues/7948/comments`, every comment, oldest first) for what Ev asked and answered. Comments with no parenthesised role tag are Ev's.
- **The unit in flight (U1b).** It converts the face-pair door, `topo::boolean::carrier_pair::verdict::read`, to answer:
  - `One`, with an `AllZero` of each face against the other's carrier;
  - `Two(SomeNonzero)`, from the Some door at a known point of either face (its vertices and edge points, `Reach::of_face_region`);
  - or in band, refused.
  The spec is §3.1 of `scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`; read §1 and §3.1. On main today the door decides `Two` from the carrier ladder's data: the two carriers' parameters compared (`plane_eq::plane_ladder`, `cylinder_datum`, `cone_data`, `sphere_data`, `coincident_over_extent`).
- **What the unit found.** Some neighbour faces sit on distinct carriers of one kind, and every vertex and edge point of both faces lies on both carriers. Under the spec there is no known point off the other carrier, so the door reads in band. At finish, the merge scan's neighbour reading then refuses bodies the base finished (`MergeUndecidedAtRest`, from `carrier_pair_every_floor`, margin 0). Examples in the suite:
  - **the bicylinder's lunes:** each lune is bounded only by the A∩B ellipses (`node_probe_rows::the_bicylinder_built_by_hand_is_a_finished_body`, in topo's tests);
  - **two cylinders kissing along a line** (topo `tier3_tests`: `the_second_order_band…`, `the_must_carry_rule…`);
  - **self-loop dihedral bodies** (`review_m2_pr3`).

  These are bodies people write naturally, so by Ev's word on PR 8299 the refusal is not acceptable as it stands. The lane's counts per crate and ε, its smallest body, and the other readers it reaches will follow in a later round.

Say what the merge scan and the door's other readers act on, what proves it for such a pair, and which ratified sentence, if any, would have to change.
- Readers: `glue.rs`, `census.rs`, `contact_verify.rs`, `merge_faces.rs`, `holdings.rs`, the rim doors, `one_record.rs`, editor-core's coincide replay. §3.1 lists them.
- Which sentence: in PR 7948's text, the README "Open" items on that branch, or elsewhere.
- Say also:
  - which other bodies would answer differently under your answer, on either side;
  - whether any valid body would still refuse;
  - whether the question is the one asked (designer.md §1).

A measurement that decides between final states is worth running. A whole build is not owed.

WHERE TO LOOK.
- `crates/geom-core/README.md` on `oneround/ev-definite-sign` ("Float rounding", "Open").
- `crates/geom-brep/src/claim.rs` and `Reach` (`extent`) on `oneround/ev-definite-sign`.
- On main: `crates/topo/src/boolean/carrier_pair/` (`verdict.rs` and the ladder), `crates/topo/src/finish.rs` (the merge scan), `crates/topo/src/merge_faces.rs`, and the tests named above.
- `scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`.
- PR 7948's body and comments.
