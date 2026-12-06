one-walk REPORT — PR #8456 (boxfinish/one-walk -> main), head c9ed91fd848851a1162ada8ad864570e660e9400, hosted gate green (gate ok, lint, test (app)).

BUILT
- eval/wire/reads.rs: `Reads` (the node's list; built by `seen_reads` alone; SeenRead has private fields) and `View` (one entry per operation as the read sees it: the value that stands / the family read whole / ONE member, the family held privately). Constructors: Reads::view(seat), Reads::view_all(), View::own(id, value) (a datum's/instance's own scratch, the own_copy_side exemption), View::of_evaluation(&Evaluation) (probes/reports after a run), View::with_replaced (projections of a view).
- run_op takes &Reads, no Results; LaneEnv lost nominal_results (eval_node takes the nominal's map as its own param, `beside`). Compile mutant in run_op (`results.get`, `env.lane.nominal_results`, `View::of_evaluation(env.lane.evaluation)`): E0425, E0609, E0609.
- Every reader's &Results<T> -> &View<'_, T> (wire.rs, pose.rs, trace.rs, distribute.rs); member_reads/wire_combine take &Reads; fold_with(doc, own: Option<&View>, reads, ..) per mate seat; trace::drawn(_in) take a seat -> View fn. Probes: View::of_evaluation; reference_body_in for the borrow that outlives a view.
- A lookup the view lacks = NodeErrorKind::MissingInput (value_as's class for an absent result); a member read of another member than the list picks = MissingInput too. Two seats seeing one op apart in view_all = unreachable!, the class with_replaced's "two bodies into one map" already had.
- Went: the census row, NodeValue::whole, Stand::whole/members, family_of, family_holding, placed_family (-> View::stands_as_family), free with_replaced, NodeValue::projected_from, LaneEnv::nominal_results. NodeValue::family now pub(crate), read only in reads.rs (`whole`); swept tour/wild/tools/benches/viewer/pncad/pncad-py/.pyi: no reader. Clippy clean in demos/tour and demos/wild.
- Remaining reaches, each in the PR body: own copy (View::own); a revolve axis's profile (Reads::beneath, fixed by the revolve's key); key_words (signature names no value; reason written at it); trace::drawn now reads seat views (seen_reads moved before input; decides nothing); nominal first pass = seen_reads over the nominal map (values hashed via resolved program); measure::observe (payload-hashed); Witnessing (clearance's, untouched except usable_in in place of value_as); env.parts (part by reference).
- Hold #1: member_projected (now in reads.rs) reads of the family: node id (naming key's read.at), index vars + member values (member's content key, members::member_key), place (content key's place word). Nothing else.

FINDING FIXED (your (a)): doc.rs push_read_ports reads a pick through Doc::pick_path and a selection through its body read (recursion, as sources were); operation_of steps picks through pick_path. pick_path = the one home. Sweep + blind spot (a source of a pick in source_ports, unmeasured) in the PR body. Filed and closed: work/doctail/a-pick-of-a-pick-reaches-no-operation-its-reader-reads (doctail's ground). I pushed the fix BEFORE checking doctail for a live row — checked after: none on read_ports/nested picks (the open inline-of-a-part-whose-product-is-a-pick row is about inline, not keys). New rows, red on main / green here (tests/a_pick_of_a_pick_reaches_the_copy_it_reads.rs): pick-of-pick re-read (main serves 1.0, fresh 1.5), selection-of-pick re-read (main gap 2.0, fresh 1.5), scheduled-after-copy (main's parallel walk: "input … names no live node"). The three rows the miss fired on are green by the fix, unchanged.

MUTANTS (each run on head, reverted)
- member read keyed on the family -> member_read_key::a_member_reads_key_holds_while_the_members_place_moves (+2 key-holds rows)
- selection read keyed without its place -> member_read_key::a_clearances_key_moves_with_the_place_of_the_member_its_seat_picks (alone)
- list lacks the mirror's plane seat -> member_read_shapes::a_mirror_across_another_member_of_its_own_family + 5 a_mirror_is_a_construction rows
- op reads its plane through the body seat's view -> the same shapes row + 2 mirror rows
- trace::drawn below the store lookup -> named on the new traced-drive row, NOT run.
- View::own: no mutant (holds only what the op passes); key_words: none (signature).

DIFFERENTIAL (main 793a89650 vs head at 0c8151cda; same uncommitted env-gated dump in eval_node; not shipped)
- editor-core ci suite (38,717 node lines): keys, digests, served counts equal except in the 3 pick rows: moved keys only at readers through a pick of a pick / selection of a pick (p2_split 113, 71; at_rest 109 x2, 31) and nodes downstream of them (121 reads 113, 139 reads 71); digests unchanged.
- tour suite (31 evaluating tests, 146k lines; main's run excluded teapot wall_probes, topo-only): keys/digests equal; node 7 of the eps-pin runs differs in digest only because its refusal text names the PID-suffixed temp out-dir; `certified` served count 8092 main vs 8105 head is the parallel drive's claim race — two head runs gave 8075 and 8084 with identical key/digest multisets (40,168 lines). Not a hit-count finding.
- New row: a_drive_serves_a_node_result_once::a_traced_profile_is_served_to_a_leaf_that_moves_only_its_extrudes_depth (trace meets a store hit; green both trees).

RAN LOCALLY on final head (post-merge c9ed91fd8): fmt --check; clippy -p editor-core --all-targets --all-features -D warnings --force-warn disallowed_methods (no error; forced notes all in untouched files); scripts/run-gates.sh green; doc pass for editor-core (cargo doc -D warnings, private items); demos tour+wild clippy; work.py lint; editor-core ci suite 3264/3264. Tour suite on pre-merge head: 110/111.
NOT RUN: editor-core slow set, 1e-6/1e-12 rows; doc gate's workspace/outside-root passes; viewer/python rows; the trace::drawn mutant; tour suite after the merge.

DEVIATIONS
1. Projection is not built eagerly at list-build time: the list decides which member (and keeps the family private); member_projected runs inside the view when the op reads it, at the point the op projected before, so naming decisions keep their place in the node's log.
2. NodeValue::family stays as members.rs overlay's transport (pub(crate), one reader in reads.rs) rather than going; whole() went.
3. doc.rs fix pushed before the doctail live-row check (above).
4. The PR body carries a "Generated by" footer the API re-appends on every write; I could not remove it.
5. Merged origin/main (GitHub showed a conflict): formwords' ∅ readers (reads_empty, solids_of, empty_in) moved onto the view.
6. No compile_fail doctest: the types are pub(crate); the holder is module privacy + run_op's signature.

FILED: work/doctail/a-pick-of-a-pick-reaches-no-operation-its-reader-reads (closed here); work/green/main-red-the-tour-at-1e-6-the-lantern-welds-onto-the-arch-793a89650 (demos/tour eps_regression::tour_runs_green_at_eps_1e_6 red on main and head alike: lily lantern weld CurvedPairUnsupported cone/torus; diff does not reach it). Closed the unit row.

LEAST SURE
- nominal_reads refuses MissingInput when any operation a profile's rows read has no nominal value; before, only an op that actually read it refused. The differential shows no change, but it is a tightening.
- Reads::beneath covers the one read-under-a-listed-read I found (a revolve's axis -> its profile); another would now refuse MissingInput, and the suite and tour found none.
- view_all's clash is unreachable! for a one-body node with two seats seeing one op differently; no document in the suite reaches it.
Holding for review.
