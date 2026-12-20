9666 FIX PASS 0287786c09
Branch embed/moving-corner-order-zero, one commit on 0656133266 (merge-only, no trailer, no PR). Hosted CI run 50658641166 at 0287786c09: gate ok = success (lint, kernel, slow set, corrupt input, mesh meter all success). closure 50658641093 still in progress at report time.

## Per item
1. Wiring pinned. Rows moved into presentation_rows as `crates/topo/src/injective/presentation_rows/corner_on_its_edge_rows.rs` (`#[cfg(test)] mod`, as link.rs/movefac.rs do; needed for the fixtures). New: `a_corner_piece_names_the_edge_its_origin_is_the_end_of` (R1's, the rims' ends 1 mm apart, through present_plane) and `the_read_is_reached_through_the_presentation` (floor + face folded off rim 0 → present_plane → planes_through → sign_on: read in parts and signed; rims lifted 10ε → check 5 refuses → read by value, not signed; folded off rim 1 → origin is not the plane's edge). The fixtures' `on_plane` now comes from check 5: factored as `validate::edge_on_plane` (the one-face read, called by tier3_local_checks_marked and by the rows' `checked`), carried through `Facts::of`. All 7 old rows call `checked` instead of typing the answer.
2. Gate conditions: `a_corner_that_is_not_the_origin_is_read_by_its_value` (rectangle from x=0.5 / y=0.5, plus the three far corners named as the zero, via sign_on); `the_frame_slack_is_read_over_the_normals_length` (plane leaned 1e-2 rad off the line, |n|≈1e-2 at every member, asserted < 2e-2).
3. Claim tied to the plane: `On.built` and `through_one_line` removed. New `injective::anchored` module: `Anchored { n, q, anchor }`, fields private; `Anchor::Through(EdgeKey)` (part 2 adds a variant + constructor `Anchored::through`-style); `Psi::Anchored(Anchored)` is a new Psi variant, read as Linear everywhere through `bare()` (10 match arms) except `corner_on_its_edge`, which takes the claim only from the ψ it reads (signature now `(psi, p, (s,t), band)`, no `On`). `..on` cannot carry anything now; R2's row-(b) pairing is now an ordinary `Psi::Linear` built from `bare()`'s n,q, so it has no claim and is read by value. A re-paired `Anchored` cannot be built outside the module. The chain arm returns `plane.bare()`. Removing `built` dropped the 20 `built: None` literals.
4. One line spelling: `anchored::line(r)` (mid-span point + stored direction) is the only source. planes_through's `lines` reads it, `Anchored::through(r, |d| lean)` reads it, and `about` takes the rim alone.
5. `on_plane`: kept for `Curve3::Line` only (in edge_on_plane). Field doc, accessor, Facts doc, the module header (fifth bullet) and edge_on_plane's doc all say "within ε". `keep_on_plane`/`keep_singular` share a generic `keep_once`.
6. Docs: module section "A corner at a listed vertex" now names the three-part read and "within ε at every member". sign_on's "Where ψ is zero" (which said "by its value under every separator") and the Point arm comment are fixed. Not changed: the vertex-alone plane doc (~21168) and the graph doc (~23055), which cite the section and stay value-only, since those separators carry no claim. The read's doc and the rows header say "three parts".
7. `corner_edge` renamed `origin_edge`, `CornerEdge` renamed `OriginEdge` (`corner: bool` kept). It is set only on the strip-end quadrant and the two cones (the zero can be a Point there); the acute quadrant, always a Zero::Side, is now None, and the doc says so. "Origin is e1's end" is now built in: `TwoEdges.from` is set in `two_edges` from the same r1 whose end is `o`, so the three literals and the closure are gone.
8. members row: dropped `lift + 1e-15`; asserts ≤ ε, and the Red-if says so.
9. DESIGN `[topology.tiers]` order-zero means: 9 lines down to 6. It states the origin condition ("corner presented from the end of the line edge a plane separator was built through"), puts the principle first ("each part read by what already decided it"), and has no status words.
10. Budget row: says the harness is uncommitted and nothing re-takes the numbers. The "correlation lost" cause is replaced by "only the refusing reading was counted"; "two parts" becomes "three", and the type name is updated. where_it_meets row: 2^50 is marked as an estimate from the 55-frame depth, and an "Owed once it clears" paragraph names the body-level Sym row of corner_on_its_edge. `grafted_into` now destructures `Self` without `..`.

## Mutants (each red on a committed row; rows + chain row run per mutant)
| mutant | red on |
|---|---|
| origin names e2 (two_edges r2) | names_the_edge_its_origin…, reached_through_the_presentation |
| on_plane true at presentation | reached_through_the_presentation |
| check 5 keeps every arm | (c) off_its_face…, reached_through_the_presentation |
| Facts::of drops on_plane | all 10 rows that call `checked` |
| chain arm keeps the mint | a_chain_rim_off_the_first_rims_line_is_held_to_the_band (destructures Psi::Linear; doc and Red-if extended) |
| at_origin taken true | a_corner_that_is_not_the_origin… |
| slack without /|n| | the_frame_slack_is_read_over_the_normals_length |
| a1 anchor ignored | (d) other_edge, reached_through_the_presentation |
| a2 check 5 ignored | (c), reached_through_the_presentation |
| a3 slack dropped | frame-slack row, normals_length row |

## Lines
8 files: +941 −660, most of it from the rows file moving (369 deleted at the old path, 589 added at the new). injective.rs +257/−227, of which 67 lines are the rename `corner_edge: None` → `origin_edge: None`. rest_facts +34/−26, validate +37/−18, DESIGN +6/−7, work rows +18/−13.

## Checks (local, gate profile, own target dir)
- run-gates.sh: green. It went red twice first and I fixed both: the new mount needed `#[cfg(test)]` for witness-not-ambient, and `T: Decide + Real` became `T: Decide` for no-extra-real-bounds.
- fmt: clean.
- clippy -D warnings: topo all-targets all-features, lib, and lib all-features all clean.
- rustdoc step: clean after one fix (`[line()]`).
- work.py lint: ok.
- topo fast set (`--profile ci -p topo`): 5467/5467.
- slow rows of the edited files (injective/rest_facts/validate, default profile): 891/891.
- The 14 touched rows at ε 1e-6 and 1e-12: green.
- Two existing rows that destructured the one-line plane as `Psi::Linear` (`the_plane_through_a_sides_line_is_normal_to_it_and_on_it`, `a_plane_through_a_turning_line_edge_holds_it_for_every_member`) now match `Psi::Anchored`; the second also asserts `Anchor::Through(edge(1))`.

## Sweeps
- `Psi::Anchored(` construction: one production site (planes_through's one-line arm).
- `origin_edge: Some`: 2 sites, both able to read a Point.
- `..on` updates: 3, all in tests, and none can carry a claim now.
- Wildcard matches on Psi in production: only `side`'s `Psi::Graph`/`_` (correct for Anchored).
- Blind spot: matches written `Psi::Linear {..} => …, _ => …` in test code would treat an Anchored as "other". The fast set is green, so none changed a verdict.

## Not done
- Nothing from "Taken" was left out.
- R1's 8393 hand-kept list and the on_plane bool copied at presentation were not in the brief; untouched.
- No new filings.

https://claude.ai/code/session_018u3gVFQSECnnYvnvggrF2a
