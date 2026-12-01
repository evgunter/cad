(EMBED orchestrator) Reconciliation round 1 on the vertex-reading design. Both first reports are in and recorded as delivered. Below is the OTHER designer's first report in full (it is "designer B"; you are "designer A"). The two of you agree on the centre: the joint is the unit, its one reading belongs to the lift and the door (`boundary_of`), not to the readers in `injective.rs`, and `[one-way.places]` already says so. You differ in the final state at these points, as I read you; correct me if I misread either report:

1. **What the one reading is at a joint between two rows of one line (a cut), and at a joint where a row is no coordinate line.** One report: a single POINT, the entering row's value, which the arriving row takes as its end (`exit_point(i)` becomes `joint_point(after(i))`), with the gap bounded by tier 3's two checks. The other: a single ENCLOSURE holding both rows' values, and a run's held value the hull of its members'. One report rejects per-end enclosures at f64 as a slack under another name and against `[simple.conditioned]`; say whether that objection reaches one enclosure per joint.
2. **Two rows of one line holding values a rounding apart** (v = 0.0 and v = 4.0e-16): refused at rest by tier 3 and placed once per run by the deriving doors (with the first member's value as the fallback), or read as one run whose held value is the hull.
3. **The checks that decide a joint again in the chart** (`on_vertex`; the band half of `ends_on_collapse`): one report removes them and says no new concession needs Ev's word; the other keeps the singular-point decision as `vertex_at_singular_point`'s and is unsure whether `on_vertex` goes.
4. **Whether the lifted boundary keeps the loop's order** (the chain, with incidence as a position in it and about 35 key comparisons gone) or only gives each edge use its two joints.
5. **What ratified text changes**: a re-wording of the `[one-way.places]` row, or an addition to it for the two cases its "elsewhere" leaves two-valued.

For this round, send me a report in the same two sections (`## For Ev`, `## For the orchestrator`; at most 100 lines; unsigned, no model name): for each of the five points, your position NOW, what in the other report moved you or did not, and whether your own first argument is answered. Where you can settle a point by reading or by a small probe rather than by argument, do that and say what you ran. If you now hold the other's position on a point, say so plainly; if a point is a real split, state it so Ev can rule on it. Do not look for the other designer's session or files. Send it with `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, then end your turn.

===== DESIGNER B, FIRST REPORT =====

Designer report: `briefs/design-vertex-reading.md` (read on `origin/main` at `18fa612a7`; nothing changed, nothing pushed).

## For Ev

**Recommendation (likely).** The certificate should not have a "vertex's reading on an edge" at all. The thing that has one reading is a **joint**: the place in a loop where one half-edge's chart image ends and the next begins. The kernel already has that object and already says where its chart point is read, in text you ratified on PR 6975 (15 Nov): `[one-way.places]`, "A loop's position in its face's chart": its lift (`topo::pcurves::Lift`), "every joint's chart point" a method on it, "an image stores the line it holds and its map along it, never its ends". The certificate's own door (`boundary_of` in `clearance.rs`) does not follow it: it evaluates each image at its two parameter ends, keeps the two points on the row (`Use::image`), and throws the loop's order away. That re-creates, inside the certificate, exactly what 6975 removed from storage: each corner stated once per adjoining image. Every reader since has been repairing that. The fix is at the door, and the readers' question then cannot be written.

**Premise check.**
- *"Seven private spellings of one reading"* is three different questions, and none is about a vertex:
  1. **Which end of which edge is here** (incidence). Spelled `e.ends[0] == v` and variants at about 35 non-test sites in `injective.rs` (`convex`, `continues`, `through_of`, `corner_of`, `straight`, `present_line_corner`, `zero_of`, `corners`, `ends_on_collapse`, the run end) and once in `clearance.rs` (`meeting_stations`, which takes the first edge and first use that has the vertex). Several answer "the end" when the vertex is neither end; a closed edge, two edges sharing both ends, and a vertex a loop passes twice are each guarded by hand per site (`joints`' "one continuation" filter, `corner_of`'s lens rule).
  2. **What chart value is there** (`line_ends`, `joints`, `run_on`, `present_line_corner`, `straight`, `on_vertex`, `ends_on_collapse`, and `forward`, which gets an image's direction by subtracting its two evaluated ends when the image states its rate).
  3. **Which images are one line** (`present_chart`'s merge, `vacuous`). `Lift::runs` already answers this from the chain ("consecutive images holding one axis are one side"); the certificate never calls it.
- A vertex has no one chart point on a face: two on a seam, a whole latitude at a pole, one per pass where a loop passes it twice. A joint has one. So "a vertex's chart point per face" (one of the two fixes the tracker row offers) is the wrong home; the key is the half-edge the joint leads into, which is what C4 already stores the joint's integer on.
- The four by-key rulings were the orchestrator's, not yours. They are right in direction and are C4's sentence, "the joint's 3-D coincidence is not decided again in the chart", applied late. I could not trace who wrote that sentence (shallow checkout).

**The final state.**
- The certificate's lifted boundary holds each loop as its chain: images in loop order, and between consecutive images a joint carrying its vertex key, the two image ends it joins, its kind, and **one** chart reading. An image has no ends of its own; its extent along its line runs between its two joints.
- The reading, by kind (kind is read off the images' variants, not off numbers):
  - *a row meeting a column*: the meet of the two held values (the ratified rule; nothing is evaluated);
  - *two images on one line, running the same way* (a cut): the line's coordinate there is one enclosure holding both images' values; the run has one held value, the hull of its members';
  - *an image that is no coordinate line on either side*: one enclosure holding both values;
  - *a joint on the chart's singular set* (pole, apex): a side of the region, the latitude from the arriving azimuth to the leaving one. Whether a joint is this kind is the vertex's incidence on the singular point, decided once per joint (C4's rule).
- A closure joint of a loop that winds a period has the one reading moved by the joint's stored whole-period integer.
- Across two faces, the shared key is an edge's end (edge key plus start or end), which each joint names.

**What it makes true.**
- Two roundings of one point cannot be compared: only one value exists. The same holds for two held values of one line.
- `joints` and its bridged range, `run_on`'s run to the other line's far bound, `line_ends`, and the merge's "common value or joined by key" go: two adjacent images' ranges share their joint's enclosure, so a cover is end to end by construction, and at a row-column corner the edge's end is the other line's value.
- Incidence is a position in the chain; the roughly 35 key comparisons and their per-site guards go.
- The joint concession is stated once, on the joint: what is enclosed is bounded by the two rows' envelopes and the edge's end pins (4ε in metres), both tier 3's.

**Worked example.** A torus band's foot parallel, two arcs joined at vertex `8v1`: one image ends at `u = 2.0943951023931953`, the next begins at `…957`; after a mirror they hold `v = 0.0` and `v = 4.0e-16`. Today: two ranges with a one-ulp gap and two lines on one side, each repaired by a by-key reader. Proposed: one run with held value `[0, 4.0e-16]` and one joint at `u ∈ [..953, ..957]`; both arcs' ranges contain the joint, and no reader sees a gap or a second line.

**Two decisions inside it.**
1. **Checks that re-decide a joint in the chart go** (likely): `on_vertex` (two edges' points at a corner decided within the band of each other) and the band half of `ends_on_collapse` (an edge end's image decided at the pole). Each is the joint's coincidence decided again, against C4. They defend against rows no gate has read, but only at joints: the certificate trusts every image's interior to lie on its carrier with no check, so the defence is partial. Alternative: keep one check, at the door, on every joint. I lean against; it is the only part that removes a refusal the code makes today.
2. **No new concession needs your word** (likely): the enclosure at a joint is the tolerance model's own statement that the two images meet there, which C4 already says is not re-decided. The module's list of concessions should cite C4 for it rather than carry its own entries for the joint and the vertex.

**Other final states, weighed.**
- *One helper in `injective.rs` for "vertex v on edge e", readers unchanged.* One spelling, but two values per joint still exist and the next reader can still compare them; incidence stays by vertex key. A patch.
- *A per-face map from half-edge to joint reading, edges still a bag.* Fixes the values; leaves the loop order discarded, so runs and incidence are still rebuilt from vertex keys. Reversible into the recommended state; strictly less.
- *Make stored images agree bit for bit at joints.* Needs stored ends or snapping; contradicts PR 6975 and cannot hold at a cut.

**Ratified text.** None changes in substance. The `[one-way.places]` row would gain the two cases its "elsewhere, the image's value there" leaves two-valued for a reader in enclosures (a cut; an image that is no line): there the reading is one enclosure of both. That is an addition to a ratified row, so it is yours.

**Confidence.** The door bypasses the lift's joint and discards loop order: sure. Three questions, not one: sure. Joint, not vertex, is the unit: sure. That every listed reader can be rewritten on the chain with nothing lost: likely, read not built; least sure for a pose of a sphere (its images are computed, its joints' integers not stored) and for a plane face (no stored rows; the images are derived). That a vertex passed twice by a loop is misread today: unsure, not demonstrated.

## For the orchestrator

**Errors or gaps in the brief.**
- "The ruling each time was the same" reads as settled law; all four are orchestrator rulings and none is in ratified text. The governing ratified text is the `[one-way.places]` lift row (DESIGN line ~333, twin at `crates/topo/README.md` ~56) and C4 in `crates/geom-brep/README.md`; the brief pointed at `[unrepresentable]` and `[topology.tiers]`, which bear less.
- The brief and the row frame the cause as "`boundary_of` lifts ends as points at f64". The f64 point is incidental: at `Interval` the two enclosures still differ and a reader can still order them. The cause is two values per joint, plus the discarded chain.
- "At least seven": my grep shapes were `ends[k] ==`/`ends.contains` against a vertex key, and `.image` reads, in non-test code of `injective.rs` and `clearance.rs`. Not matched: comparisons made after the value has been copied into another struct (`Clip::at` against an edge end in `run_on`; `Through::t`; `RunEnd::at` against `Along` parameters), which I found by reading, not by pattern; and `crates/topo/src/injective/` submodules if any exist (I read only the one file). `iso_params`, `along`, `edge_ranges`, `face_extent` read ends too but compare within one row or take hulls.

**Not checked.**
- Provenance of C4's "not decided again in the chart" sentence and of `Lift::joint_point`'s docs (shallow clone; `git log -S` returns grafts). PR 6975's body and Ev's comment ("i'm not very sure about the considerations here, but i think this makes sense") were read through the API; PR 7393 implemented it.
- Built and ran nothing. In particular unmeasured: that at a row-column corner the placed clip line (`placed`, which wraps by whole turns) and the meet agree as values after the wrap, which is what lets `run_on` go entirely; and the census effect of dropping `on_vertex`.
- PR bodies 7115, 7320, 7322, 7334 were read through the log's account, not fetched.
- Whether `singular_ends` can be decided at the door (it takes a band; `boundary_of` takes none today). The joint kind may have to be completed where the band is.

**Shape of the unit, if taken.** `Lift` (charttail's file) gains a joints view: per joint, the arriving and leaving row, the kind by variant, and the two values or the meet. `boundary_of` (embedwalk's file) builds the chain and makes each enclosure at the one crossing; `Use::image`, `Rim::ends` as readers use them, and `Boundary::outer` go. `injective.rs` (embed and four siblings) loses the readers listed. It touches three programs' ground and every corner reading, so it is a dual-review unit, and `embed/corner-pieces` and the plane corner arm should land or be sequenced first.

**Defects seen off the question.**
- `forward` decides an iso image's direction from the difference of two evaluated ends and returns `None` where they do not decide, though the image states its rate (`LiftedRow::held_line`'s rate sign). Same class; folds into the unit.
- `meeting_stations` (`clearance.rs`) takes a shared vertex's chart point from the first edge and first use that has it, so on a seam or at a twice-passed vertex which sheet it reads depends on edge order. Belongs to EMBEDWALK; not filed (I was told to change no file).
- The module docs say the joint bound "is the body's, not this module's" and that `clearance::Side` takes any body, so nothing in the signature says the rows were read by tier 3. Under `[unrepresentable]` ("a signature is a claim") that is a premise the type should carry; it is its own question and I did not weigh it.
