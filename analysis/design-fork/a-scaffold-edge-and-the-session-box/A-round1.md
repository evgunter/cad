## For Ev

**Recommendation (likely).** The first recommendation stands in its main part and changes in one.
It stands that the placeholder circle is retired and an edge with no locus of its own has no
carrier. It changes in what a join of two vertices is, because that is two things, not one. Two
vertices on one point key are one point by structure: joining them decides nothing and owes
nothing. Two vertices on two point keys are a coincidence, which the kernel decides by its margin
whether their coordinates differ by 0.99999 of the tolerance, by one ULP or by nothing; joining
them moves one vertex onto the other's point, and that move owes every edge ending at the moved
vertex a re-certification there. So the fusion door (`topo::fuse::fuse`) makes the move first, as
its own step with its own decision, and only then makes and kills a null joint, which always sits
on one point. I withdraw my first report's "equal coordinates read as structure": it would have
refused, or merged unasked, 192 joints that build today, and it is a practice you retired.

**What moved me.**
- 192 of 53,232 `fuse` joints are not the same bits, three of them on purpose (two operands' own
  vertices standing in band of each other). So "the pair is one point" is not a fact about the
  pipeline. It is a decision, made today by the circle's endpoint pins, in the band.
- The kill re-certifies the merged fan only because the killed edge carries a certified curve. Had
  `fuse` switched to today's carrier-less entry, as both first reports said, those merges would
  move edge ends by up to a tolerance with nothing asked. The debt is real; it hung on the
  placeholder by accident.
- A text I had not read: bit-identity coincidence checking is retired from production
  (`scripts/gates/bit-identity-consumer.sh`: "a coincidence is its margin's to decide (D10)", citing
  you on #53; DESIGN's roadmap row; `Body::certify_rebased_run`'s docs, on this very question). A
  null joint that asks "same bits?" is that retired check.

**What a join within the band is.**
- *Means*: the kernel reads two stored points as one vertex. One vertex and one stored point
  survive, so each edge that ended at the other vertex now ends up to a tolerance from where it
  was certified. It is a move, not a renaming.
- *Asks*: one decision on real geometry, the distance between the two stored points, in the band.
  Zero joins; definitely apart refuses, typed; undecided escalates. It replaces two pins read
  against a circle whose own end is measured 2e-16 m off the point it is "at".
- *Owes*: every edge ending at the moved vertex is certified again with its end at the survivor's
  point, every check; a refusal leaves the body untouched. `kev_describing` does this today for
  every `fuse` kill, so which bodies build does not change. (likely; re-measure the 0.99999 row,
  where the pin read and the distance read differ by rounding.)
- *The same thing as a join at one point?* Same bits on two keys: yes, a coincidence whose margin
  happens to be zero; your rule leaves no class between "one key" and "decided by margin". One
  key: no. That is structure, and it is the only thing a null joint is.

**The final state, by site.**
- *Null joint* (`mef`/`mekr` null forms, as `mev_null`): two vertices on one point key, refused
  typed otherwise; no tolerance, no carrier, nothing certified; its kill moves nothing. That last
  is an assumption in `kev`'s docs today and becomes what the mint checked.
- *`fuse`* (the Boolean's zips and partings, the split's pinch cones): on two keys, decide the
  coincidence and move one vertex onto the other's key, re-certifying; then the null joint.
- *Full revolve* (it copies the point): shares the key where it copies, which decides nothing.
- *Blend's lone trims*: no placeholder and no carrier-less state. The real closed trim circle is in
  hand at the mint (measured) and is stated there; the box is asked of it, rightly.
- *Chord sugar at one vertex, `step-import`'s 437 self-loops included*: carrier-less until described.
- *Box clause*: unchanged, no exception. Under PR 7140's condition: nothing newly refuses.

**What the measurement adds against the circle.** Its geometry is decided on: ten times a chart
image of it was certified on a real face and the kill decided a turn through it; about a thousand
times the walk failed on it and dropped that face's stored chart images. The box refusal is the
third harm from one cause; an exemption at the box leaves the other two.

**The other report.** I take: its corner argument (no circle of fixed size through a vertex at a
corner of the box stays inside); that the carrier-less entry be named for "no carrier", not "zero
length"; and that PR 7272's body ("no production construction certifies a helper, scaffold or
cutter edge past the box") is contradicted by this finding. I reject, in it as in mine: `fuse`
refusing any pair not on one key or of equal bits; and a carrier-less edge for the blend's trim.

**Text I would change now.** As before, and: the "bitwise coincident … never zips approximately"
sentences (`zip.rs`, `fuse.rs`, `certify.rs`) are replaced, not made true: they promise the retired
check. The true sentence: "decided coincident by its margin, and every edge the move touches
certified again".

**Confidence.** Retire the circle: sure. A within-band join is a move with a decision and a debt,
not a null joint: sure. The move as `fuse`'s first step, and no change in what builds: likely.

## For the orchestrator

- **Two spellings of the same decisions; I lean to Y.** (Y) `fuse` moves the dying vertex onto the
  survivor's key first (the distance decision, then `certify_rebased_run` over its fan), then
  `mef_null`/`mekr_null` on one key, then a kill that moves nothing. (X) the null joint spans two
  keys for an instant and the kill reads "do the two ends sit on one key" where `kev_merge_moves`
  reads "is the killed curve certified". Y keeps F9's "a zero-length edge at ONE point" true by
  the mint and the null doors free of a tolerance; X keeps today's order (fan re-certified after
  the `mef`). Unmeasured: whether that re-certification reads anything the `mef` changes.
- **What must not happen under either**: `fuse` on today's `NullScaffold` with the kill unchanged.
  `kev_merge_moves` is false there and the 192 merges go unasked.
- **A door that already moves vertices in band, unasked** (read, not run): `Body::share_point`
  rebinds vertices onto another key ("no coordinate is read or written"); `zip::share_points` says
  a class's points "may differ inside the band" and rests on "the zips' scaffolding certifies [the
  pairs] coincident before any rebind". With the circle gone that premise needs an owner, and the
  rebind owes what `fuse`'s move owes: one move door for both. Probe: count `share_point` rebinds
  whose points differ.
- **The ULP-apart pairs** (17 tests): a crossing point is computed twice somewhere, against
  `zip.rs`'s "computed once and inserted into both bodies". Harmless under this design, but the doc
  is false. For the slate that owns `topo/src/boolean`.
- **Site rows.** The ~1,077 `clear-walk-failed` outcomes drop rows the null-edge posture keeps
  (loop held open, the band kill mints it whole), so row and decision ledgers will move.
- **Rows that read a point on the circle** (M5) are about a whole-turn self-loop, not the
  placeholder; they state a real circle (`arc_of_circle` over a whole turn).
- **Not checked**: that nothing in `step-import` between phases A and C wants a self-loop's curve.
- **Corrections to my first report**: "equal coordinates read as structure" (withdrawn); "likely"
  that every production zip pair is exactly coincident (false for `fuse`).
