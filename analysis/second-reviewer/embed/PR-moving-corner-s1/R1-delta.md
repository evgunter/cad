9666 DELTA
Checked `0656133266..0287786c09` at head `0287786c09`. Probes: `embed/moving-corner-s1-review-96935b-delta` (`5af0a6cf44`, the fix head plus runtime mutants; a second branch because the first carries mutants of the old shape). No PR.

No MAJOR. M1 is closed.

## 1. M1: closed
Each mutant run against the whole topo lib fast set (`--profile ci -p topo --lib`, 4,346 tests; green unmutated). Red rows, all in `presentation_rows::corner_on_its_edge_rows` unless named:
| mutant | red on |
|---|---|
| m5 origin names `r2` in `two_edges` | `a_corner_piece_names_the_edge_its_origin_is_the_end_of`, `the_read_is_reached_through_the_presentation` |
| m1 `on_plane` true at presentation | `the_read_is_reached…` |
| m6 check 5 keeps on every arm | (c) `a_corner_off_its_face…`, `the_read_is_reached…` |
| m7 `Facts::of` drops `on_plane` | 10 rows (every row that calls `checked`) |
| m4 chain arm keeps the claim | `presentation_rows::a_chain_rim_off_the_first_rims_line_is_held_to_the_band` |
| m2 origin check dropped | `a_corner_that_is_not_the_origin_is_read_by_its_value` |
| m3 slack without `/ |n|` | `the_frame_slack_is_read_over_the_normals_length` |
| a1 anchor ignored | (d), `the_read_is_reached…` |
| a2 check 5 ignored | (c), `the_read_is_reached…` |
| a3 slack dropped | the slack row, the normals-length row |
- This matches the fix report's table row for row.
- `on_plane` does come from check 5: `checked` calls `validate::edge_on_plane` (the function tier 3 now calls), reads it back through `Facts::of`, and asserts kept ⇔ no finding. `floor` fills the boundary's facts the same way.
- "Origin is e1's end" is now one construction: `TwoEdges.from` is built from the same `r1` whose end is `o`. Two sites carry it (strip-end quadrant, the cones); the acute quadrant is `None`.

## 2. m1–m4 and the style items
- m1 (two gate conditions): closed, rows above.
- m2 (docs saying value only): closed. Module section, `sign_on`'s "Where ψ is zero" and the arm comment name the three-part read. I accept leaving the vertex-alone and graph docs: those separators carry no claim.
- m3 (`on_plane` docs): closed. Line edges only, "within ε" in all five places; `keep_once` shared; `grafted_into` destructures.
- m4 (hosted runs): closed in the PR body, which now ties each run id to its sha. At `0287786c09`: CI 50658641166 success, merge ref success, closure 50658641093 still in progress when I looked.
- Taken style items (one line spelling, `origin_edge` rename and where it is set, "three parts", the `1e-15` clause, the work rows): done as reported. Stale-name sweep (`BuiltThrough`, `through_one_line`, `corner_edge`, "two parts", "within the band of the plane") over `crates/topo/src`, DESIGN and the two rows: clean.
- Not taken, and I accept the brief's reasons: the frame-slack term, the `None` literals. Untouched and not in the brief: the hand-kept list at the acute quadrant, and `on_plane` copied into the piece as a bool. Both stay `unsure`/`likely` style items, not blockers.

## 3. `Psi::Anchored`
- **Split or re-pair: no.** `Anchored`'s fields are private to `anchored`; `through` is the only constructor and takes the rim it claims. What leaves it is `n()`, `anchor()` and `bare()`, and `bare()` is a `Psi::Linear` with no claim. `corner_on_its_edge` no longer takes `On`, so nothing on `On` can move a claim. Row (b) now builds its moved plane from `bare()` and is read by value.
- **Production matches: all right.** My own sweep of every `Psi::` and `Self::` arm before the test modules: `Trig::psi`, `CapImage::psi`, `WallImage::psi`, and `Psi::{value, corner_value, rate, gradient_norm, second, lipschitz, linear}` each forward to `bare()`; the rest reach the plane through `psi.linear()`. The only wildcards are the `Psi::Graph`/`_` pairs in `sign_on`, correct for a plane. No `if let`, `let … else` or `matches!` on `Psi::Linear` in production.
- **The test blind spot: checked, clean.** Test-side patterns on `Psi::Linear`: the chain row (must be bare, and is what catches m4), the two `plane.bare()` destructures, and one `matches!(psi, Psi::Linear { .. })` at injective.rs:33603, which is a conic's own plane and stays `Linear`. None silently skips an anchored plane.
- Shape for part 2: a second `Anchor` variant and constructor fit without a second mechanism.

## 4. The DESIGN sentence
- It says what the code does, origin condition included ("presented from the end of the line edge a plane separator was built through"). Six lines, principle-first, no status words.
- The principle before it is unchanged: against main the order-zero paragraph differs only by the added clause.
- One thing it leaves implicit: that tier 3 read the edge on the face's plane is a condition, not only the source of the bound. "As tier 3 decided it" carries it; I would not hold the PR for that.
- "Decided zero at the band" is still the phrase for a decision made at ε. That is the orchestrator's open row, not this pass.

## 5. Nothing newly broken
- Topo lib fast set at the fix head: 4,346 of 4,346. (The fix report's 5,467 is `-p topo` with the integration binary, which I did not build.)
- Slow rows of `injective`, `rest_facts`, `validate` (`--ignore-default-filter`): 891 of 891, the fix report's count.
- The 14 touched rows at ε 1e-6 and 1e-12: green at both.
- Each new row runs in about 0.006 s.
- Not run by me: the sweep crate, the topo integration binary, clippy, the gates, rustdoc.

## MINOR
- **The PR body describes the code before the fix pass.** It still names `through_one_line::{BuiltThrough, plane}`, `On.built`, `Presented.corner_edge`, the old row file path and "7 rows". The body is the record of the change; it needs the fix pass written in before merge. Doc or claim only.

## NOTE
- m8, mine: dropping the line-only filter in `edge_on_plane` (keeping conics and splines again) turns nothing red in the fast set. The reader gates on a line on both sides, so no sign can follow; the filter is a fence with no pin.
- `the_read_is_reached_through_the_presentation` reaches the read at point enclosures, where the value read signs too; it asserts `corner_on_its_edge` directly, so the mutants still bite. The family through `present_plane`, and the Sym body row, remain owed as the `where_it_meets` row now says.

CLOSED
