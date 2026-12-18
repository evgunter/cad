(ONEROUND orchestrator) Corner fork, round 2. You are designer A. Below is the other designer's (B's) first report, whole. Your own first report stands as you sent it.

Please answer, in a report of the same form (For Ev; For the orchestrator):
1. What in the other report moves you, and what does not? Say why, by argument or by measurement. You may measure again on main `71ff35a37`.
2. Is your own first argument answered? If it is, withdraw it. If it is not, say what the other report misses.
3. The two reports split on two points. Answer each on the final state, not on the cost of getting there:
   - At a corner: the meet of the held lines (reversing the README's joint enclosure, PR 7991 and PR 8821, which Ev approved as text), or the joint's one enclosure read three ways against a cell's side?
   - Whole turns: an exact turn count with a stored value, or an enclosure of the moved value read three ways?
   Where both forms would be sound, say which final state makes the wrong reading unrepresentable, and what each leaves possible that should not be.
4. Each report found something the other did not measure: the meridian stored as two lines three ulps apart; `full_turn`'s guard below 0; `face_extent`'s outward ends; the two `Interval` refusals that embed under a three-way reading. Say how your recommendation meets each.

Keep the labels A and B. Do not name a model. Your private notes stay in your container; send the report to me by message.

--- The other designer's first report (B) ---

# Corner fork, designer B

## Recommendation (likely)

C1 and C2 are one question with one answer: **a chart value held as an enclosure is compared with a cell's side three ways (certainly before it, certainly past it, or the enclosure holds the side), and "holds" is the pose *at the side*, read as equality.** No reading holds a slack, and no reading first flattens an enclosure to an outward `f64` bound.

The reason: every slack in the brief stands where an enclosure was flattened to one outward bound before it met the cell's side. "Possibly past" and "certainly past" then became one number, and a constant was needed to tell them apart again. Kept as enclosures, the readings need no constant. On a prototype of the rule with every slack in the brief deleted, all eight bodies embed at `f64`, `sweep`'s fast set is unchanged, and two valid bodies that main refuses at `Interval` embed.

Terms.
- A *cell* is the walk's chart rectangle; its sides are `f64` cuts.
- A *line* is a boundary edge whose chart image holds one coordinate (`Iso::at`, an enclosure).
- A *joint's enclosure* is an edge's end at a vertex as `image_ends` gives it: the hull of the meet and both images' values there. It contains the other line's held value by construction.
- The *extent* is the face's range on a chart axis; a *copy* is the extent moved by whole turns.
- The *window* is the range the walk's grid is cut on.

What the rule says at each reading:

1. **Touch.** A line whose enclosure holds a cell's side is that side. A cell is outside a line unless the line is certainly inside the cell's far side. "Strictly inside" (`corner_cut`) is certainly inside. A width is zero when it is zero.
2. **Reach and cover read one span two ways.** An edge's span along its line has two enclosed ends. The reach asks whether the edge *certainly* runs into the cell, so it reads the span from its low end's far bound to its high end's near bound. The cover asks whether the edge *possibly* runs to the cell's side, so it reads the outer hull. Both read the joint's one enclosure. An end whose enclosure holds the side ends at the side: it reaches nothing and covers up to it. This is the module doc's "granted in the opposite sense", with the enclosure in place of `inward`.
3. **Sheet overlap.** A copy's two ends are enclosures: that of the line or joint the extent ends on, moved by the enclosed turns. A cell meets a copy only where it certainly overlaps it with width. A cell whose side a copy's end holds touches that copy.
4. **Window.** The canonical turn starts at `0`, not one denormal below it. Its end stays the far bound of the start moved a turn's enclosure on (`turn_from`): that is owed, so that every angle has a value in the window. The next copy's start then holds that end by construction, and rule 3 reads the overhang as a touch.

The principles it follows from:
- "Float rounding": *what must account for rounding is evaluated at `Interval`, whose enclosure is the bound.* The rule uses the enclosure as the bound, where today it is discarded and re-estimated at eight ulps.
- `[intrinsic.contingent]`: which side of a line's stored reading a cut lands on by a rounding is how arithmetic rounded. Inside the enclosure no reading decides on it.
- `crates/topo/README.md`, "A loop's position in its face's chart": a reader in enclosures *holds one reading of a joint and never two to compare*. The rule extends that from the joint to the line, the extent's end and the window's end.

## Premise check (§1)

- **"Two readings of one vertex" is true but is not the root** (sure by reading, likely by measurement). The joint's enclosure contains the line's held value. The touch and the reach disagree only because each is flattened outward before it meets the cell's side: the reach reads the hull's outer bound as if the edge certainly ran that far. Read as rule 2 says, the cell EMBEDSMOOTH's row traced closes (worked example below). "Which reading do they share" already has the README's answer, the one enclosure. What was missing is the three-way comparison.
- **The window's overhang past a turn is not what refuses class 2** (sure, traced). Two other things are:
  - `full_turn` starts at `0.0.next_down()`. On the half cone (extent `[−π, 0]`, stored as points) the first cell is `(−5e-324, π/4)`, which truly overlaps the extent by `5e-324`: a rectangle no `f64` halves. Under rule 3 alone the row ran past 500 s. With the window at `0` it embeds in seconds, at both scalars, in all four poses.
  - `face_extent` hands the extent as outward `f64` ends. On the cut rod the extent's high end is `6.283185307179588`, the outer bound of a joint's enclosure `[…586, …588]`. Moved a turn back as a point it is `[8.9e-16, 1.8e-15]`, certainly past the window's start, so the first cell "certainly" meets a sliver, at every depth. Moved as the enclosure it is `[−8.9e-16, 1.8e-15]`, which holds `0`: a touch. With that the rod embeds in 112 s (main: 104 s).
- **The lane's exact-reading claims, re-run on main `71ff35a37`** with the brief's slacks set to zero and nothing else changed: the coaxial seam (five poses, `f64`) and the cone wedge **embed**; the half cone did not finish in 400 s. I did not re-run the other five exact. The class is real, but two of its eight members are not in it on today's main.
- **The `few_ulps` touch is itself a likely cause of refusals.** Main's `line_on_side` reads a line whose enclosure straddles the cell's side by a rounding as cutting the cell. Two pinned `Interval` refusals of valid bodies embed under the rule: the notched half donut `T − P` as built (EMBEDSMOOTH's traced tie), and the bar `T ∪ P` mirrored (`work/sectcone/the-bar-mirrored-on-the-donuts-meridian-plane-refuses-its-departure-at-every-eps.md`).

## The final state

**What it makes true.** One comparison, an enclosure against an exact side, three-valued, is the only way a chart reading meets a cell's side. A span along a line is one type with two enclosed ends and two readings, certain and possible; an extent and a copy are that type. The pairs of outward `f64` (`along`'s hull, `sheets`' copies, `Extent`, `Sheet::Copy`) go, so "flatten, then slack" has no spelling. `few_ulps`, `inward` and `chart_slack` leave these sites.

**What is conceded is no more than today.** Reading "holds" as equality leaves unread what lies between the true value and the side, at most the enclosure's own width:
- for a stored line of an `f64` body not moved by turns, nothing, where today it is eight ulps;
- for a joint, the range between the vertex's readings, which the joint concession already grants (`4ε` in metres, bound by the body's certificates);
- for a copy's end, the end's enclosure, where today it is `chart_slack` of a turn.
No concession is added, and the module doc's eight keep their names.

**What it leaves possible that should not be.** An `Interval` in this module means two things: an enclosure of one value (a stored line, a joint off the chart's singular set) and a hull of many (a posed line, which encloses an edge's lift over a span; a joint at a pole, whose azimuth is every value). "Holds is equality" is right only for the first. `vacuous` already reads a posed line by its far bound. My prototype first took a pole joint's hull as an extent end's enclosure and read a sphere lune as missing its own sheet: `a_revolved_ball_holds_only_after_it_splits` went red, rightly. Excluding joints at singular vertices fixed it. So the final state holds the two meanings as two types, and only the one-value type offers the equality reading (`[unrepresentable]`). Likely; the posed readings are the part I measured least.

**Thin cells become ordinary** (unsure that they always certify). A line an ulp certainly inside a cell is truly inside it, and the cell is cut or clipped there, leaving a rectangle an ulp wide. The canonical window's dyadic grid sits one ulp above the `f64` constants `π`, `π/2`, `π/4` that quarter-turn bodies store, so this is a common case. Such rectangles certified everywhere I measured.

**Reversal** is easy: the rule is one comparison and one span type, and a slack can be put back at one door.

**Worked example** (C1, `Interval`, the cell EMBEDSMOOTH's row traced). The torus cell is `u ∈ (1.5707948287667843, 1.5707963267948974)`, beside the vertex where the meridian `u = π/2` meets a parallel running `u ∈ [π/2, π]`. The meridian is held as `[…8957, …8974]`; the parallel's end there is enclosed from `…894` up.
- Today: the touch reads the cell outside the meridian. The reach takes the cell's side in by `few_ulps` to `…8946`, sees the end's outer bound `…894` below that, and reads the parallel into the cell. The cell is `Local` at every depth, and the body is `Uncertified { Departure }`.
- Under the rule: the end's enclosure holds the side `…8974`, so the parallel ends at the side and reaches nothing. The meridian's enclosure holds the side too, so the cell is outside it. Measured: `Embedded`.

## Measured

A prototype on main `71ff35a37` at the default ε, behind a run-time switch (`prototype.diff`, 280 lines, beside this report in my container; ask and I will send it). It deletes `few_ulps` at `corner_cut`, `line_on_side`, `vacuous`, the cell past a line and the zero-width guard, `inward` at `covered` and `meets`, and `chart_slack` at `sheets`, and reads by rules 1 to 4.

| Row | `f64` | `Interval` |
|---|---|---|
| Coaxial seam | embeds, five poses | passes as pinned |
| Bar on the meridian plane | embeds | stops at the first pin, which now embeds (`T ∪ P` mirrored) |
| Vertex on the box face | embeds | passes as pinned |
| Notched half donut | embeds | stops at the first pin, which now embeds (`T − P` as built) |
| Half cone through its axis | embeds, four poses | embeds, four poses |
| Cone wedge past a half turn, tee, cut rod | embed | not read apart: each row passes whole, at the scalars it runs |

- Times are within about 10 % of main's.
- `sweep`'s fast set: 2,952 of 2,952 pass.
- Not run: `topo`'s unit rows (which pin the slack), `editor-core`, `step-import`, ε 1e-6 and 1e-12. The bar's and the notched half donut's later ops and poses at `Interval`, after the pin that stops each row, are unread. That includes the mirrored notched half donut the lane saw run past ten minutes; its `f64` row passes.

## The alternatives, and why each lost

- **The reach reads the meet alone** (design K): one `f64` value at a corner. It contradicts the README's one-enclosure row, still needs a three-way reading at `Interval` where the meet has width, and says nothing to C2. It answers the instance, not the part of the code.
- **Keep the slack and name it a concession.** Coherent only if "Float rounding" changes to let a site hold a count of roundings. It also keeps the two `Interval` refusals above, which the slack causes.
- **A band verdict in metres** (`[verdicts]`: a coincidence is margined). A cell's side is the walk's own cut, not geometry, so its coincidence with a line is no fact of the body to decide at ε. And ε over the chart's speed is unbounded toward a pole, where it would concede a large part of a turn; PR 9030 found the same of `on_sphere`.
- **A cell's side names the line it was cut at, by key.** Stronger: the identity is made once, at the cut, and never re-read. But a cut that lands on a line by the grid (the coaxial seam's `u = π/4`) still needs a value comparison to make the identity, and that comparison is this rule. It can be layered on later; it does not replace the rule.
- **A window that does not overhang** (`[0, TAU]` at `f64`). `TAU` is `2.4e-16` under a turn, so real angles would have no value in it and the cells would not be a superset of the face. The overhang at the end is owed; the denormal at the start is not.

## Ratified text (§2)

Nothing ratified is contradicted. I would add one sentence to "Float rounding" (which the brief gives as Ev's answer on PR 8299; I did not re-check its provenance): an enclosure of one value met with an exact value is read three ways, and where it holds the value the two are the same. The `injective.rs` module doc is agent-written source text, not a ratified page; its entries for the sheet's overlap, the touch, the cover and the reach are rewritten. I found no stated reason in the tree for `full_turn`'s `0.0.next_down()`, and nothing I ran needs it.

## For the orchestrator

- **Unchecked:** the posed sphere readings under the rule; ε rows other than the default; the other crates' suites; decision counts (I traced which readings differ, not how many).
- **A stand-in in the prototype:** it finds an extent end's enclosure by matching bounds against lines and joints. The build owes `clearance::extent_of` and `face_extent` carrying the ends as enclosures.
- **Off the question:** `on_canonical_sheet` and the pole readers keep `chart_slack` and have the same shape (a box's hull met with a latitude). ONEROUND's P2 row holds it; the two-types point above bears on it.
- **Two pins to re-state** if this lands: the notched half donut's and the bar's `Interval` refusals, and the two tracker rows they cite.
- **Confidence:** the rule, likely. That C1 and C2 are one question, sure. The window's start at `0`, likely. That the two `Interval` refusals embed under the rule, sure (measured); that the slack's touch is their cause, likely (traced on the bar and the half cone, not on those two cells). Thin rectangles always certifying, unsure.
