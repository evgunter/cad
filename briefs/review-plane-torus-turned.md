# Review: PR 8636, embedchart/plane-torus-turned (P0, repays PR 8450's main red)

PR https://github.com/evgunter/cad/pull/8636, head e4ea439b5 (the last code head is 34bcfaef7). Row: `work/embedchart/main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading.md`. Measure branch: `embedchart/plane-torus-turned-measure2` @ 1df1d5cff (TMP_ONE_GRAPH = main's behaviour).
Discipline: `briefs/review-common.md` here and `docs/prompts/reviewer-style-lane.md` on main.

## The change (the lane's account; verify it, do not trust it)

- `graphs_of` replaces `graph_of` in production. It offers each graph that builds: at a run, square_to_both's direction first, then the carrier's; elsewhere, the carrier's alone.
- `over_each` replaces `over_first`: a built first graph no longer withdraws the second.
- `first_order`'s `parted` reads `.any(apart)` over them, as it does over planes_through.
- `graph_of` is now #[cfg(test)].
- Claimed sound because each graph is a separator in its own right and `apart` is unchanged, so the result certifies a superset of main's and of pre-8450's.
- Cost claimed nil: the census door, the posed census and the tour are identical, discharges move by -8, and the walk time difference is noise across two orders.

## What to attack

1. **Soundness of `.any` over graphs.** Is every graph `graphs_of` offers a valid separator for the pair, at every cell where it is read?
   - Its built-ness conditions, and what the carrier direction's graph assumes at a run (the pre-8450 assumptions).
   - Does `apart` read anything shared between the two graphs that is valid only for the first?
   - Mutant 3 (a second graph taken without its signs) was red only on one sweep row, and all 468 topo injective rows stayed green. Is that guard strong enough, or should a unit row catch it?
2. **Interaction with PR 8575's `gradient_norm` and `places_line`, and with the run lever** (`parts`, PR 8537). Does `lipschitz`/`parts` read the graph, and which one when there are two?
3. **Cost:** the barrel row runs 605 → 794 s locally (dev). Is the second graph read at cells where the first already parted? Check that `.any` short-circuits. Name where the extra time goes.
4. **Doc truth:** square_to_both, graphs_of, over_each, and the module doc's list of separators.
5. **The filed row** `the-departure-ends-on-one-separators-unread-turn-before-reading-the-rest` (injective.rs:13978; planes_through :15236/:15265): is it real? Would it have hidden this bug?
6. **Rows:** do the new unit and barrel rows each fail on the mutant they claim? Is the barrel row in the ci filter correctly?

Push probes to `embedchart/plane-torus-turned-review-<A|B>`. Do not merge. Report via send_message to "@parent" with findings graded MUST / SHOULD / NOTE.
