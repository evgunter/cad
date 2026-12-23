<!-- DRAFT, 2026-12-23 15:20Z. Holes are marked TODO. Not posted. Terms checked against the lane's code at 7f6ae9ded1. -->
**One question for Ev.** This body replaces the one you saw before I took `[ev]` off. Its rule has changed. The earlier text said that a value whose interval holds a number is read as equal to that number. Building it showed that to be false: it is true of one value in the interval and of no other.

**Q1. When a value is known only to lie in an interval, may a proof claim only what is true of every value in that interval?** The diff adds this as one section of `crates/geom-core/README.md`, "What an enclosure lets a reader claim".
- **Yes:** I land the built form, which no longer needs the fixed allowance your PR 8299 answer rules out. TODO: bodies that move.
- **No:** the allowance stays, recorded as an exception to that answer.

## The setting

- The *embedding certificate* (`topo::injective`) proves that a body's faces do not run through themselves or each other. It works in a face's *chart*, the plane of its parameters `(u, v)`; on a torus both are angles. It cuts the chart into rectangles, *cells*, whose sides are exact `f64` numbers, and proves each pair of cells apart, or that they meet only where their faces share an edge or a vertex.
- A stored edge often lies along a chart line, such as a circle `v = const` on a torus. Its place is known only as an *enclosure*: an interval certain to hold the true value, usually a few *ulps* wide (an ulp is the gap between neighbouring `f64` numbers).
- So a cell's side can fall inside an edge's enclosure. Nobody then knows which side of the cell's side the edge is on, and the certificate still has to say something.
- **Today** it treats an edge within eight ulps of the side as being on it. Your answer on PR 8299 rules that out: "A rounding bound is not a value a site holds". PR 9030 removed the allowances of this kind that it could and kept these, because eight valid bodies refuse without them.

## The principle

- **"Float rounding"** (your PR 8299 answer): "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound." That says where the bound comes from. This says what may be concluded from it.
- **`[intrinsic.contingent]`**: nothing is decided on how arithmetic happened to round. Where in its own enclosure a value fell is exactly that.
- Nothing ratified changes. It adds the sentence those two leave unsaid.

## What follows from it

1. **An edge is on a cell's side only where no possible place of it lies inside the cell.** Otherwise it runs through the cell, somewhere in its enclosure. The certificate then cuts the cell at the near end of the enclosure, so that all but a sliver has the edge exactly on its side.
2. **In that sliver, the edge is the side facing away from the face.** The face may be anywhere in the sliver and is certain to fill none of it, which is true wherever the edge lies.
3. **Two faces may meet wherever their shared edge may run**, up to the far end of the enclosure of its end point, and not only where it certainly runs. A cell there is told that the edge may be in it.
4. **A cell that lies whole inside the enclosure of a vertex is read as at that vertex.** The certificate already concedes that two readings of one vertex lie within 4ε of each other, so nothing new is conceded.

Points 3 and 4 are needed because of the first two: once a sliver is no longer called empty, something true has to be said in it.

TODO sketch: the four cases, one cell each.

## Why it is right

- It makes a false proof impossible at the source. "This edge is on my side", said when it is true of one value in the enclosure, puts the face's corner in the wrong place; "this cell holds none of the face", said the same way, leaves a strip of the face unexamined.
- It needs no count of ulps, so nothing has to be re-derived when a formula above it changes.

## A worked example

TODO the bar on a donut's meridian plane: 3π rounded once; where the true line lies in its cell; today's reading, the first rule's, this one's.

## What changes for bodies

TODO table from the lane's report, against main, at the default ε, 1e-6 and 1e-12.

## What stays as it is

Three readers do not follow the rule yet. Each is marked *Not yet* in the section and has a row at P1:
- a line up to eight ulps past a cell's side is still taken as touching it when the cell is read as empty;
- an edge that stops up to eight ulps short of a cell's side still counts as covering it;
- on a sphere, a line read in a turned chart is still taken as past a cell where only part of it is.

The first two are what is left of the allowance, so they are exceptions to PR 8299 until those rows close.

## The alternatives

1. **Read a value as equal to any number its enclosure holds** (this PR's earlier text). It refused a wedge cut through a collar in every position tried, and the claim is false for every value but one.
2. **Keep the allowance.** It reverses PR 8299, and it makes the same false claim over a wider strip.
3. **Refuse wherever a cell's side falls inside an enclosure.** Sound, and the eight bodies refuse.
4. **Choose the cuts so that no side falls inside an enclosure.** It cannot always be done: a cut at one end of an enclosure leaves the enclosure inside the other half.
5. **Name a shared edge only where it certainly runs.** A bar on a donut refuses: in the last sliver the two faces may meet, and the certificate is told that they cannot.

## How this was weighed

Two designers weighed it over 28 rounds, since each build tested what they had agreed, and they agree on the rule and on its means. The row is in `docs/DESIGN-FORK-LOG.md`; TODO log link.
