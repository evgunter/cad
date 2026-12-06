**You are the implementer lane of the EMBED unit on `embed/near-run`**, re-aimed by Ev's ruling on PR 8452 (merged, `dcb9d49fdc`). Your standing rules are unchanged (the first brief's: branch `embed/near-run` only, no trailers or model names, `gh api` REST, builds outside the checkout, foreground only, `docs/prompts/implementer-discipline.md` binding, report by `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`). PR 8408 stays the unit's PR, in draft; I retitle it.

## What Ev decided

`docs/DESIGN.md` `[topology.tiers]` on `origin/main` is the text; read the whole clause, and `[topology.census]` beside it. In short:

1. Beside what two faces share (an edge, or a vertex alone), the embedding question asks two things, both as **distances to the other face itself**, never to the surface or curve a cell lies on continued past it:
   - **Each part of either face's boundary that does not meet what they share** (an edge with no vertex on a shared cell, a vertex off it) is asked its least distance to the other face AS TRIMMED, **read on the part's own pieces**: bounded from BELOW over that face's surface less what is DECIDED outside its trim (surface not decided outside is kept, which only lowers the bound), and from ABOVE by points decided on the face (a point of a cell decided inside, or a point of the face's boundary). Nothing asks where on the face the least is attained: no nearest point, no foot. More than the band clears the part. A reading inside the band refuses, **naming the part, the face and the gap**.
   - **A face with no such part** is asked the distance to the other face of its point farthest from what they share; between flat faces that is its far reach times the sine of the angle between them, taken as one from a right angle on.
   Both are refined until each resolves against the band.
2. **A certified pair of cells is proved to meet only on what the cells share. No length gates that proof**, and it answers for no part of a boundary. A boundary part's distance may refuse a body whose two faces share an edge; between cells of the two faces themselves a distance still only clears (PR 7994's rule, whole).

Ev asked whether the nearest surface point is needed, and the answer above (it is not) is what was approved. The stated limit Ev has seen: surface is dropped only once decided outside the trim, so about one band of surface around a face's trim stays in the cover, and a part between one and about two bands from the other face's EDGE, over that fringe, is valid and refused. A separate lane is measuring that window and the cost along a trim on a prototype (`embed/near-locus-probe`, measurement M5); I forward its numbers as they come.

## Your unit now: the two asks, before the walk

**Build, in the question (`certify_pair_in`'s caller side, before any cell is certified, so a sliver is refused before `strip` could certify its cells):**

1. **The boundary-part reading.** For each pair of faces that share an edge or a vertex, each part `Keyed` finds, on its own curve pieces (a vertex part is a point), against the other face:
   - from below: the least over the face's cover, a pairing of an EDGE PIECE with a FACE CELL that the walk does not have today (it pairs face windows only). What exists to build it from: `arc_enclosure`, `arc_distance_floor`, `separation`, `RegionMemo::ask` and `cell_region`'s placement (cells decided outside dropped and counted, undecided kept). Refine both sides until the bound passes the band's top or the reading from above falls inside the band, under a typed budget (`RUN_CUTS` is yours to keep as that budget).
   - from above: points certainly on the face. Your bracket search, re-aimed from the shared span to **each boundary edge of the other face over its own span**, is one source (a boundary point is on the face); a point of a cell decided `Inside` is the other. **A station of an `Undecided` cell never counts as on the face**: that is the defect of `work/embed/a-station-off-a-faces-trim-by-less-than-the-band-convicts-a-valid-plane-body-of-crossing.md`, and this reader must not mint a second instance of it.
   - the refusal: typed, naming the part, the other face and the gap (`NearPart` and the `Sliver { near: Some(..) }` you have; the shared cell is part of the other face's boundary, so "within the band of a shared cell" is a case of this, not a second reading). Where the least falls in the undecided fringe and no point decided on the face is within the band, the refusal is by budget and names what it can; say exactly what it names.
   - at or below ε the part is coincident with the face: say what `[topology.census]` and tier 3 make of that today and read it the same way; do not invent a concession.
2. **The wholeness reading**, asked once per pair and only of a face with NO such part: its farthest point from what the two share, asked its distance to the other face. Flat faces read far reach × sine. For a curved face say what you read and why it is a distance to the other face and not a lever in disguise. The witness point is a heuristic; soundness must not rest on it being the farthest (the reading clears only if a point of the face is certified more than the band from the other face... say precisely what "neither face lies wholly within the band of the other" needs and build that).
3. **Take the near-run lever out of the certificate path on your branch**: `PairRun`, `Side::low`, `settle`, `RunMargin::Levered`, `RunFrom::Span`/`RunFrom::Point` as a lever's from-set. On your head the certificate's gate is main's again (tier 3's kept far run through `LeverAt::Run`), untouched. **Removing main's gate and tier 3's kept runs is the NEXT unit, not this one**: this unit only adds asks, so on your head no body may become `Embedded` that main refuses, except by a reading you can name.

**Measure first, and send me the measurement before you build past the plumbing** (at most 60 lines; a real checkpoint):
- What in the tree already pairs a curve piece with a face cell or bounds a curve's distance to a face's surface window (read `clearance.rs`'s window kinds and `containment`'s arc readers before answering), and what you must write.
- Which of your built pieces carry over as they are, which are re-aimed, which go; the size of the diff that goes.
- For the bodies the asks must decide (list below), what each reads TODAY on your branch and on main.
- The order question: where exactly the two asks run relative to tier 3, `strip` and the walk, and what a pair sharing only a vertex is asked.
- Any sentence of the DESIGN text that cannot be built as written. That is the most valuable thing you can send me; say which sentence and why.

**Rows to pin** (each at `f64` and `Interval`; fixtures exist on `origin/embed/near-locus-probe` and in `crates/topo/src/tongue_rows/` on `origin/embed/wedge-clears`, both read-only for you; copy fixtures as test support):
- the tongue (an edge T of B hangs 5e-9 m over a part of A past the shared edge's end): refused, naming T, A and the gap;
- a notched tongue (the end vertex's edges well apart, T in the band): refused by name; with T lifted clear, the asks pass;
- the control tongue (valid): the asks pass (its remaining refusal on wedge-clears' head is the certificate's, the next unit's ground: say what your head reads on it and why);
- a part 5 µm from the shared edge at a sine of 1e-3 with the other face cut away beneath it: clears (use a gap the reader resolves within its budget and say what the budget costs there);
- the same with the face beneath: refused by name;
- a fin with a collinear neighbour edge: passes, with no cuts toward the edge's end;
- a sliver wedge and a shallow curved lens wholly in the band: refused by wholeness; the same lens clear: passes;
- the fringe: a part 1.5 bands outside the other face's edge: record what it reads (the stated limit), pinned as what it is, with a row file for it;
- the tour's embedding walk and the suites: **no body main certifies refuses on your head**. A body that does is the unit's stop: send it to me.

**Mutants, BUILT, red by name, tree diffed clean after each:** the surface distance read without the trim (must refuse the fin or a tour body); an undecided cell's station taken as on the face (must refuse the control or convict where it should not: say which row); the boundary-edge reading dropped; wholeness asked of a face that has a part; wholeness skipped (the sliver passes the asks); the band's top moved by a factor of two each way.

**Then** the suites as before (topo and sweep whole at ε 1e-9, the injectivity rows at 1e-6 and 1e-12, the tour walk, before and after, every moved verdict or receipt listed and traced), the costs of added rows alone in the gate's profile, and the PR body.

**Not in this unit:** removing `LeverAt::Run`'s gate, tier 3's kept runs, `Locus`/`EdgeLocus`/`run_from*`, or `strip`'s lever at `extent_of` (the next unit, stacked on yours); the second-order (sagitta) arm; `docs/DESIGN.md`.

**Shared ground.** `embed/wedge-clears` (PR 8359, in review, frozen) changes `Bound::pair`'s routing and adds `strip` in `injective.rs`; it lands before you: merge main when it does, and re-run the tongue rows. `embed/cover-gauge` moves the ellipse gauge into `geom` (my earlier note). `embed/joint-lift` and `embed/one-unread-corner` are live in `injective.rs`'s lift and corner readers. `embed/spline-locus` lands within the hour.

**Review tier (decided now):** dual, letter H: a new reading that both clears and refuses on the verdict path, with a soundness argument that is not believed by reading it.
