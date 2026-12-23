# PR 9857's fix pass (the crossing proof's search ends)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/crossing-search-ends`, PR 9857, head `cf3421c1cc` (the reviewed 4555292f98 with main merged in). Merge `origin/main` first: PR 9827 landed since, and it moved a file out of `injective.rs`.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9857-R1.md`. Read it in full; read no other file there. Its probes and mutant switches are on `embed/crossing-search-review-29a45e`. Take what you need, adapted; the branch does not merge.

The search is right: no interval came out too small over 143,360 real searches. What is wrong is what the rows hold and what the closing text says.

## Rows (`crates/topo/src/injective/crossing_search_rows.rs`)

Each goes red with its condition dropped; name the mutant and the row in the tracker's list.

1. **The superset at exhaustion** (M1). A descent out of readings that drops its first unread piece answers an interval too small, and every row stays green. That is this unit's one dangerous defect. Pin it: on a path whose undecided parameters are known, a search out of readings must still hold every one of them, at the low end and at the high end. The oracle must not share the stop rule it checks (S1): sampled signs or a closed form, not main's loop spelled again. Where `exhaustive` now serves another row, say what it still shows.
2. **The narrow body row** (M3) asks no search at all. Either find a family for which `clearance::embedded` reaches the search and pin that it does (by the count of readings), or say what the row is (a body row for the moving corner) and move it or its sentence out of this unit's evidence. The file's header changes with it.
3. The mutants: list them in the tracker row by function, as the other units do. Mutant 17 (the family stop without `undecided`) is green: say it costs tightness only, or pin it.

## Code (`met_from`, `where_it_meets`, `passes`)

4. Ends that cross cannot happen with sound values (N2). A state that cannot happen is asserted, not answered in silence as "meets nothing": `debug_assert!` it and keep the safe answer in release. The segment's box is spelled in `passes` and again in `over_segment`, and must agree (S3): one door.
5. The two constants: name the factor 2, and derive or bound `END_READINGS` at its site. Say there too that a spent count only withholds a crossing (the pair is split), so no count tells one: `docs/DESIGN.md` `[topology.tiers]` says "no length or count decides it", and that is how this is inside it.

## Sentences

6. **The closing table** (M2). Its five plates are not this branch's: with the file's own `notched` they never reach the search. The implementer is asked to push the plate's construction to `embed/crossing-search-table`. If it is there, name the construction in the row, re-run at least one of the five on your head, and **commit one as a row** if it ends in time a slow row can take (it ended in 8 s): this is the body the unit was opened for. If it is not there after your other items are done, rebuild it from the tracker row's trace and the filed P2 row; failing that, take the table out and say what was measured on what.
7. "Each decided once" (N3), 139 (the review read 157), the monotonicity sentence at `met_from` (N1: what it can lose is tightness), "the least interval" (S10). `met_from`'s doc is longer than its body: cut it to what a reader needs.
8. **One ask's log** is still 1,024 readings an end times the pairs (N3, S12). Put the bound on the filed P2 row about the symbolic table's growth, with the arithmetic; build nothing for it here.
9. **The endpoint census** (`crates/geom-core/tests/certified_endpoint_census.rs`): this branch moved `injective.rs` from (469, 191) to (471, 193) before PR 9827. Re-count on your merged head, disposition what you added, and name the function the reads now sit in (N7).

I do the PR body. Do not edit it.

## Checks

topo at the `ci` profile; `crossing_search_rows` at ε 1e-6, 1e-9 and 1e-12; the slow rows your diff edits; `self_intersection_proves_injectivity`'s fast rows; the endpoint census; clippy, fmt, `scripts/gates/`, the rustdoc step for topo, `work.py lint`. If your diff changes no reading of the search, the reviewer's differential stands and need not be run again: say which of your edits could have.

**Marker:** `CROSSING SEARCH FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
