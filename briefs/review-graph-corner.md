# Review brief: PR 9466, the graph separator reads a corner by value

Frozen head: dabdf15d8a (gate ok). Read the PR body AND all its comments. The lane's brief: briefs/graph-corner-value.md. The row: work/embedchart/the-graph-separator-reads-a-corner-at-its-listed-vertex-by-membership.md.
Ruling: DESIGN.md "Order zero is among the lower orders" (PR 9439). Previous landing: PR 9461 (keel E).

## The change, as the lane reports it
- Psi::Graph carries a root: the carrier's point at V's end parameter, held to the piece. Where no vertex is listed, the root is the piece's middle.
- Psi::graph_value reads ψ at the presented corner off the root as m·w − (t·w)·slope, with w = corner − root. That is the mean value theorem over γ's slope bound, inside the piece and along its extension.
- sign_on's Zero::Point arm divides by gradient_norm and decides with is_zero (which asks is_certified). The listing test is kept.
- Reach measured: 1122 graph corner reaches; only 7 at a listed vertex, all unit rows. No body reaches it.
- Door identical in the topo lib (1554 asks) and 59 sweep tests (3949 asks). Census unchanged at (423, 176).
- New witness: a_corner_crossing_the_disc_off_the_graphs_vertex_is_not_parted. Membership gave a false certificate at 2ε, 3ε and 1µm; the value reading refuses.

## Reviewer A: soundness
1. Is m·w − (t·w)·slope a sound enclosure of ψ at the corner? Check that the slope bound covers the whole segment from the root to s(corner), inside the piece AND along the extension past it. Check the sign conventions, and what happens when s(corner) leaves the piece's domain on the other side.
2. Is the root "held to the piece" right? Check V's end parameter is clamped correctly, and that the middle-of-piece root for an unlisted vertex can't produce a permissive verdict. The listing test should stop that anyway; confirm it does.
3. Divided by gradient_norm's graph arm: is that a lower bound on |∇ψ| over the needed region, so the distance is not underestimated?
4. Re-run the witness and confirm membership really produces a false certificate there: a crossing outside the ε concession, checked by an independent computation. Also confirm the value reading's refusals at 2ε, 3ε and 1µm are right, and that its partings at 0 and ε/2 are within the concession.
5. Re-run the mutants (membership restored, |∇| dropped, is_certified dropped, ψ at root). Look for a survivor, e.g. the slope bound replaced by the slope at the root.

## Reviewer B: contract
1. The docs (the module section, sign_on, graphs_of) are present tense and cite the clause. No text anywhere still says a separator reads a corner by membership; rg it.
2. The census at (423, 176): graph_value reads no endpoint, and the roster note is right.
3. The door measurements, spot-checked: re-run one sweep file and the topo lib door if cheap.
4. The rows: the witness is presentation-level, which is acceptable for a P1 found by review. Are the unit rows' legs meaningful?
5. The tracker: the row closes correctly and has a log line.
6. The two seeded fuzz failures (cone_fuzz seed 0x6b482b34837a992f, square_search) are said to fail on both readings and be filed. Find their rows and confirm both claims.

Report APPROVE / APPROVE-WITH-FIXES / BLOCK via send_message to "@parent", with file:line and DEMONSTRATED vs BY-INSPECTION. Use measurement branches only; never merge.
