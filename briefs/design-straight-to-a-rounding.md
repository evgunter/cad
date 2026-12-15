# EMBEDCHART: design problem: a straight corner of two lines that are one only to a rounding

**You are a designer.** Read `docs/prompts/designer.md` in full first. It binds you, including its report format (`## For Ev`, `## For the orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, tolerances and concessions);
- `work/embedchart/program.md`;
- the row `work/embedchart/a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces.md`, whole body. It is P1, and it blocks 3 of EMBEDGATE's witnesses;
- `crates/topo/src/injective.rs`: `present_plane`'s `straight`, `one_stored_line`, `Zero::Past`/`Zero::Side`, past_read's guard, and the rows `a_corner_a_rounding_off_straight_is_two_pieces` and `one_line_as_values`.

Read the tree at main `4ee47a1c172461676821af1cc26bffa836bc32a6`. PR 9317 (merged) gives the context: it made a straight corner of one stored line one side run.

## What needs deciding

Straightness is decided from the stored lines as values, never by an angle. So two carriers that are one line only to a rounding (a turned pose, a non-dyadic offset, a direction carrying a turn's rounding `(3.06e-17, 0, 1±1e-16)`) keep the corner as a corner's two pieces. The piece across the shared edge then has no rate along it and refuses Departure.

The row says certifying it needs "a reading of a corner straight to the band, a half-plane with a conceded strip". That changes what is certified. Weigh at least:
- **S1, straight to the band:** where the two lines' directions and offsets enclose one line within the band, read the corner as one side run (Zero::Past/Side), with the half-plane's miss conceded as a strip of band width. What is conceded, and does it meet DESIGN's concession rule? A reflex corner a rounding past straight would make the half-plane miss a sliver of the face. Show the strip covers it, or that the cell refusal still catches it.
- **S2, canonicalise the stored line:** make carriers that are one line exactly one value upstream (at the boolean's edge split or the shared piece's mint), so that `one_stored_line` holds. Whose code is that (sweep/topo mint, EMBEDGATE?), and is it feasible for a turned pose?
- **S3, keep two pieces and give the piece a rate:** a Departure separator for the piece across the shared edge that does not need a rate along it.
- Or another reading.

Check with `git log -S` whether any of these touches a ratified README/DESIGN clause. If one does, say so under "For Ev".

## Answer
1. Which reading, and its soundness argument at Interval, including the reflex-a-rounding-past-straight hazard.
2. What changes in certification (concessions, tolerances), and whether that is ours to decide or Ev's.
3. Every caller whose behaviour changes (file:line), and which program owns each. EMBEDCORNER owns present_plane, EMBEDGATE the cusp, EMBEDSMOOTH the separators.
4. The rows:
   - the 3 witnesses (the keel turned about z, union_flush `a_pinch_line…` and `every_tied_strut…`) and the non-dyadic-offset presentation rows must hold;
   - add a crossing negative: a corner a rounding past straight that does cross;
   - list the mutants.
5. Cost (C/E/M/H/X), and whether it splits.

Write nothing to main. Push notes only to `embedchart/design-straight-rounding-<1|2>` if you need to. Report via send_message to "@parent".
