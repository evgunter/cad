# Fix pass 2: PR 9629, share-nothing (`embed/share-nothing-parts`, reviewed head `f05ff0a342`)

The whole-unit review is NOT-MERGEABLE-AS-IS on one MAJOR. Everything else held: the slack bound, the Interval lane, every cylinder face built, every crossing. The reviewer's probes and a runtime mutant switch are on `embed/share-nothing-review2-03b41e` @ ab56a2b0d2, with its report at `probes/share-nothing-review2/REPORT.md` (the switch is `REVIEW2_MUTANT`, and `REVIEW2_NOREVERT=1` builds the sense-against twins). Take its probes into the suite as rows where an item says so. Discipline: `docs/prompts/implementer-discipline.md`. Push to `embed/share-nothing-parts`.

## Correctness

1. **M1 (demonstrated): at `f64` a complement face is read as bounded.**
   - The shoelace in `bounded_side_loops` is taken about the chart's origin (≈`cover.rs:1986`). Far up the axis, its products are |u|·|v| large beside a loop area of 1e-14, so 60 of 5,824 complement walls (at v = 100 and 990 m; r 0.7 and 50; spans 1e-10 to 1e-5 rad) get a window under a turn. Example: r 50, u (3.0, 3.00000003), v (100, 100.0000001), tilt 0.3, read window u (2.999999999999999, 3.0000000300000007).
   - Main's straight rule has 5 of the same, and this head adds the 55 with curved rims.
   - The reviewer's mutant `centred` (each corner less the first) reads 0 wrong and decides every case. With it, Interval windows 5,616 bounded walls where the head windows 2,565.
   - The fix: take the area about a point of the loop (or otherwise make the decision's rounding scale with the loop, not with its distance from the chart origin), and make the doc's "only costs cells" true at `f64`.
   - Take `review2_thin_margins_f64` in as a row, cut to what runs under the 0.25 s bar, or as a slow-set row with a fast witness case beside it. It must be red on `f05ff0a342` and green after.
   - Say in the body whether the same exposure remains anywhere a one-loop complement face reaches the rule (a torus or sphere complement, which the reviewer flags by inspection).
2. **The slack at `f64` can round to 0** (1 piece in 20,000, area 3.7e-27; `review2_a_far_short_pieces_slack_at_f64` red on the head). Make the slack outward so it cannot be zero where the piece has area. Take the row.
3. **Sense pins both ways (test gap, demonstrated by surviving mutants).** Every bounded fixture has `same_sense` true and every complement false. `alongtrust` survives every fast row, and `againstnone` survives everything, so the `0 − twice` arm's window is unpinned. Add fixtures built against their chart normal (the reviewer's `REVIEW2_NOREVERT` twins): a bounded face with sense against and a complement with sense along. Both mutants must go red on a fast row.
4. **Slack, box and piece-count pins.**
   - `halfslack` survives the author's bound row, whose doc says "Red if the bound drops a factor". Make the row red at ×0.5, or make its doc say what it catches.
   - `noslack`, `endsbox` and `pieces2` survive every row. Try the reviewer's suggested row for `noslack`: a sliver between two near-coincident ellipse arcs, one split into two edges so the chord polygons don't line up, on the complement. Pin `endsbox` if a row can.
   - For `PIECES`: its doc names only `chart_boundary`, while `bounded_side_loops` now reads it too. Say why 16 is enough, and pin it, or say why it can't be.
5. **Two readings of one quantity (style, the P1 class).** The kernel already reads the sign of a cylinder face's signed chart area against its sense: `boundary_material_sign_loops` in `geom-brep/src/props/curved.rs`, the rotational lane's Green form in `props/quad/rotational.rs`, which tier 3 holds the sense bit to (`validate.rs`). It is enclosed and refined over pieces. `bounded_side_loops` is a second reading with its own pieces, slack and decision. Read both. If the window can take its side from the existing reading (or both can read one home), do that here. If not, say why in the body and file a P1 row (the two readings and what keeps them apart) on the owner of the shared ground (`work.py territory --files -`).

## Records and docs

6. **The PR body:**
   - m1: the scope claim is empty. Only the cylinder (and the cone, which has no channels) mints a curved harmonic image: the sphere and torus arms mint only `Angle`/`fixed_angle` pairs, and the reviewer's `census` mutant never fired over 8,477 tests. Drop "torus, sphere and sheet faces are now decided too", or say exactly what changes there (nothing, today).
   - m5: the "why at the window layer" list still describes the withdrawn presumption ("the rule reads no arithmetic").
   I will rewrite the body from your report; give me the facts.
7. **m4:** the Interval brick row runs 0.227 to 0.302 s alone in the gate env, at the bar. Move it to the slow set, or cut it under.
8. **The row `the-part-ask-reads-a-plane-against-a-spindle-sheet…`:** it is a latent refusal, not latent unsoundness, so check its band (P3 or P4) against `work/README.md`.

## Style (one pass)

9. Do each, or say why not:
   - the same `cut` closure is written twice (≈1969 and ≈2126);
   - the `match` on `harmonic_rates()` whose first arm's guard reads two other accessors (≈1958);
   - `slack` accumulated as a side effect inside the arm that builds `at`;
   - `b` and `bb` naming, and the `rate` closure rebinding `a, b, l`;
   - the slack's doc: state the last step (w·Var), and that the box's convexity holds the chord;
   - the 120-column doc line (≈1399);
   - `cylinder_window_rows.rs`'s 130-line macro, where a generic function would do;
   - a third `const TURN` beside `injective::TURN`;
   - `bottom` re-deriving the fixture's plane by hand;
   - `named` finding a face by a substring of its key's `Debug` text.

## Report

Back to the orchestrator, in 150 lines or fewer:
- the head sha;
- each item → what you did;
- the mutant table (the reviewer's 16 plus `centred` as the fix);
- the M1 row red on `f05ff0a342` and green at head;
- what item 5 found;
- rows filed;
- the fast-set and diff-row verification.
