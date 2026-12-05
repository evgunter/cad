## For Ev

**Recommendation (likely).** Retire the placeholder circle. An edge that has no locus of its own
gets no carrier: it is the curve arena's carrier-less entry (`topo::CurveGeom::NullScaffold`, "no
carrier by type"), which the split and the Boolean already use for their null edges. Certification,
and with it the session box, is then asked only of edges that have a locus, with no exception and
no change to the box clause. The finding is not evidence about the box. It is evidence that one
concept, "an edge with no geometry", has two representations, and that one of them states a region
the edge does not occupy.

**Terms.**
- *Placeholder circle*: `EdgeCurveSpec::self_loop_circle_at(p)`, a unit circle through `p`, centre
  `p + x̂`, axis `ẑ`, certified like any edge.
- *Null joint*: a zero-length edge between two distinct vertices at one point, made only to be
  killed (`mef`/`mekr`, then `kev`), which merges the two vertices.
- *Null self-loop*: an edge from a vertex to itself whose curve is not stated yet.
- *Carrier-less entry*: `CurveGeom::NullScaffold`. Tier 2 refuses it at rest (`NullEdgeAtRest`), a
  reader wanting a curve must match on it, and it can take a first description later
  (`set_edge_curve`). Today only `mev_null` mints it.

**Premise check.**
- The circle serves three different things (sure): (1) null joints, in `topo::fuse::fuse` (the
  Boolean's zips and partings, the split's pinch cones) and the full revolve's seam zip, killed
  inside the operation that mints them; (2) null self-loops whose curve arrives later, in the
  blend's lone trims (`mef_trim`, `lone_host_trim`) and the section join's lone sites; (3) the
  public chord sugar (`Construct::mef_chord`, `mekr_chord`) at a one-vertex site.
- It never stands at rest. Tier 3 refuses any scaffold description at rest (`ScaffoldAtRest`), and
  no production site restates the circle as a chart image. (sure for the zips; likely for the
  blend, whose description pass I read but did not trace every lone trim into.)
- Nothing wants its geometry. Four readers exist only to recognise it and set it aside
  (`chord_join::lone_site_placeholder`, `containment`'s loop walk, `fate::along_spec`,
  `chord_join::closed_edge_spec`), and their docs say "nothing in the edge tells that placeholder
  from an honest whole-turn scaffold": they go by its shape. (sure)
- Certifying it establishes less than its docs say. `certify.rs`, `zip.rs` and `fuse.rs` say the
  endpoint pins "require the pair bitwise coincident". The pins are band reads (`check_residual`
  passes on Zero in band), so a pair within ε passes. What guards the merge is the kill's own
  re-certification of the merged fan (`kev_describing(he, &[], tol)`). (sure by reading; not run.)
- The refused slab is wider than stated. The circle spans `x ∈ [p.x, p.x + 2]` and
  `y ∈ [p.y − 1, p.y + 1]`: a joint vertex within 2 m of the +x face or within 1 m of either y
  face refuses; nothing refuses near −x or ±z. (sure, from the constructor.)
- The box clause did its job. It reads "the region a piece of geometry occupies", and the unit asks
  it of the carrier over its span, which is right wherever the carrier is the edge's locus. Here
  the edge occupies the point `p` and its carrier says a circle 2 m across. (sure)

**The answers, each as a final state.**

*A. No carrier for an edge with no locus (recommended).*
- A null joint and a null self-loop are the carrier-less entry; `mef` and `mekr` get the null form
  `mev` already has. A null joint asks the one thing it means, that its two vertices hold the same
  point exactly (one point key, or equal coordinates read as structure, not through the band), and
  killing it moves nothing, as the kill of a null edge already does.
- `self_loop_circle_at` and the four guessing readers go. An honest whole-turn circle (a revolved
  rim) is then the only whole-turn scaffold there is, and is read as what it is.
- The side record (`NullEdge { below_end, above_end }`) stays on the null edges the split and the
  Boolean declare sides for; a joint and a self-loop carry none.
- The blend's lone trim states its real closed trim circle at the mint (it holds that circle then,
  as the two-foot case beside it does), or stays carrier-less until its description pass.
- Nothing is decided on a region no body occupies: no pins, residuals or winding on a made-up circle.
- A user sees: a revolve, Boolean or blend with a vertex at the box face builds, as on main, and no
  refusal names an edge they never made. Through the chord sugar at a one-vertex site they get an
  edge with no curve, refused at rest by name until they describe it. Today they get a unit circle
  laid along the world x axis, which splits into a real vertex at `p + 2x̂`. (The sugar already
  refuses a chord between two distinct coincident vertices as having no length.)
- Your condition on PR 7140: no class of valid bodies newly refuses, so nothing to report under it.
- Still possible: a transient edge with no curve inside an operation, fenced by tier 2. Reversible:
  the constructor could come back, and the conflict with the box with it.

*B. Keep the circle, exempt it from the box.* The exemption needs a mark and the edge has none.
Exempting every scaffold description un-asks real transient edges (`line_between`'s chords), the
edges the unit's far-body refusals came through. A mark is the missing concept added as a flag on
a certified curve, with the false region left for every other reader; the carrier-less entry's own
note rules that out ("a distinct scaffolding representation, not a relaxed certification").

*C. Keep the circle, make it fit* (smaller, or aimed into the box). The region is still made up:
any radius `r` refuses within `2r` of a face unless its direction is picked by reading where `p` is.

*D. Leave it as the unit built it*, reporting the class under PR 7140's condition. Valid in-box
bodies refuse; not symmetrically (a rim at x = +1000 refuses, its mirror image at x = −1000
builds); and the message says an edge reaches 2 m past the box when the body does not. Not this.

*E. Take the ask back out of certification* (change the PR 7140 clause). The finding is no evidence
against the clause: the ask is right of every edge whose carrier is its locus, and the one refusal
that is wrong is of an edge whose carrier is not.

**Worked example.** A full revolve makes a cone with rim vertex (1000, 0, 0). Closing the seam
joins the copied rim vertex to the original; both hold (1000, 0, 0).
- Today: the joint is certified on a circle centred (1001, 0, 0) reaching x = 1002; the box reads
  the circle and refuses 2 m past. The next call would have killed the edge.
- Under A: the joint has no carrier. Its mint asks that the two vertices hold one point, the kill
  merges them, and the rim and the meridians ending there keep the certificates they had, each
  already asked by the box at its own mint.

**Text I would change.**
- The "Scaffolding convention" paragraph on `self_loop_circle_at`: retired. Agent-written in the
  commit that built the certified arenas (`8a0c560f19`, 2026-07-18); I found no ruling of yours
  behind it. Its "honest data" is honest about the circle, not about the edge.
- `topo/src/null.rs`, the null-edge representation (labelled "ratified shape", fork F9, commit
  `595e7fc74b`, 2026-07-20; I did not find the exchange): widened from the split's and the
  Boolean's null edges to every edge with no locus, the side record optional. Its own sentence,
  "zero length is representable only by type", is what the circle, two days older, contradicts.
- The "bitwise coincident" claims (`zip.rs`, `fuse.rs`, `certify.rs`) become true, of the joint's ask.
- The session box clause (PR 7140, approved by you): unchanged.

**Confidence.** A over the others: likely. The circle never rests and nothing wants its geometry:
sure. Every production zip pair is exactly coincident, so the joint's exact ask refuses nothing
that builds today: likely (docs, and the revolve copies the point; not measured). The blend can
state its real circle at the mint: likely, not traced.

## For the orchestrator

**Errors in the brief.**
- `euler.rs`'s `mev` sites naming the circle are all inside `mod tests`. Production mints in all:
  `sweep/src/revolve/full.rs` (three, all null joints), `sweep/src/blend/surgery.rs` (two lone
  trims), `topo/src/fuse.rs` (one), `NewCurve::spec`'s `Chord` arm at a one-vertex site.
- The slab is +x within 2 m and ±y within 1 m, not +x alone; a row pinning it should cover a y face.

**What I assumed or could not check** (read only; nothing run).
- That every `fuse` and revolve-zip pair is exactly coincident (`fuse.rs`: "on one point key"; the
  revolve hands `near: q, far: q`). Measure before building A: log any joint mint whose two points
  differ in a bit. A pair only within ε is no null joint but a merge moving a vertex within band
  (`kev_describing`'s case), and would need its own answer.
- What the pcurve site mint does today with the circle's halves on a real face (the witness's cone
  wall). `staleness_posture` says `mef` mints its halves' rows "when the site mint selects it"; if
  it does, a chart image of a circle not on the surface is derived and decided on. Not traced. Under
  A the null-edge posture applies (loop held open, the band kill mints it whole): `kev_describing`.
- Whether exact equality of two points is spelled on every scalar lane (`is_exact_zero` exists);
  and F9's provenance beyond the file's own label.
- Rows reaching the circle through the sugar are uncounted; 23 files name the constructor.
  `split::tests::split_self_loop_edge` is the one row I found that wants its geometry (a split at π).

**Shape of A, for whoever cuts it.**
- One door for the joint. `topo::fuse::fuse` serves the Boolean and the split; `revolve/full.rs`
  spells `mekr`/`mef` + `kev_describing` by hand three times, `fuse` being `pub(crate)`.
- A vertex-merge primitive with no edge at all (`mef`+`kev` and `mekr`+`kev` are each Euler-valid
  as one step) removes the transient edge but duplicates four operators' surgery; the null forms
  reuse what `mev_null` and the null-kill gates already decide. Lean: null forms behind `fuse`.
- The sugar at a one-vertex site: mint the null self-loop (lean), or refuse as for two coincident
  vertices. On a joint or a self-loop the side record is absent by type, not a dummy.

**Sequencing, apart from the ranking.** PR 7272 cannot go green on its merge of main without B, C
or D in the tree, and I recommend none as a final state. A is a unit of its own, under the ask or
landing with it: topo's Euler doors, `fuse`, sweep's revolve and blend, the section join's lone
sites and their readers, the sugar's rows. If the ask must land first, the interim that tells no
lie is D (the row pinned to the refusal, the class reported to Ev), not an exemption in `run_checks`.

**Off the question** (both removed by A; topo's slate otherwise).
- The "bitwise coincident" docs against a band-read pin: by reading, a pair ε apart zips today.
- `mef_chord`/`mekr_chord` at a one-vertex site lay geometry along the world axes, so the result is
  not carried by an isometry of the input.
