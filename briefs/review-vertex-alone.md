# Review brief: PR 9557 (vertex-alone pairs routed to the certificate)

Read review-common.md first. PR: https://github.com/evgunter/cad/pull/9557, head ea72345727. Read its body and comments, and the closed P1 row two-walls-tangent-at-a-vertex-alone-read-crosses-by-distance-beside-the-vertex plus the new P2 a-pinch-between-two-faces-that-share-vertices-alone-spends-the-pair-budget. Read DESIGN.md :1028-1064 ([topology.census] injectivity).

## What changed
- clearance.rs touching rule: any pair of faces that share something, and that distance hasn't cleared, is routed to the local certificate. Before, only pairs sharing an edge, or cells holding the shared cell, were routed.
- injective.rs `Shared::as_near`: the shared edges, else the shared vertices. `shares_edge` is removed.

## What to check
1. **Soundness of the new route.** The certificate is asked on cells that may not hold V, with Near = {V}. Can any path now answer Embedded where the true body crosses? Look at strip → None → own cells, at departure/present with a Near vertex the piece doesn't hold (the PR's contract note), and at the separator/vertex arms. Try to build a pair of faces that share a vertex alone and genuinely cross away from V, and confirm it still reads Crosses or refuses. Check share_nothing_rows and the true-crossing rows.
2. **The verifier is never offered such a pair.** Is skipping the distance verifier for every sharing pair safe? Could a genuine coincidence far from V now be missed as Embedded instead of Crosses? If not, why: does the certificate see it?
3. **The cost.** 45 true pinch Crosses became Budget{Pairs} refusals, and three sweep tests went from 12 s to 2715 s through the door. Confirm none of those became Embedded. Is the P2 row honest about it? Is there a cheap, design-free way to keep a far-from-V pair on distance (a cell that is wholly ε-clear of V)? Or is any such bound a new constant (a fork)? Give your view; don't implement it.
4. **Re-pins.** The self_intersection flaps went Violated → Crossed(SideChange) and were re-pinned to Violated|Crossed. Is that widening honest: does the row still fail if the body ever reads Embedded?
5. **Mutants.** Re-run at least the drop-route and widen-to-nothing mutants. Look for a survivor in `as_near`, such as returning only the edges when both exist.
6. **Rules.** No trailer; no identifiers; no other program's work/ edits; census pins honest; slow-set additions have timing comments; docs match the code.

Report your findings to @parent, each with file:line and severity (blocker / should-fix / nit). Don't push to the PR branch, and don't comment on GitHub.
