# Brief: the graph separator reads a corner at its listed vertex by value (P1, cost M)

Row: work/embedchart/the-graph-separator-reads-a-corner-at-its-listed-vertex-by-membership.md. Read it in full first.
Branch: embedchart/graph-corner-value, from current origin/main (PR 9461 is merged at ca5fb9a83f).

## Background
- PR 9461 landed Ev's ruling (PR 9439, the DESIGN.md "Order zero is among the lower orders" sentence). A corner at a listed vertex is read by ψ at the presented corner over |∇ψ|, decided within ε, under every separator but the graph.
- The graph arm (`sign_on`'s Zero::Point, `Psi::Graph`, injective.rs ~18836) still reads it by membership. The module section "A corner at a listed vertex" (~222–257) says this lets the vertex's end tolerance and the corner's residual sum, which is outside the ratified concession.
- No false certificate has been witnessed.

## Do
1. Measure first.
   - Find which corpus bodies and witnesses reach the graph arm at a listed vertex: stamp the arm, run the census door (TMP_GATE) over the topo suites and the gate witnesses.
   - Record the counts. If nothing reaches it, say so: the fix is then cheap to land and to pin with a unit row.
2. Try to build a witness: a graph separator whose listed vertex sits near the end tolerance off its zero, with a partner corner offset by its residual the other way, so that membership signs a pair that crosses. If you can build one, it is the row's red test.
3. The fix, as the row says:
   - Read the graph's corner by value: ψ = h(p) − γ(s(p)) at the presented corner, γ the edge's graph at s(corner) inside its piece, or its extension's slope bound past it.
   - Divide by the gradient norm the graph already encloses (Psi::gradient_norm's graph arm) and decide within ε through is_zero/decide, so is_certified is asked.
   - Keep the listing test: it is soundness-bearing (PR 9461).
4. Rows:
   - the witness if built;
   - a unit row for the graph value reading: on, offset ε/2 parted, 2ε not parted, trv not parted;
   - a mutant table: membership restored, |∇| dropped, is_certified dropped, ψ read at V's stored point.
5. Re-measure the door before and after: no new Crosses; any R→E or E→R named and explained. Run the endpoint census and re-pin injective.rs's row at what you leave, with its roster note.
6. Docs: update the module section and sign_on's docs. After this, no separator reads a corner by membership. Present tense, citing the DESIGN clause.
7. Close the row (status, closed, pr, Closed section) and add a log line.
8. Checks: topo lib under the ci profile, clippy -D warnings, fmt, `python3 scripts/work.py lint`.

## Scope
injective.rs's graph arm and its docs, the census row, and new rows. Do not touch work/ outside work/embedchart/.
If the graph can't be read by value soundly as built (e.g. γ past its piece has no usable bound), stop and report to @parent with what you found: that is a design question, not a workaround.

Open the PR, wait for gate ok, and report to @parent: head sha, measurements, mutant table. Do not merge.
