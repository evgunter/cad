# review-turn-engine: the dispatch message

Frozen head: `4d42488e6eb6a50dac68e4a9d2a08130225451ab` on `boxfinish/turn-engine` (PR 9101, against `main`). Hosted run on it: CI 49059960516 (`gate ok` green), closure 49059960641. Your rows go to `boxfinish/review-turn-engine`.

The author's report, verbatim (a hypothesis to check against the tree, like the brief):

---

turn-engine REPORT. PR 9101 (https://github.com/evgunter/cad/pull/9101), head 4d42488e6eb6a50dac68e4a9d2a08130225451ab, hosted `gate ok` green on that head.

CHANGE
1. `resolve::compare` / `compare_at` (vdiff.rs) is the one walk of two runs' records through `record_in` (failed included; `path_in` deleted). It splits by role into the BRANCH (choices plus their candidates, to the first difference) and the CHECKS (checks plus their candidates, over the stretch before the branch's first difference, or the whole record where the branch agrees, to their first difference). Beside them, FirstDifference: where the whole records first differ, the step and each run's entry.
2. Resolver: `diff_verdicts` / FlipSet / NodeVerdictDelta / PredicateFlip read `NodeComparison::flip`, the branch alone; the parting rung reads `branch.mark()`. A failed node now names its branch's turn.
3. Drive: `turn_at` names the branch's turn, then the checks' turn, each with its role. `Parted.step` = FirstDifference.step, its meaning unchanged.
4. The parity test gates on vector equality (E6) and names through `Lanes::first`, the comparison at the first differing node, marks read. The in-file doc says why the gate omits marks. The tour's twin reads `Lanes::first` too.
5. `first_difference` and `Difference` are deleted; `first_turn` is now `compare(..).branch`. The record types are re-exported from `resolve` (Comparison, NodeComparison, FirstDifference, RecordStep). FlipSet/NodeVerdictDelta shapes are unchanged, so the pncad stubs don't move.

COUNTS on the final engine. Every compare_at call logged over all of editor-core including the slow set (4030 tests), distinct test×node:
- failed-node flips appearing in the resolver: 1 (m4_pr4_diff::failure_transitions_surface_as_status_rows; no diagnosis moves). The drive already read failed records (18 nodes).
- a check turned and no choice did: 3, none moving.
- a check turned BEFORE a choice: 3. Real: witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named, 2 leaves, dihedral_sign → bool_point_in_solid_denom; the drive now names [choice, check] where it named the check alone. The rest: the_first_choice_in_decision_order_is_named and my row.
- partings at a mark: 33 (31 branch, 2 checks).
- resolver diagnoses changed: 0. Drive verdicts changed in class: 0; named differently: the 2 leaves above.
- parity pins moved with marks included: 0 of 13, so no pin was touched.

ROWS AND MUTANTS
- New: drive::tests::the_drive_and_the_resolver_name_a_turn_from_one_comparison. Four plantings: a check-only turn, a check before a choice, a check after a choice, a failure after a turned choice. It asserts FlipEvidence and diff_verdicts(..).flip_at together. Red under:
  - M1: the drive reads the checks first.
  - M2: the resolver takes the checks' turn too.
  - M3: a failed node holds no record (path_in restored); also reds a_node_that_fails_on_a_decided_answer_names_the_decision.
  - M4: the checks are read over the whole record.
- Parity: M5 (FirstDifference entries swapped) reds boss_union, die_pips, axis_projection and cup (4 of 4 run).
- Grep receipts are in the PR body. first_difference: 0 callers. first_turn: 3 test files plus lib re-export (views). By-hand comparisons swept: the parity test's and the tour test's hand walks were removed; the rest are gate equality or determinism asserts, dispositions listed. Second pass for Recorded/NodeValue/.verdicts() equality: only eval/store.rs Duplicate::check and geom-brep locus_certificate, neither in this unit.

SENTENCES
- Deleted (vdiff module doc): "The subdivision driver names a leaf's turns with this module's two readings directly ([first_difference], then [first_turn]), not through this engine: its FlipCrossing reads checks, which this engine does not."
- Made true (diff_verdicts): "The verdicts are float-free and a node logs the same passes at every scalar (a profile's f64 lane logs the second pass it skips…)" became "Two runs at two scalars need not log the same decisions: a lane can run a pass, or take a route, the other does not (…two-lanes row measures them)".
- Rewritten (FlipEvidence "What it names"): from "the first difference along the whole record … failing that, the first choice … along the choices alone" to "the branch's turn …, then the checks' turn …".
- Updated to read the one comparison: NodeVerdictDelta.flip's doc, the parting rung's doc, VerdictVector's "Why this is not" paragraph, and Parted.step's link (Parting → FirstDifference).

YOUR ASKS
- Parted standings, for the [ev] PR: Parted is built only in drive::difference, past classify_replay's failure arm. There every failed node has either returned (escalated, or bisect) or turned (FlipCrossing), and the witness has no unusable node (does_not_build). So at Parted the leaf holds no Failed and no Poisoned node, and every Parted stands (Ok, Ok). Measured: 34 constructions, all (Ok,Ok): 30 branch-mark, 3 branch-step, 1 checks-ended. Differing standings never reach Parted today, and step's "record length" and "0" meanings are unreachable from the drive. A parting in either part comes only with equal standings.
- VerdictVector::of: yes, it should read record_in, as the one notion of a node's record. What moves: no certificate, since the comparison never sees a failed row (above). Only the vector and its key for a run holding a failed node. Not changed.
- Side reader (topo::side_reader::cast_aims): the checks part reads the first side_at_infinity* check the runs answer otherwise. That can be an abandoned ray (Aimed::SetAside), so a turn named there can name an attempt.

RAN
- Local:
  - editor-core fast set: 3334 passed;
  - parity test: all 38;
  - drive units;
  - editor-core + slow under the probe: 4027 of 4030;
  - clippy -D warnings on editor-core and pncad (all features), demos/tour and demos/wild;
  - fmt, work.py lint.
- Hosted gate: default eps, the 1e-6 and 1e-12 rows, the slow tests the diff names (parity included), lint, demos. All green.
- MAIN RED, yours: name_depth::a_chain_of_unions_names_past_every_stack_through_every_door_on_the_smallest_stack overflows its stack (SIGABRT). It fails identically on origin/main on this box, and I found no work/ row for it. The other two local reds are GREEN's filed rows (polygon-close roster, m10_5 band-costs).

DEVIATIONS
- lanes_at_the_nominal returns `Lanes { vectors, first: Option<(node, NodeComparison)> }` rather than the two evaluations. The replay's scalar is generic inside LeafRead::read, so an Evaluation<T> can't leave it; the comparison is computed there against the witness.
- Parted untouched, as ruled.

TERRITORY: resolve/mod.rs is DOCTAIL's (parting rung read and doc). drive.rs is shared with CERTREAD. The parity test is CIW's and GREEN's (naming changed, no pins).

FILED: no new row. The two-engines row is closed (pr 9101). The skip paragraph went on the-two-lanes row, citing hand-written-box-filters-steer-the-first-turn-unmarked, and a since-note went on a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields (path_in gone; verdict_summary and VerdictVector::of still read failed nodes as empty). PR not merged; it's yours for review.
