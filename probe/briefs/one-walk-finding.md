one-walk: FINDING that needs your call (a key would move). Branch boxfinish/one-walk @ pushed; the View is in, and editor-core's fast set runs 3243/3247 green; the 4 red are the census (to delete) and three rows where the view's loud miss fires — an op reading an operation its node's list does not name:

1. p2_split::a_named_inner_pick_only_the_cut_reads_goes_with_it — placement 113 reads `Source` var 106, a pick of a pick (pick_path = outer placement var 95 -> op 94). doc.read_ports(106) = [] and doc.upstream_of(113) = []: the op (reads_projected -> pick_of -> value_as(placement 94)) reads 94's carry pieces, and neither its keys nor the schedule's edges name 94.
2. intent_s5_c_at_rest_check::a_gap_over_a_pick_of_the_piece_quiets_its_contact (and ::a_hosts_gap_over_picks_quiets_no_carried_finding, same shape) — measure 109 seat Measured(Gap,0) var 107, a selection whose body is a pick: read_ports(107) = [], op_of None; the op reads placement 62 (select_one/selection_table -> value_as(62)).

Cause (measured, debug print of read_ports/upstream_of/pick_path at seen_reads): Doc::push_read_ports takes `VarDef::Pick(pick) => defined_by(pick.placement)` and `VarDef::Select(select) => defined_by(select.body.read)`; both are None when that variable is itself a pick (operation_of and pick_path walk through nested picks; read_ports does not). So a pick of a pick, and a selection of a pick, reach no operation: on main the op reads a value no key hashes (memo/store can serve a stale result after an edit upstream of the outer placement), and the schedule has no edge to it (it works by order).

Fix is in doc.rs read_ports (recurse through a pick-valued placement / a pick-valued selection body, as the source arms already do). It ADDS upstream words to those nodes' keys and schedule edges — out of my fence by the brief ("no key gains or loses a word"). Options:
 (a) I fix read_ports in this PR, name the moved keys (only nodes reading through a pick of a pick or a selection of a pick) in the differential as this finding's cause;
 (b) I file it on the slate whose ground doc.rs is, and this PR waits on it (the three rows stay red here otherwise);
 (c) another shape you prefer.
My recommendation: (a) — it is the hit this unit exists to make impossible, the fix is ~6 lines, and the differential names exactly which keys move. I continue with rows/differential meanwhile.
