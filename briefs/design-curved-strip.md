# EMBEDCHART: design problem: the curved strip (grow a routed curved piece to its shared edge)

**You are a designer.** Read `docs/prompts/designer.md` in full first. It binds you, including its report format (`## For Ev`, `## For the orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model, and [topology.census] / injectivity, about :1020-1070);
- `work/embedchart/program.md`;
- the EMBED row `work/embed/a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip.md` in full. The user ruled on 2026-12-18 that EMBEDCHART takes this row;
- our row `work/embedchart/exits-behind-the-lens-once-its-pencil-reads-it.md`, especially "Cause A traced 2026-12-18", which is the row's first measured body (12 refusals). Read PR 9564's body as well.

Read the tree at main `9d1af0c76c36ac329a3169b03af181a03c0d11d3`. The trace's probes are on `embedchart/lens-cause-a-measure` 9b395af559 (never merge). The census door is the one at a9195069a8 (clearance.rs/validate.rs).

## The problem
The routed walk (`clearance.rs`'s touching rule) reads a pair of cells whose faces share something by `first_order`, then by `injective::strip` (injective.rs ~:1592). `strip` grows a piece to hold the shared edge only on a plane face whose shared edge is a line (`strip_rect`, ~:1622). On curved faces a cell beside a shared arc that doesn't hold it is presented with no zero and read by value alone. Where two walls open at a small angle θ, they stay within K·ε of each other out to about K·ε/θ beside the arc, much wider than a floor cell, so the pair refuses at every depth. Lens witness: 6v3×7v3, the cell u ∈ [2π−3e-6, 2π], 3.3e-5 off arc 33v1 across 6v3's seam; sep 1 there reads |ψ| ≈ 1e-8, inside the escalation band. On a cell holding the arc, sep 1 would part it at about 4e4× the threshold.

## What needs deciding
A "curved strip": grow the routed piece on each face to a piece that holds the part of the shared edge beside the cell, and read it (by first_order's separators) there; a certified grown pair certifies its sub-pair by inclusion.
1. **The growth rule.** What exact rectangle (chart box) is grown on each face? Consider the edge's pcurve chart_box over which span; growing to the whole arc reaches the node, where the pencil answers Smaller, giving None. Is there a principled span, such as the edge's points within the cells' reach, that needs no new constant? If any choice needs a new constant, say so under "For Ev".
2. **The periodic copy.** Which copy across a seam (the witness's arc is across 6v3's seam, at u = 0⁺ against a cell at u = 2π⁻)? What happens when a closed shared curve spans the whole periodic axis?
3. **Soundness at Interval.** The inclusion argument; the grown piece's presentation (which zeros); and what can't happen: a grown piece holding boundary that the sub-pair doesn't, which makes the grown read refuse, not wrongly certify. Check that a certified grown pair is a sound certificate for the sub-pair under DESIGN's injectivity text.
4. **Where it lives and who it touches.** strip is in injective.rs (shared ground), and the routed caller is clearance.rs (EMBEDWALK's; EMBEDCHART may land there by the user's earlier ruling). List every caller whose behaviour changes (file:line), and whether PR 9557's vertex-alone routing (open, near merge: `Shared::as_near` now gives vertices for vertex-alone pairs) interacts.
5. **The rows.** The 12 lens refusals must certify (or say which can't, and why). Add a crossing negative: a curved pair that truly meets beside its shared edge must still read Crosses or refuse. Add the mutants that should go red.
6. **Cost.** Bound the extra work per routed pair (at most one grown read per pair? per depth?).

Write nothing to main. Push notes only to `embedchart/design-curved-strip-<1|2>` if you need to. Report via send_message to "@parent".
