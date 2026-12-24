**One question for Ev.** This body replaces the one you saw before I took `[ev]` off. Its rule has changed. The earlier text said that a value whose interval holds a number is read as equal to that number. Building it showed that to be false: it is true of one value in the interval and of no other.

**Q1. When a value is known only to lie in an interval, may a proof claim only what is true of every value in that interval?** The diff adds this as one section of `crates/geom-core/README.md`, "What an enclosure lets a reader claim".
- **Why:** claiming more is a false proof. The proof that a body does not run through itself does claim more today, through a fixed rounding allowance that your PR 8299 answer rules out.
- **Yes:** the text lands together with the built form, once that has had its code review. Four of the allowance's uses stay for now, each with a tracker row.
- **No:** the allowance stays, and I record it as an exception to your PR 8299 answer.

## The setting

- The *embedding certificate* (`topo::injective`) proves that a body's faces do not run through themselves or each other. It works in a face's *chart*, the plane of its parameters `(u, v)`; on a torus both are angles. It cuts the chart into rectangles, *cells*, whose sides are exact `f64` numbers. It proves of each pair of cells that they are apart, or that they meet only where their faces share an edge or a vertex.
- A stored edge often lies along a chart line, such as a circle `u = const` on a torus. Its place is known only as an *enclosure*: an interval certain to hold the true value, usually a few *ulps* wide (an ulp is the gap between neighbouring `f64` numbers).
- So a cell's side can fall inside an edge's enclosure. Nobody then knows which side of the cell's side the edge is on, and the certificate still has to say something.
- **Today** it treats an edge within eight ulps of a cell's side as being on it. Your PR 8299 answer rules that out: "A rounding bound is not a value a site holds". PR 9030 removed the allowances of this kind that it could and kept these, because eight valid bodies are refused without them.

## The principle

- **"Float rounding"** (your PR 8299 answer): "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound." That says where the bound comes from. This says what may be concluded from it.
- **`[intrinsic.contingent]`**: nothing is decided on how arithmetic happened to round. Where in its own enclosure a value fell is exactly that.
- Nothing ratified changes. It adds the sentence those two leave unsaid.

## What follows from it

![Sketch of the four cases below, one cell in each](https://raw.githubusercontent.com/evgunter/cad/6f08157396b460aa7d5b629569eda9f48e886472/corner-readings/corner-readings.png)

*A sketch, not to scale: a band is a few ulps wide, and a cell is usually far wider.*

1. **An edge is on a cell's side only where no possible place of it lies inside the cell.** The certificate therefore cuts a cell at the near end of the enclosure, so that all but a sliver has the edge on its side.
2. **In that sliver, the edge is the side facing away from the face.** The face may be anywhere in the sliver and is certain not to fill it. Both are true wherever the edge lies.
3. **Two faces may meet wherever their shared edge may run**, up to the far end of the enclosure of its end point, and not only where it certainly runs. A cell there is told that the edge may be in it.
4. **A cell that lies whole inside the enclosure of a vertex is read as at that vertex.** The certificate already concedes that two readings of one vertex lie within 4ε of each other, so nothing new is conceded.

Points 3 and 4 are needed because of the first two: once a sliver is no longer called empty, something true has to be said in it.

## Why it is right

- **It makes a false proof impossible at its source.** "This edge is on my side", said when it is true of one value in the enclosure, puts the corner of the face in the wrong place. "This cell holds none of the face", said the same way, leaves a strip of the face unexamined.
- **It needs no count of ulps**, so nothing has to be worked out again when a formula above it changes.

## A worked example

A donut joined with a bar, one of whose faces lies in a plane through the donut's axis. The donut's face and that face of the bar share an arc of a circle of the donut's tube, at `u = 2π`.

- 2π is not an `f64`. The true value lies between two neighbours, `a` and `b`, about a quarter of the way up. So the edge's enclosure is `[a, b]`, and the donut's last cell ends at `b`.
- **Today** the edge is within eight ulps of `b`, so it is read as being at `b`. The proof goes through, on a claim that is false: the edge is not at `b`.
- **If a cell may name a shared edge only where it certainly runs**, the body is refused. In the strip from `a` to `b` the edge certainly runs nowhere, so the two faces are not allowed to meet there, and they do.
- **Under this rule** the cell is cut at `a`. Left of `a`, the edge is on the cell's side wherever it truly is (point 1). The strip from `a` to `b` is a sliver (point 2), and it is told that the edge may be in it (point 3). The body is certified, on true claims.

## What changes for bodies

The built form was measured against the main of 23 December.

| Tolerance | Main refuses, though valid | Of these, now certified |
|---|---|---|
| default, 1e-6, on the bodies measured on 23 December | nothing that this rule changes | |
| 1e-6, 1e-9 and 1e-12, a rod lying across a plate, less that plate and an equal rod standing on it (two halves are left), at `Interval`; a test that main gained since | 1 of the 2 halves | 1 |
| 1e-12, 15 solids with a corner on a cell's side, each in 5 positions, at `Interval` | 23 of 75 | 23 |
| 1e-12, a cone joined with or cut by a box whose edge crosses the cone's tip, at `f64` | 30 of 30 | 26; the other 4 are mirrored, and are still refused |

No solid was found that main certifies and the built form refuses. The two long tests that check that no wrong body is certified pass at 1e-12. They ran again, and passed, with main of 23 December's evening merged in. The unit merges main once more before it lands, and its slow tests run whole on that code. A few others of the longest tests, none of them a check of that kind, were stopped for lack of memory or time and have given no answer.

## What stays as it is

Five readings do not follow the rule yet. Each is marked *Not yet* in the section and has a tracker row. The first three rows are P1:
- a line up to eight ulps past a cell's side is still taken as touching it, when the cell is read as holding none of the face;
- an edge that stops up to eight ulps short of a cell's side still counts as running the whole way along it;
- on a sphere, a line read in a turned chart is still taken as past a cell where only part of it is.

The other two are P2, because no false claim is known to follow from them:
- on a sphere, a piece of boundary that ends a few ulps to either side of a pole's latitude is still taken as ending at the pole, and pieces of one meridian a few ulps apart as one line. A *spindle*, the surface of an arc turned about its own chord, has the first of these at its two tips, for a piece that runs past one;
- where a side of a cell's piece of the face is a curve, and it stops a few ulps short of the end of its edge, it is still taken as reaching that end.

All but the third are what is left of the allowance, so they are exceptions to your PR 8299 answer until their rows close.

## The alternatives

1. **Read a value as equal to any number its enclosure holds** (this PR's earlier text). The claim is false for every value but one, and a wedge cut through a collar was refused in every position tried.
2. **Keep the allowance.** It reverses your PR 8299 answer, and it makes the same false claim over a wider strip.
3. **Refuse wherever a cell's side falls inside an enclosure.** This is sound, but it refuses the eight valid bodies above, which people would write naturally.
4. **Choose the cuts so that no side falls inside an enclosure.** It cannot always be done: a cut at one end of an enclosure leaves the enclosure inside the other part.
5. **Name a shared edge only where it certainly runs.** This refuses the donut and bar above.

## How this was weighed

Two designers weighed it over 28 rounds, because each build tested what they had agreed. They agree on the rule and on how it is met. The row is in `docs/DESIGN-FORK-LOG.md`, and the measurements and tracker state are in [`work/oneround/log.md`](https://github.com/evgunter/cad/blob/oneround/orchestrator/work/oneround/log.md).

https://claude.ai/code/session_01EdpJs4dRmhgaKbdqQzfNmw

---
_Generated by [Claude Code](https://claude.ai/code)_