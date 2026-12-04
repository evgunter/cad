# Review A: two shared arcs (PR 8195, frozen head `6d359244`)

**Verdict: APPROVE.** No MAJOR. No claim falsified. Every disclosed cover holds under the input
built to break it. Probes and mutants are on `embedcorner/review-two-shared-arcs-a` (`deb46ef6`
commit; `TMP_MUT=<comma list>`, each mutant at its real site in `corner_of`, `through_of`,
`present_curved` and `both_arcs`). Diff read against merge base `92e9a84a5`.

## Claims

1. **One curve. HOLDS (executed).**
   - `probe_band_apart_is_not_one_conic`: lower arc radius `1+ε`, or centre `1e-16` off in x or y.
     `Structural` at both vertices.
   - `probe_one_common_end`: two shared arcs meeting at one vertex. Read unkinked; refused with a
     1e-3 kink.
   - G1 at P and not at S′ cannot be built on one conic. It needs the two arcs to be over a turn,
     which `continues`' width check refuses. On two conics, `one_conic` refuses first.
   - Under `g1v,g1w` the band-apart probe and the quarter-turn probe both read as one. So
     `continues` is the only gate there, and it holds.
2. **Each face's side. HOLDS (executed).**
   - `probe_twin_on_the_same_side`: the disc's twin, with both uses and the face sense turned, is
     presented on the disc's own side.
   - Its carrier-arm sign equals the disc's (`Negative`/`Negative` inside, `Positive`/`Positive`
     outside), so the pair cannot be parted.
   - Tried at both vertices, inside and outside, and with the lower arc of lower key (swap,
     `probe_lower_key_reads_the_same_side`). The side does not move with key order.
3. **The whole span. HOLDS (executed).** `bothspan` reds `two_shared_arcs_of_one_circle_are_read_as_the_circle`
   and my one-end probe. At `(1,0)` the read span straddles `t=0`; the arc's own span `(0,π)` does
   not hold the vertex's column.
4. **Two keys at one point. HOLDS (by inspection).**
   - With `5v3`/`6v3`, the walls have one common end, `S′`. The `(true, true)` arm's
     `.find(common ∧ at)?` returns `None` in a cell at `P`, so no `both` corner forms there, and
     the pre-PR fallbacks run unchanged.
   - `one_shared_vertex`, `vertex_alone`, `tied_apart` and `graph_of` are untouched. `graph_of`
     and `cusp` decline a two-edge zero, which is conservative.
5. **Guards and mutants. HOLDS (executed; the PR's table reproduced).**
   - Singles: `noboth`, `bothspan` and `bothpast` red the circle row; `g1v` reds the posed row;
     `oneway` reds the two-ways row; `g1w` reds nothing.
   - Pairs: `g1v,g1w` reds the kink row (and my band and quarter probes); `g1v,oneway` and
     `g1w,oneway` red the union of their singles; `bothspan,bothpast` reds the circle row;
     `noboth,bothone` reds `two_arcs_of_one_circle_are_read_on_through_their_vertex`.
6. **Composition. HOLDS.**
   - Lens rows and `lens_or_on` are untouched apart from `both: false`.
   - Tour walk: `walk-head.txt` is byte-identical to 8188's apart from a trailing `DONE`.
   - The sibling 8191 (`closed-curve-vertex-alone`, `807a87e9`) changes only docs and the tracker,
     so no cell is claimed twice.
7. **Nothing certifies that should not. HOLDS (measure-branch census, plus local reruns).**
   - The census reads 2887 / 97 / 187 before and after. No move from `Crosses`, none to
     `Embedded`.
   - On head, locally: the three witness rows pass, and so do `a_torus_wall_corner_*` (which pins
     `Departure`) and the `band_closed_mixed_chain_shapes` rows.
8. **CI. HOLDS.** Run 47361165224: kernel reds only `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`
   (×3 ε). App, corrupt input, lint and meter are green.

## The orchestrator's checks

- **`g1w` covered by `g1v`. TRUE.**
  - With `one_conic`, the widths summing to at most a turn, and `o` continuing `e` at `V`, `o`
    runs the complement of `e` round the conic and arrives at `W` along `e`'s way out.
  - The only escape is the arcs together exceeding a turn, which `continues` refuses.
  - No row or probe reds `g1w` alone: the circle, two circles, one end, band apart, quarter turn
    and twin.
- **`oneway` a stated defence. TRUE (by inspection).**
  - A face whose loop has both `E` and `O` arriving at `V` (or both leaving) needs a third edge of
    that face at `V` to close the loop.
  - That edge is local, so `beside_of` lists it, and `graph_beside` refuses it: it touches the run
    at `V`.
  - The negative is therefore unpresentable with the cover intact.
- **"Soundness guards red only unit fixtures". Partly UNSURE, for `g1v`.**
  - The body says a valid body never presents their negatives.
  - For `g1v`, that needs two shared arcs of two conics at a degree-2 kink vertex, which only a
    tangency of the two faces' surfaces makes.
  - I built none, and the bicylinder's crossings are degree 4. The label is honest, but the
    reason given ("a body's arcs are one conic or not") is weaker than it reads.
- **No fallthrough.**
  - Where `both_arcs` declines, `present_corner` returns `None` and the fallbacks run, exactly as
    before the PR.
  - Where it reads and `present_curved` returns `Err`, the `Err` stands. The pre-PR fallbacks on
    two shared walls (`vertex_corner` and `curves_corner` need unshared walls, and `beside_curve`
    only types a refusal) read nothing, so no reading is lost.
  - Census: nothing lost. Soundness: none, since refusing certifies nothing.
- **Refusal kind: Budget honest. HOLDS.**
  - `corner_read` now counts the `both` corner read, so `beside_curve` types `Local` where it typed
    `Structural`, and the walk splits on to cap × wall at `P` (the P1, as traced).
  - Only `a_solid_holding_a_tied_vertex_is_read_at_second_order` pinned the typed refusal, and it
    is re-pinned, asserting the pair at the budget (plane × cylinder, no shared edge) and the
    shared pair alone `Embedded`.
  - Census door and nextest grep: no other caller depends on it.
- **Quarter-turn ellipse. Fail-closed, HOLDS (executed).**
  - `probe_quarter_turned_ellipse` (semi-axes swapped, `u_ref` on y, span `(π/2, 3π/2)`) is
    `Structural` at both vertices. The control, stated alike, is read at both.
  - It is refused by `continues`' `one_conic` alone (the `g1v,g1w` pair reds it).
  - The other routes are closed. `lens` and `alone` corners need one or no wall shared. Nothing
    else calls `one_stated_conic`, `one_conic` or `continues` except `lies_back`, which refuses.

## Findings

- **NOTE (pre-existing, filed).** `band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
  is red on head, on the base `92e9a84a5` and on `origin/main` `9c83233b`, with the same verdict:
  `Uncertified{Vertex(27v3), Departure}` against the `Edge` pin.
  - It is a slow-set row, so it is not in CI's gate.
  - Already filed: `work/green/the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main.md`.
  - It is not on the brief's known-red list.
- **MINOR (by inspection).** The split row's census moves 4 asks from `Edge/Departure` to
  `Vertex/Departure` (24 → 8 + 12 Budget + 4). The table shows it, but the prose ("the walk goes
  on to cap × wall") explains only the Budget 12.
- **NOTE.** The PR body says both "where `both_arcs` declines … the fallbacks run as before" and
  "a refused `both` corner does not fall through". Both are true, at different layers
  (`reading_in`'s `None` vs `present_curved`'s `Err`), but read together they look contradictory.

## Style

Exercised: Q1, Q2, Q3, Q4, Q7. Q8 was not exercised: `injective.rs` is about 40k lines, and I read
the touched functions and their callers only.

- **Q4, `injective.rs:1980–1990` and `:6690` (`likely`).** `Along.params` is documented as
  "where on its **one** edge's carrier the zero lies".
  - The `both` zero now lists two edges and carries `E`'s parameters.
  - Soundness rests on "no separator is built over two edges" (`graph_of`). That invariant is held
    in prose: nothing types it.
  - This is the doc rotting while the code stays right. A future separator over two edges would
    read `O` through `E`'s parametrization silently.
- **Q1, `injective.rs:8530` (`one_way`) vs `:9982` (`traversed`) and `left_is_above` (`likely`).**
  - `one_way` adds a private spelling of "which way a use runs at a vertex": `ue.plus == (end == Finish)`.
  - That is the class `a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`
    lists. Not added there.
- **Q3, `two_shared_arcs_the_loop_runs_two_ways_round_are_not_read_as_one` and `…_of_two_circles_are_not_read_as_one` (`likely`).**
  - Both assert only "not a two-edge zero".
  - A wrong-sided one-edge reading, or an `Of` of another shape, passes. They cannot go red on a
    reading that names the wrong side with one edge.
- **Q2, `both_arcs`' doc (`unsure`).** The `g1w` justification (a paragraph) is longer than the
  one-line check it defends, and it was added in the head commit after the code. It is true,
  though (see above).
- **Q7, `corner_of`'s `(true, true)` arm (`unsure`).**
  - The `?` inside the struct literal makes `corner_of` return `None` mid-match. It is the only arm
    that consults `at` after the common-end match.
  - The one-shared arms with a single common end take `v` whether or not it is in `at`. That
    asymmetry is pre-existing, and the new arm makes it visible.
- **Q1, `whole: matches!(carrier, Circle | Ellipse)` (`:6695`) vs `Along::of`'s `own` (Line | Circle) (`unsure`).**
  This is pre-existing: two spellings of "whole". The `both` zero inherits the curve one, so it is
  not new here.
- **Q6, `.config/nextest.toml:36` (`unsure`).** The slow-set comment says 4.8 s, while the body
  measures 4.8–10.1 s hosted. The comment states the low end.
