**Two things to decide, both in `docs/DESIGN.md` `[one-way.places]`, the row "A loop's position in its face's chart". Two designers weighed it over three rounds and agree on both; they differ by one clause of wording.**

**1. A third case for a joint's chart point: a joint that walks a singular line of the chart holds that line.**

A loop vertex at a sphere's pole, a cone's apex, a spindle's apex or a collapsed side of a spline net is one point of the model and a whole line of the chart. The row gives a joint's chart point two cases: where a row meets a column, the meet of the lines they hold; elsewhere, the image's own value there. Where two meridians meet at a pole there is no row to meet, so each image's own end is read. The vertex is within tolerance of the pole, not on it, so that end is a hair off the pole's row, and a different hair for each image.

The loop walk already decides which line the chain runs along at such a joint (and, at a horn's cusp, which copy of the row), uses it, and stores only the joint's whole number of periods. So each reader rebuilds the line from rounded values:
- the mesh moves those points onto the nearest singular row (`trimmed::on_their_rows` in unit 6, PR 8613; the lane it retires did the same in its own words);
- the volume certificate's `props::quad_lane` infers a walk along a collapsed side from two columns in a row.

*Measured by unit 6's reviewers:* with the mesh's rule off, 336 thin-lemon meshes refuse; with only its nearest-copy choice off, 288 horn meshes refuse.

*Proposed:* the joint decision keeps which singular line it walks, as a label stored with the joint's element (none; a pole, an apex, or a sheet apex on the side decided; a collapsed side; two sides round a net's corner). The lift answers each end's corner there as the meet with that line, and the joint is a side of the loop along it. No image and no 3-D vertex moves. The mesh's and props' own rules go, and the singular lines' values get one home.

*Rejected:* keeping the mesh's rule and amending the clause to allow it (a second place, and every other reader of a corner still reads the image's end); stating that images end on the line (it stores an end, which this row forbids, and makes the image a different curve from its carrier).

**2. The label is stored, not decided again when the lift is read.**

Both designers read this as already settled by the row ("read from the stored rows or decided at a band, as the caller names") and by topo's README (`Lift::read` takes no band; "neither falls back to the other"). I am putting it to you anyway, for two reasons:
- those sentences were written in PR 6900 (merged 2026-11-13), which was not an `[ev]` PR and carries no comment of yours;
- it changes EMBED's parked half of the joint reading you approved on PR 7991. Its unmerged `Lift::joints` (branch `embed/joint-lift`) gives each joint one record (its point, both images' own values, what kind of joint it is) and decides again, at the reader's band, whether the joint is on the singular set. Under this answer that method keeps its record and loses its band: it reads the stored label. Both designers, reading it, found it already differs from the decision it repeats: it calls two kinds of joint singular that the walk decided as ordinary.

*The alternative:* store nothing new, and have `Lift::read` take a band and decide again. For it: no door has a label to carry. Against it: a read that can refuse; the joint's element stays stored while the line it walks does not, though they are one decision; and a reader's band need not be the one the body was built at.

**The wording.** The diff's sentence is "A joint that walks a singular line of the chart (two, round a net's corner) holds it, recorded with its element, and is a side of the loop along it: each image's corner there is on that line, at the image's own coordinate along it."
- Both designers wrote "each image ends on that line". I wrote "each image's corner there is on that line" so it cannot be read against the row's "never its ends". Say if you prefer theirs.
- Designer B would add "and the image's own value there stays readable beside that end"; designer A leaves that to the code's doc, since the row's last sentence already says what an image stores.

**Not yours:**
- Who builds it. It is filed as a unit on CHARTTAIL, whose ground the lift is, with EMBED's branch named as coupled work: `work/charttail/a-joint-on-the-singular-set-holds-the-line-it-walks.md`.
- Unit 6. It merges with the mesh's rule in place, pinned by rows, and `work/tesslane/a-singular-vertexs-chart-point-is-moved-by-the-mesh.md` waits on the unit above.

The evidence and the three rounds are in those two rows and in `work/tesslane/log.md` (the 2026-12-07 entry on the singular vertex); the rows and the log entry are in ROWSPR, merged, so the other tracks see them now. Nothing in this PR merges until you answer.
