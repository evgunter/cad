<!-- DRAFT. Holes are marked TODO. Not posted. -->
**One question for Ev** (Q2 only if the 1e-12 trace says it is needed). This body replaces the one you saw before I took `[ev]` off. The rule has changed: the earlier text said that a value whose enclosure holds a number is read as equal to that number, and building it showed that to be false.

**Q1. When a value is known only to an interval, may a proof claim only what is true of every value in that interval?** The diff adds this as one section of `crates/geom-core/README.md`, "What an enclosure lets a reader claim", with today's means under it.
- **Yes:** I land the built form. TODO bodies.
- **No:** the eight-ulp allowances stay where PR 9030 had to keep them, recorded as an exception to your PR 8299 answer.

## The proposal

When the check that a face does not cross itself compares a stored edge with a rectangle it has cut, it may act on a verdict only if the verdict holds wherever in its rounding interval the edge really lies.

## The setting

- The *embedding certificate* (`topo::injective`) proves that a body's faces do not run through themselves or each other. It works in a face's *chart*, the plane of its parameters `(u, v)`; on a torus both are angles. It cuts the chart into rectangles, *cells*, whose sides are exact `f64` numbers, and proves each cell, or each pair of cells, clear.
- A stored edge often lies along a chart line, such as a circle `v = const` on a torus. Its place is known only as an *enclosure*: an interval certain to hold the true value, a few ulps wide.
- So a cell's side can fall inside an edge's enclosure. The edge is then certainly on neither side of it. Something must be said for that case.
- **Today** the certificate allows a fixed eight ulps there. Your answer on PR 8299 rules that out: "A rounding bound is not a value a site holds". PR 9030 removed the other allowances and had to keep these, because eight valid bodies refuse without them.

## The principle

- **"Float rounding"** (PR 8299): "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound." This says what may be concluded from that bound.
- **`[intrinsic.contingent]`**: nothing is decided on how arithmetic happened to round. Which side of a cut a value fell on, inside its own enclosure, is exactly that.
- Nothing ratified changes. It adds the one sentence those two leave unsaid.

## What follows from it

1. **An edge is on a cell's side only where no possible place of it lies inside the cell.** Otherwise it runs through the cell, somewhere in its enclosure.
2. **Two faces may meet wherever their shared edge may run**, up to the far end of its end's enclosure, and not only where it certainly runs. A cell there is told that the edge may be in it.

The second is needed because of the first. TODO sketch: the bar's corner.

## Why it is right

- It makes a false proof impossible at the source. The earlier rule let a cell claim "this edge is on my side" when that was true of one value in the enclosure, and the corner was then drawn in the wrong place.
- It needs no count of ulps, and no width test.
- An edge is named past its certain end only inside the corner's own enclosure, in a cell that lies to one side of the edge's line, and only where the edge is a whole line or circle, which carries on past any end. Outside those, a part refuses.

## A worked example

TODO the bar on a donut's meridian plane: 3π rounded once; the true line 0.2 ulp inside the cell; today's reading, the first rule's, this one's.

## What changes for bodies

TODO table from the lane's report, against main: at the default ε and 1e-6; at 1e-12.

## What stays as it is

- Two eight-ulp allowances of main's remain, each with a row: a line just past a cell's side is still read as touching it when a cell is read as empty (`the-vacuous-touch-keeps-few-ulps-past-a-cells-side`), and an edge that stops just short of a side still covers it (`the-covers-want-is-taken-few-ulps-in-at-each-end`). TODO priorities. They are exceptions to PR 8299 until those rows close.
- One meridian stored as two values; the whole-turn count: as before, filed.

## The alternatives

1. **Read a held value as equal** (this PR's earlier text). False for every value but one. It refused a wedge cut through a collar at every pose tried, and main refuses it too.
2. **Keep the allowance.** Reverses PR 8299, and TODO.
3. **Refuse wherever a side falls inside an enclosure.** Refuses the eight bodies.
4. **Move the cuts so that no side falls inside an enclosure.** The walk cannot always avoid it: a cut at one end of an enclosure leaves the enclosure in the other half.
5. **Name a shared edge only where it certainly runs.** The bar and TODO refuse: in the last sliver the faces do meet, and the cell was told they do not.

## How this was weighed

Designers A and B weighed it over TODO rounds and agree on the rule and on the means.
