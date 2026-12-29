# A loft that ends at a point — designer A, first report

## Recommendation

**A loft says how each of its two ends finishes: with a cap, as today, or with a *tip*, one
point past its end section, placed by slides in the first section's axes as a station is.**
The tip is not a section and not a profile. Every strut (a seam of the loft through one point
of every section) runs on to it. The wall formula on the design page covers it unchanged, and
the match (the loft's written rule for which points join) says nothing about it.

Reason: the body meant is the limit of the lofts whose end outline shrinks to that point; the
limit is the same under every match; so the one thing the document lacks is a place to say
"this end is a point", and that is the one thing added.

Confidence: **likely** on the shape (an end slot, placed by slides); **sure** that it belongs
to the loft and not to a new operation or a degenerate profile; **unsure** what the finish and
the embedding gate make of a tip (not run).

## Premise check

- Right that nothing writes a point today (`Node::Loft`: `first`, `then`, each a profile read).
- **The issue is evidence that a loft's *end* is a concept nothing represents.** Today it is
  implicitly "a cap on the last section". "Where does the point live" is the symptom; cap and
  tip are two values of the missing thing. (An end tangency would be a third; not designed.)
- **The row says the design page "leaves out" the tip; it is beside the rule, not against it.**
  "No section holds them all at one" is about an *outline* whose struts all sit at one of its
  vertices: one gap between struts must then carry the whole outline round, and nothing says
  which (`strut.rs` test `[[0,1,2]], [[0],[1],[2]]` → `WallsUndecided { one_point }`). A tip
  has no outline to carry, so no choice exists. (likely; read, not run)
- **The row treats a point between sections, and holes, as input errors. They are valid,
  pinched solids.** `crates/topo/README.md`: "one vertex shared by separate fans of faces is
  not representable. Two cells at one place are, and that is how a touch is kept." An
  hourglass is two solids touching at a point; a cone over a ring touches itself at its apex.

## What it means

"What a loft's wall is": the wall is `Σ L_k(v)·P_k(u)`, `P_k(u)` the point of section `k` that
the match puts at `u`. At a tip `P_k(u)` is the tip for every `u`. That is defined at every
v-degree, for lines, arcs and splines.

- **v-degree 1, an outline and a tip:** the cone over the outline, `(1 − v)·s + v·P`. A side
  gives a flat triangle, an arc a piece of an oblique cone, a spline a ruled patch with one
  collapsed row: the page's "wall that comes to a corner", for every wall of the loop at once.
  It is embedded for any simple outline and any tip off its plane (a homothety).
- **More sections, v-degree 1:** the slab beside the tip is that cone; the rest is today's.
- **v-degree ≥ 2:** the same formula. The tip is in general sharp (the walls leave it along a
  cone of directions); a smooth nose is an end condition, a separate feature. Today it refuses
  `CornerRimDegree`, *Not yet* under the wrapped-loft row, as any corner rim does.
- **Topology:** one vertex, no cap, no rim; `n` walls give V = n+1, E = 2n, F = n+1. A
  one-piece closed outline gives one wall whose seam ends at the tip, the revolve's convention
  (sweep README, Conventions). The tip is a chart singularity at a vertex, which `topo`
  requires and reads through `vertex_at_singular_point`.

## The design, as a final state

- **Document.** `Node::Loft` holds its two ends, each `Cap` or `Tip { place, id }` (today's
  means). `place` is slides only: station moves are about the first section's axes through its
  origin, so a spin moves no point and would be a number that says nothing ([unrepresentable],
  [intent.stored]). A slide is one type that a station's move and a tip both hold ([one-way]).
  The id is minted as a section's is. Each slide is a `Length` variable, so the tip moves by a
  value, a named parameter or a formula. No mate moves it, as none moves a section.
- **Match.** Type unchanged. `in_order` and `wrap` are rules over outlines; `struts` lists one
  end per outline section, as today. With one outline and a tip the match still says where the
  seams are, and `in_order` always builds. `wrap` keeps its meaning: a point faces every way,
  so the end slab is the hull of outline and tip.
- **Counting.** A tip counts toward the v-degree's bound. A loft needs one outline and two of
  outlines-plus-tips. Both ends may be tips (a bipyramid). No outline cannot be written:
  `first` stays required, and stays the loft's plane and coordinates.
- **Stacking.** A tip is held to the rule a section's plane is: decidedly forward of its
  neighbour's plane, by today's door (`loft/stacking.rs`). A tip in that plane refuses as a
  flat body does. No new rule.
- **Names.** The tip vertex is named by the tip's id. A wall's name already holds per section
  "a piece, or the point where the wall comes to one there"; at a tip, the tip's id. Changing
  cap to tip removes the cap, its rims and the end slab's walls; their names go, and a
  selection that held one is refused and offered what is there (names README, existing rule).
  Nothing carries a cap's selection to the tip: they are different things.
- **Outline ↔ point.** Two facts, two edits, which the tool may make as one: drop the end
  section; set the end to a tip. Nothing in the loft remembers the dropped profile.
- **Viewer.** At each end of the Loft tool's section list, "end at a point". It adds the tip
  one step along `z` past the end section (as the tool already writes stations), drawn as a
  point with the struts running to it; its slides are slot rows of the loft.
- **Python door.** The loft call takes the ends beside the sections; a tip is its slides.
- **Holes.** A section with holes beside a tip is valid input not built: `Refusal::Unbuilt`
  with a row ([loud-failure]), not an input error. Build it when someone needs it.

**Worked example.** Square 2 × 2 at z = 0, tip `slide z 3, slide x 0.5`. Today: unwritable; a
0.01 square at z = 3 gives 4 quads, a cap and 4 rims. Proposed: `end: Tip`, `in_order`,
v-degree 1 → 4 triangles, 4 struts, one vertex, the base cap; volume 4·3/3 = 4. Setting `x` to
5 keeps every name. Setting the end back to `Cap` with a new section mints new names there.

## Alternatives, and why each lost

1. **A section is an outline or a point** (the section's `profile` becomes a choice). One
   list, and the formula reads uniformly ([simple.uniform]). Lost because: a strut's `ends`
   would need an entry with one admissible value, or positions that skip; a point for `first`
   leaves later stations written in the axes of a thing with none; and one loft could then
   write an hourglass, two solids that touch, which two lofts with a tip each already say.
   **The defensible second**, coherent if `ends` list outlines only. Easy to reverse.
2. **The point is a pose the loft reads** (a datum's origin, a body's vertex), so a mate moves
   it. Lost: a loft's parts are placed by stations and the node "reads no frame" (`Node::Loft`
   doc, commit `5bae0fff20f`); a tip by pose beside outlines by station is two ways to place
   parts of one loft ([one-way]), and a free profile's space has no pose to read. If standing
   a loft's parts on datums is wanted, it is wanted for outlines too, and a tip would get it
   through the same type. I found no row asking for it.
3. **A degenerate profile** (a loop of no size). Lost: a `Profile` is 2-D shape
   (`[variables.kinds]`), and every other reader of profiles would have to refuse it
   ([unrepresentable]).
4. **A new operation** (a cone over a profile; an extrude with a far scale of zero). Lost: it
   is the loft's two-station degree-1 case, covers no tip after several sections or at a
   higher degree, and is a second way to make a body the loft makes ([one-way]).
5. **Leave it** (a tiny outline, or revolve a triangle). Coherent, but leaves a flat nobody
   meant and a size that means nothing in the document ([intent.stored]).

## Ratified text I would change

- `crates/sweep/README.md`: an added paragraph, "How a loft ends" (principle: an end is what
  its author says; a tip is the limit of a shrinking end section; the slot as today's means),
  and one sentence beside the ordering rule (a tip takes no part in the order). An addition,
  not a reversal. The ordering sentence came with `0fee77e3e7b`, a design-fork landing; I did
  not trace Ev's own words for it.
- `Node::Loft` and `LoftMatch` docs ("two or more section profiles"): re-worded with the code.
- `docs/DESIGN.md`: nothing. No two ratified texts conflict in spirit here.

## The question for Ev

One: *is a loft's point a property of its end (recommended), or a section that is a point
(alternative 1)?* Everything else follows either way and is the lanes' to do and log.

## For the orchestrator, off the design

- **Not run:** whether a loop all of whose walls collapse at one vertex, with no cap, passes
  the finish and the embedding gate. A probe needs the skin change itself, so I ran none.
  `work/embedgate/two-walls-of-a-loft-beside-a-walls-point-refuse-departure.md` (P1, open)
  says `clearance::embedded` refuses two spline walls beside a wall's point; every pair of a
  pyramid's walls is that case. List it as a blocker of the row's "done when".
- **The row's "To settle" list** calls the hourglass and holes refusals; see the premise check.
- **Possible defect, not filed, not verified in code:** a loft's flat walls seem to be stored
  as splines, not planes (sweep README: "no merge glues spline surfaces"; the embedgate row:
  "two spline walls on a straight strut are offered no plane"). That is why the gate
  struggles with a pyramid's triangles. It belongs with whoever owns `[surfaces]`.
- Assumed: the Python door's loft signature; that `SetLoftSections` is the edit door that
  would carry the ends.
