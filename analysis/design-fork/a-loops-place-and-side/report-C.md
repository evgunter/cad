# Which side of its loops a face lies on, and where they run in its chart (designer C)

## Recommendation

**A face's side is its sense bit, read together with its loops' lift. Tier 3 holds the bit against the loops once, by the one rule for which way a loop turns. After that no reader asks the loops for a side again, except on a surface where a loop leaves two faces possible, and there it asks that same reading.** The lift is the position for every reader, those below `topo` included.

Terms. The *lift* is the chain of a loop's chart images, each moved by whole periods so that consecutive ones meet, with the integer number of periods the loop winds. A loop's *turn* is whether it runs counterclockwise or clockwise in the chart. The *side* is what `turn × sense` gives. The *rest* is a closed surface less what a loop bounds.

Four parts, one design:

1. **Position.** The lift's value (the edges with their placed images, spans and directions, and the integer winding) becomes a body-free type in `geom-brep`. `topo` keeps the two constructors (`Lift::read`, `Lift::decided`). The measures of curved faces, closed form and quadrature, take that type in place of bare `LoopEdge`s. They check that its joints close, and count no period.
2. **What a loop leaves open is a property of the chart.** `chart_region.rs` already has the enum, private: `LoopSides::{Inside, InsideAndRest}`. It becomes shared. For a face of a valid body only a chart closed in both channels (ring torus, a net closed both ways) is `InsideAndRest`; see "Semantics" for the sphere.
3. **The turn has one reading**: `[topology.operators]`' rule, whose curved reader is `spline_trim::chart_side`. It gains the torus. Check 6 asks it alone; the closed forms' and the lane's `material_sign` stop being readers of a side.
4. **The embedding walk's window reads no area.** On an `Inside` chart a loop that winds nothing bounds its face, so the window is the images' hull. On a torus it asks the turn (part 3); unread keeps the whole turn, as now.

Confidence: the principle and parts 1, 2 `sure`; part 3 `likely` (sphere agreement and cost not measured); part 4 `likely` (bodies not yet finished, below).

This needs Ev: it adds a rule to DESIGN and changes two ratified means (below).

## Corrections to the premise

- **The duplication is wider than the rows say.** Chart position is derived again in *three* families below `topo`, not two. The closed forms do it too: `props::curved::torus_chart` ("each loop is read on its lift: walked from its first rim"), `sheet_apex_jumps`, `sheet_tip_closure`, `ApexSide`, and `closure::closed_form_windings`. `ApexSide` reads a sheet loop both ways round an apex to find the turn there, which the lift's joint element already records. Moving only the rotational lane would leave these.
- **The rotational lane already gets lifted images.** `quad_lane::rotational_face` calls `pcurves::lifted_images`, then `loop_windings`, `loop_lifts` and `edge_branch` count the periods again over them.
  - **`edge_branch` cannot be non-zero on a certified row.** The certificate of a projected image refuses consecutive pieces whose branch centres are over a quarter turn apart (`pcurve_cache/projected.rs`, `SectorChannel::Branch`), so the image is continuous along its edge. (A spiric wall's level is linear in its parameter; I did not trace its azimuth.)
  - Measured: 0 in about 7,800 lane loops. Only hand-built rows in `swap_rows/framed.rs` reach the arm.
- **`walk_loop` is no longer tier 3's side reading for poles.** Those go through the point-in-face door. Its callers are import, and tier 3 for a spindle sheet's apex only (`one_region::sheet_apex_side`).
- **Row 2 is stale.** `bounded_side_loops` is now `is_bounded_side`. Since PR 11204 check 6 has *three* side readers tried in turn (closed form, lane, clear point), and refuses a side that it cannot read.
- **The row asks for the wrong thing.** It asks which *door* should serve both the gate and the window. The window does not need the question answered: tier 3 has.
- **A reader the brief does not list already has the right form.** `chart_region`'s `ScaledFace::build` orders a loop by the face's sense, and its doc says "the area checks the order and never chooses it" (PR 11121's work). I recommend its rule for everyone.

## Semantics: why the bit is enough

DESIGN fixes that a face's interior lies left of every half-edge seen along its outward normal, and that the bit signs the chart normal. So bit and lift together *are* the region. Whether the loops could contradict the bit depends on the chart:

| chart | loop that winds nothing, run against the bit | so on a valid body |
|---|---|---|
| cylinder, cone, net with an open channel | the region reaches the open end; not a face | inside |
| sphere, spindle sheet | the region holds a pole or apex that is no vertex of it; tier 3 refuses it | inside |
| ring torus, net closed both ways | the rest, as good a face (`geom-brep/README.md`, C12) | bit × turn says |

On a sphere, a pole in the face is a vertex of it, so the lift runs along the pole's latitude through the face's turn there and closes round the face's own region. A loop through both poles once closes under *either* bit, each time round the region that the bit names. So the lift has taken the bit already, and no second reading adds to it. `chart_region` calls the sphere `InsideAndRest`, which is only more cautious.

**Measured** (a clone in my directory; about 210 `sweep` test runs, repeated tests and bodies counted, not the whole suite). Of the faces of revolution on bodies that passed tier 3:

| window's area reading | faces |
|---|---|
| on the bounded side | about 16,200 (1,865 on tori) |
| the other side | 0 |
| undecided | 143 (cylinder, cone, sphere) |

Each undecided cylinder face gets a whole-turn window today although tier 3 has already settled its side.

## Why this is the right final state

- **Two readers cannot differ, because there is one question and one asker.** Tier 3 asks; the rest rely on its answer. `[one-way.places]`: "a fact is carried wherever its support is unchanged"; `[topology.tiers]`: "the side is settled, once for every reader".
- **It ends a fallback that DESIGN forbids.** `[one-way.readings]` allows stages that prove one rule, and forbids "a method that decides a different rule, reached because the first declined". Check 6's first two readers decide a mean width (area over perimeter) against the band, which `[tolerance.margins]` lists as *Not yet* right; the third decides whether a movement under ε could reverse the loop.
  - They differ in kind: a loop that crosses itself has an area sign, and passes the first, where the third says `NoOneRegion`.
- **The at-rest bound problem disappears.** Row 2's obstacles 1 to 4 all come from making the quadrature lane a side reader for the window. It is one for nobody.
- **An unlifted loop cannot be measured, by type.** Today a `LoopEdge` slice says nothing about branches, and `LoopEdge::lifted` is an optional part of the lift, filled on spindle faces alone.
- **It removes**: `loop_lifts`, `edge_branch`, `branch_turns`, the period counting in `loop_windings` and `torus_chart`, `ApexSide`'s two-way reading, `rotational_material_sign`, `area_sense` with its cut budget, `poles_held`'s area arm.

**Worked example.** A quarter-turn cylinder wall trimmed by a fitted spline.
- *Today:* check 6's closed form refuses the rim, the lane declines a fitted image, the clear point answers. The window tries its own area, which is not read for that image kind, and searches a full turn.
- *Proposed:* check 6 asks the clear point. The window sees a loop that winds nothing on an open chart, and takes the hull, a quarter turn.

**Worked example, torus.** A donut with a notch: four arcs that wind nothing, and the face is the rest. The turn is clockwise under the bit, so the window keeps whole turns, the area is the torus less the disc, and check 6 names it. One reading gives all three. Today `is_rest_of_torus` reads arcs only, so the same notch cut by an oblique plane passes tier 3 unnamed.

## Details that matter

- **Quadrature on the torus.** Given the turn, the count of whole tori is 0 or 1 by the reading, not every count the area's enclosure admits (`torus_face`). The cover census (a seam region claimed once) counts claims, not a side, and stays.
- **What the lane still checks.** Each joint of the lift closes in metres within its slack, and each edge's integrated turn agrees with its image's ends. A whole-turn disagreement becomes a refusal, not a correction.
- **Row 3 (spline flux lanes).** Same rule: a net's trims are `Inside` unless closed both ways, so `Winding` and `Turn` take their orientation from the bit on the lift. The row wants the lanes to ask `chart_side`; they need not, since it is what held the bit.
- **The mass doors.** `mass_properties` takes a finished body, so its own check of the bit (`SenseContradicted`) repeats tier 3's. Check 7 runs behind check 6. Doors that take a bare `Body` ask the one reading.
- **Bodies not finished.** Covers are asked mid-operation and inside tier 3. On a wrong-bit face an `Inside` window holds the disc and not the region the bit names. That body is refused whatever the window says: the clear-point reader calls no cover. Mid-operation, orientation is every operator's contract, but "a pole is a vertex" is tier 3's. So on a sphere or sheet the window should apply `Inside` only to finished operands, or be shown safe by a probe over the booleans' working copies. I did not run one.
- **Import** runs before any row exists. `import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave` already retires `walk_loop` in favour of the point-in-face doors. Leave it there. A body-free lift gives that row another entry (a loop's winding about the axis says which pole it holds), but the joint walk (`walk_cycle`) still takes facts from `Body`. `unsure`.

## Ratified text to change

- **`[one-way.places]`, new row**: "Which side of its loops a face lies on | its sense, held against the loops' turn once, at tier 3 | [topology.operators]". The lift's row keeps its rule and names the type's new home. The lift row followed PR 6851, which Ev approved in Ev's own words.
- **`[topology]`, orientation bullet**, principle first: "A face's sense and its loops' lift are its region. Tier 3 holds one against the other; past it, no reader derives a side from the loops. Where the surface is closed so that a loop leaves two faces, the loop's turn under the sense says which." Mark today's exceptions *Not yet*, with links to these rows.
- **`[topology.operators]`, "which way a loop turns"** (PR 10034, approved by Ev after a question): the rule stands. Its means gain "on any curved chart, a torus included, on the lift".
- **`geom-brep/README.md`, C12**, "checked against that side … by the measurement and by tier 3 alike": becomes tier 3 alone. I did not trace who approved this sentence.

## The alternatives, as final states

- **A. One side door in `props`, closed form then lane, read by check 6 and the window** (row 2's proposal). One answer, but still by two rules in turn, with quadrature and the at-rest bound inside a pruning step, and no answer on the torus, where the window needs one. Loses.
- **B. Hand the lift's decks to the rotational lane only** (row 1's question). Right but partial: the closed forms go on walking loops themselves, and a bare `LoopEdge` slice still type-checks.
- **C. The window asks the turn on every kind.** Coherent, and safe on unfinished bodies with no argument. It pays for a point search per cover, to learn what the bit says. This is the fallback if the working-copy probe finds a counterexample; it changes part 4 only.
- **D. Record the side on the face, or in tier 3's facts.** On an open chart it copies the bit. On a torus, keeping the *turn* as a fact is a fair cache if the search proves dear.
- **E. Drop the bit and derive the side from the loops.** Impossible: a whole sphere, a lune and every torus face have loops that say nothing.
- **F. Leave it, with agreement tests.** The readings agree wherever both answer in my sample, so no wrong answer is known. It keeps four side readers and three period counters in step by hand, and the needless full-turn windows.

Reversibility: part 4 is one function. Part 3 is easy to widen again. Part 1 is the large change, and the one with no reason to be undone.

## For the orchestrator

- **One question for Ev**: "May every reader past tier 3 take a face's side from its sense and its lift, and ask the loops only on a surface closed both ways?" Parts 1 to 3 are the means.
- **Order**: 2 and 4 are small and close row 2. 3 follows; measure the clear-point reader first against the closed form on *sphere* and *spindle* faces (the tracker records agreement on 5,821 cylinder and cone faces only) and for time on many-edged faces. 1 closes row 1.
- **Not checked**: cost; the `topo` unit tests (linking them ran out of memory); any face with a *winding* loop (none occurred in my sample); certified scalars beyond what `sweep` runs. Two `sweep` tests failed in my instrumented clone (`a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed` and `a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`, the latter as `SeamRegionCoverUnresolved` on a torus face); I did not check whether they also fail without my probe.
- **Defects off the question, not filed**: `is_bounded_side`'s doc gives as its example a cylinder wall on its loop's unbounded side, a state tier 3 refuses. A torus face outside its loops is named only when its edges are arcs (known, in `one_region.rs`'s docs).
