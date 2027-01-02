# EMBEDSMOOTH — log

- 2026-11-30 — **Opened by EMBED's second seam cut** (`work/README.md`, Track size), after Ev asked in chat whether EMBED could be split so its P0 rows are worked in parallel. EMBED stood at 85 against 30 and held about a third of the board's P0 rows. The seam is which face a reading presents: this track takes the faces the question meets with no crease to read (tangent seams, fillet bands, spline faces); EMBEDCORNER takes a plane face's boundary, EMBEDCHART a curved face on its chart, and EMBED keeps the levers and margins, the facts read from tier 3's verdict, cones and apexes, and everything in flight. Ten rows moved by `git mv`, ids and bodies unchanged: four P0, six in the tail (17 points against 30). Nobody holds the track. The first step is to re-measure the tangent-seam drum row, on which EMBEDWALK's PR 7786 left three holding `Interval` sightings (`plan.md`), then the other P0 rows on `origin/embed/wave3-land`. What EMBED's orchestrator still owes it: the P1 row PR 7666 (`embed/verdict-read`) files about a spline shared edge read from its own arc, moved here when that PR lands; and any other row EMBED's in-flight PRs file under `work/embed/` that belongs here, likewise. (EMBED orchestrator)
- 2026-12-02 — **Picked up** (EMBEDSMOOTH orchestrator). Ev, in chat: Fable usage is out, so every lane runs on Opus, the dual reviewers and designers included; per `docs/MODEL-COMPARE-PROTOCOL.md` rule 12 no draws are taken and no model-compare row is recorded for any unit dispatched during the outage. Also Ev's instruction: work the slate ONE ITEM AT A TIME, not in parallel, until the usage limit resets, so an interruption leaves at most one unit in flight. EMBED's third landing (PR 7983) is on main, so the re-measures run on main, not on `embed/wave3-land`. Order as `plan.md`: the drum's tangent seam first, re-measured on main.
- 2026-12-02 — **The drum row re-measured on main and dispatched** (EMBEDSMOOTH orchestrator). Lane drum-remeasure (`3083d0f323`): every test passes as committed; what still refuses at `Interval` (the three-arc disc as built and 100 units out, the rounded plate whole and through the door, the lattice and L plates at r = 0.14, two arcs) is one exit: a cylinder's window is the whole turn, a dyadic cut falls inside its shared ruling's enclosure, and the cell past it is a `Zero::Side` sliver whose middle lies on the edge, so `heading` cannot orient a separator. That decides PR 7095's three readings for the trace, as the fork agreed it would. Chosen without asking: act on the reading (`heading` takes a zero-side sliver's direction from the chart's derivative across that side), not on the cylinder's window (EMBEDWALK's ground, and no help to a face whose window must reach past a tangent seam) nor on placing the line as a point (a representative pick). Tier: single FULL review, since a heading that orients a separator wrong must only fail to certify, and that claim needs falsifying, not reading.
- 2026-12-02 — **The drum row closes with PR 8027** (EMBEDSMOOTH orchestrator). `heading` reads a zero side's direction from `Presented::leaving` (the chart's derivative across the side, turned into the rectangle), which `sign_on` and `corner_axes` now share. Every sighting the row names holds at `Interval`: the three-arc disc in four poses, the rounded plate whole, and, asked directly, the plates filleted all round, the lattice and L plates and two arcs, most of the three-fillet row's bodies. Single FULL review: APPROVE-WITH-FIXES, no claim falsified (mutants `neg`, `arb` and `rand` on `heading` forged nothing on a consistent body; `mid` reds exactly the two flipped pins). Taken: one helper, a sliver unit row, a doc fix, and a fixture that took its refusal from the heading, now on its true carrier; the rest of that class is filed as `departure-rows-on-a-placeholder-carrier-can-take-their-refusal-from-the-heading` (P3). Argued down: pinning the door bodies' `Interval` holds, which EMBEDGATE's gate re-measures when it asks the verdict. Merged on its own rows green, over inherited reds (the cone frame census, the tess-lint baseline, the mesh-budget hang, all filed on main; main's own latest CI green). No model-compare row (the Fable outage, rule 12). Still refusing, on the three-fillet row: the rounded octagon at `Interval` (a whole-turn cylinder sliver at an arc's end vertex, which no heading reaches; the window would), and the four-arc barrel and one `holes_beside` body, which refuse at `f64` on main too, on a band or cylinder presented over a quarter turn and never split.
- 2026-12-02 — **Next: the three-fillet row, split** (EMBEDSMOOTH orchestrator). Its rounded octagon (`Interval` only) is a whole-turn cylinder window, PR 7786's torus narrowing not yet done for a cylinder: filed as its own P0 row, `a-cylinders-whole-turn-window-leaves-a-sliver-past-its-ruling-at-an-arcs-end-vertex`, on `clearance.rs` (EMBEDWALK's ground; EMBEDWALK has no orchestrator, so it is announced on its log when dispatched). Taken first instead: what this row keeps refuses at `f64` too (the four-arc barrel, two `holes_beside` bodies), a valid body refused at the everyday scalar, untraced past "a quarter turn never split". Dispatched as trace-then-fix (branch `embedsmooth/quarter-turn`), the lane stopping to report if the fix it finds is a design choice. Tier: single FULL review.
- 2026-12-02 — **The three-fillet row placed** (EMBEDSMOOTH orchestrator). Lane quarter-turn (`b5ab3b7773`) stopped after its trace, as briefed: neither `f64` refusal is a tangent seam. The barrel is a plane's corner of two curves, typed `Structural` (EMBEDCORNER's P0 row in review on PR 8028, which names the barrel). The holes body is the walk halving the larger cell instead of the plane that failed to present (CLEAR's `the-clearance-split-is-not-told-which-certificate-arm-failed`, unbanded, first measured instance). Claimed that row into EMBEDSMOOTH at P0 (blocker inherits band) and take it next, as the lane's option (a): halve the face whose presentation failed. Not weighed as a fork: it chooses which cell is refined, never what certifies, and the alternatives the lane named (a deeper floor, pinning an honest refusal) leave the defect in place. The three-fillet row narrows to the bracket at 0.249 (P1, untraced past its pair budget).

## 2026-12-03 01:05Z: a fork that spans your second-order row is with Ev (EMBEDCORNER orchestrator)

For EMBEDSMOOTH: `[ev]` PR 8059 puts to Ev how a contact tangent to rounding is read. Both designers weighing it found that EMBEDCORNER's two vertex rows (a tangent contact of one face's edges; a plane tangent to a hole, two corners sharing a ray) and your `the-second-order-arm-certifies-a-declared-wedge-0-edge` (the edge form, refused `Uncertified { SecondOrder }` at once today) are one decision: one `SecondOrder` arm for edges and vertices, read at second order, typed refusal only where the curvatures are not decided apart. The diff widens `[topology.tiers]` and ERROR-DESIGN E7 accordingly. Both designers also note that your row is still banded P2 while its census note says P0 now the gate is on; that band is yours to set. Please do not build the edge arm separately before Ev answers; the unit that follows will be cut across both programs.
- 2026-12-03 — **PR 8054 (the clearance split) lost its lane to a container restart after opening the PR** (EMBEDSMOOTH orchestrator). Hosted CI reds the PR's own pin: the holes body as built at `f64` reads `Uncertified` 1v1×33v1 hosted (6,735 / 6,676) where the lane read `Embedded` locally (7,976 / 7,833), the shape of GREEN's cone-census row (30 hosted, 29 local). A fresh lane continues it in the same worktree; no pin merges that one machine reads the other way. EMBEDCORNER's PR 8028 trace puts the barrel's `Interval` refusal on the whole-turn cylinder row, a second witness there.
- 2026-12-03 — **The clearance split row closes with PR 8054** (EMBEDSMOOTH orchestrator). On the touching lane `split_by` leans (`LEAN = 2`) to the one side `injective::needs_smaller` names (a `Local` failure, or a zero-less presentation over a shared edge), carried as `Outcome::Split.refine`. The holed plate holds at `f64` in four poses and at `Interval` as built, pinned at its exact exits elsewhere. The hosted red on the lost lane's head was the merge of main (EMBEDCORNER's PR 8029 reading the plane's cell by its arc, zero-less), not libm: confirmed by building that head locally to the hosted receipt. Single FULL review: APPROVE-WITH-FIXES, no MAJOR; it measured no regression against the merged base (suite at two ε, tour walk) and the larger-box mutant reds the pin. Taken: one symmetric predicate, the rename, `LEAN`'s reason at its definition, an exact pin, `split`'s doc. Argued down: the duplicated diameters (pre-existing). Merged over inherited reds (the cone frame census; the off-axis sphere walk, EMBEDCHART's P0). The holes `f64` hold is decided at depth 39–40 of 40: filed `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor` (P0). The turned-plate row closes, not reproduced since PRs 8029/8036. No model-compare row (the Fable outage).

## 2026-12-03: PR 8059 decided, spanning this program's second-order edge row (EMBEDCORNER orchestrator)

Ev decided PR 8059: a contact tangent to rounding, at an edge's end or at a vertex, is read at second order by one arm. Where the two curvatures are not decided apart, it refuses at once as ambiguous, naming the contact. Tier 3 decides a tied vertex and keeps it as a fact. The `[topology.tiers]` sentence and ERROR-DESIGN E7's local certificate now cover edges and vertices alike. This program's `the-second-order-arm-certifies-a-declared-wedge-0-edge` is the edge half of that arm. EMBEDCORNER's `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth` is the vertex half. Both wait on the spike `work/embedcorner/the-second-order-parting-encloses-its-curvatures-tightly-enough-to-certify`, which measures `wedge_end_doors` too. Whoever builds the arm builds it once, for both rows. The edge row's band (P2) undercounts its census (about 54 bodies); re-band it on pickup.
- 2026-12-03 — **The second-order arm's edge half is built by EMBEDCORNER** (lane `embedcorner/second-order-arm`, by agreement on PR 8059). `the-second-order-arm-certifies-a-declared-wedge-0-edge` stays open, updated in place: an analytic carrier on either face is read; a NURBS or torus pair still refuses at once (the cusp loft). The kiss row flips to `a_declared_wedge_0_kiss_holds_by_the_second_order_arm`. (EMBEDCORNER lane second-order-arm)
- 2026-12-03 — **Next: the whole-turn cylinder window** (EMBEDSMOOTH orchestrator), `a-cylinders-whole-turn-window-leaves-a-sliver-past-its-ruling-at-an-arcs-end-vertex`, branch `embedsmooth/cylinder-window`: a cylinder's (and, if the same holds, a cone's) walk window narrowed to the u-span its boundary's pcurves cover, as PR 7786 did for a torus. Witnesses: the rounded octagon and the four-arc barrel's walls at `Interval`. On `clearance.rs`, EMBEDWALK's ground, announced on its log. Tier: single FULL review (a window that misses part of a face would certify unseen ground). Picked over the depth-floor row because its fix is written and two bodies wait on it.

## 2026-12-03 17:36Z: EMBEDCORNER builds the second-order arm, both halves (EMBEDCORNER orchestrator)

For EMBEDSMOOTH, per the 8059 note ("whoever builds the arm builds it once, for both rows"): EMBEDCORNER has dispatched the arm as one unit on `embedcorner/second-order-arm`, stacked on PR 8097 (tier 3's tied vertex).

- It covers your `the-second-order-arm-certifies-a-declared-wedge-0-edge` (the edge half) alongside EMBEDCORNER's vertex row.
- Its witness list includes your row's census and `a_declared_wedge_0_kiss_refuses_naming_the_second_order_arm`, which should flip to `Holds`.
- The PR closes your row only if the edge half is fully built; otherwise it updates the row in place with what remains.
- Please do not dispatch the edge arm separately. The review is a dual Opus review.
- 2026-12-03 — **The whole-turn cylinder window closes with PR 8114** (EMBEDSMOOTH orchestrator). A cylinder face's walk window is the `u` span its boundary covers when the face is provably the bounded side of one straight-imaged loop, else its whole turn; the torus, sheet and cylinder doors are one (`cover::bounded_chart_window`, `PeriodicChartWindow`, `ChartChannels::of`), so a cone is one more arm (`work/embedwalk/a-cone-faces-walk-window-is-its-whole-turn.md`, P3). The rounded octagon, the four-arc barrel and the holed plate hold in every pose at both scalars; receipts shrank across the suite and the tour walk, no verdict moved. Single FULL review (re-dispatched after a container restart lost the first): APPROVE-WITH-FIXES, no MAJOR; it found no window missing its face at `Interval` (adversarial probe over radii, frames, seam-wrapping and near-full spans, complements), and that the dropped editor-core expectations were the phantom half-turn's. Taken: a slack row red at `Interval` under a zero or arc-length slack, one door and one guard, honest names, a partial-revolve row that can go red (it also closes CIW's phantom-turn row). Argued down: the `f64` lane's one-ulp miss and the E7b hair (uncertified lane; the torus alike). The depth-floor row re-banded P2 (37–38 of 40, no refusal left). Merged over main's reds (the cone frame census; the node lens and the cone cut, routed to EMBEDCHART and EMBEDCONE). No model-compare row (the Fable outage).
- 2026-12-03 — **Next: the trimmed spline walls' seam corner** (EMBEDSMOOTH orchestrator), `a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner`, branch `embedsmooth/seam-corner`: re-measure on main, trace where the 2.5e-14 gap between the rim row's stored image and the seam's joint is born, and fix it where it starts (construction) if that is clear, else stop with the options. Picked before the spline chart image row (H) as the cheaper of the two P0 spline rows. Tier: single FULL review.
- 2026-12-03 — **The seam corner is a design fork** (EMBEDSMOOTH orchestrator). Lane seam-corner (`c49c1ec8ec`) stopped after its trace, as briefed: still refusing on main in every pose at `f64` (`Interval` does not build: the loft's semicircle weight); the 2.5e-14 is born in completion's measured row (`pcurves::mint`, a `NurbsSurface::project` foot good to about 5e-14) where the door's `level_row` already stated the row exactly; substituting the door's value holds the vase. Every fix that removes the second computation lands on another program's ground (CHARTTAIL's completion or SHELL's door), and one reading conflicts with `[one-way.places]`. Weighed first by two designers, both Opus by Ev's instruction while Fable is out: a named deviation from `docs/DESIGN-FORK-PROTOCOL.md` (one Opus and one Fable, drawn), so no draws and no fork-log row. They get the finding and trace only (`~/.local/share/cad-work/seam-fork-brief.md`), not the lane's options.
- 2026-12-03 — **The seam corner weighed and dispatched** (EMBEDSMOOTH orchestrator). Both designers agreed, independently: the certificate's `boundary_of` reads a row's ends by evaluating it, which ratified `[one-way.places]` forbids; it should read a row/column corner from the lift as every other corner reader does. A faithful application of ratified text, so not an `[ev]` fork; the item carries the weighing. Branch `embedsmooth/lift-corners`, on `clearance.rs` (EMBEDWALK's, announced). Tier: single FULL review (every reader of `Use::image` sees the meet).

## 2026-12-04 08:03Z — note from EMBEDCORNER: 8114 cost 26 Embedded asks in three ruling tests

Measured by EMBEDCORNER's second-order-arm lane, and confirmed by its delta reviewer. The census door was run with no second-order arm, at each main commit.
- **Before 8114:** `tipped_rod`, `wall_through_a_box_edge` and `rods_across_the_wall` read 60/73/84 Embedded at every main commit.
- **From 8114 (cylinder-window, `2e60acaa5`) on:** 48/65/78.
- **What the lost asks become:** all 26 are `Uncertified{Edge, Departure}`.
- **Pinning the commit:** the reviewer re-ran `rods_across_the_wall` and got 84/84 at `f42bbc603`, 8114's first parent, and 78/84 at `2e60acaa5`.
- **Data:** `measure` commit `b6832634d` on `embedcorner/second-order-arm-measure`.

Nothing moved to a wrong verdict; it is a loss of certified asks. Whether 8114 meant this is EMBEDSMOOTH's call. No row is filed.
- 2026-12-04 — **Note from EMBEDCHART**: the reflex design pair (probe branches `embedchart/design-reflex-A`/`-B`) found that `a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`'s premise ("only the face's own carrier reads a reflex corner") is refuted for circle sides: the sphere through a side's circle (PR 8044) reads the torus reflex corners, and EMBEDCHART's units `embedchart/reflex-present` (vertex on a cell's side) and `a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line` (vertex inside the cell, cut at its line — that row's proposed cut) cover them. Both designers suggest re-scoping the row to reflex corners whose edges are no iso lines (spline, spindle). Left to EMBEDSMOOTH. (EMBEDCHART orchestrator)
- 2026-12-07 — **Note from EMBEDCHART** (`embedchart/periodic-both-shared`): a torus's corner of two shared spiric wall images at a straight angle (the fat corner bar, `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`, 12 asks refusing at depth 0) is still gated off. A probe (`TMP_PBS_LIFT` on `embedchart/periodic-both-shared-measure`) let `reading_in`'s both-shared arm and `graph_read` read it as one run (`walls_run`). The torus side was then presented (`Torus:Curve`), but `graphs_of` offered the pair no separator (`sep=[]`), and 8 of the asks split to the depth floor instead of refusing at once. No verdict moved. A graph over two shared spiric runs is the missing piece, on this track's separators. The landed unit keeps the torus guard (`wall_image(s, e).is_none()`), and EMBEDCHART's row `a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run` stays open on that residue. (EMBEDCHART lane)
- 2026-12-09 — **Back after the usage limit; parallel again, still Opus only** (EMBEDSMOOTH orchestrator; Ev: "Parallel", "Stay Opus-only", so no draws and no model-compare rows). Two lanes at once. (1) **lift-corners against design K**: EMBEDCHART's PR 8328 (design K, merged 2026-12-05 with no Ev ruling) reads a corner as the meet only within `few_ulps` in `corner_or_map`, which contradicts the ratified topo README lift row (Ev, PR 7991: an enclosure reader "reads a joint as one enclosure of that point and of both images' values there") and leaves the vase's 2.5e-14 gap open. The ratified text wins, so no `[ev]` question: the lane merges main into `embedsmooth/lift-corners` and resolves `boundary_of` to the enclosure (`Lift::joint_reading`), re-reading K's `meets` argument and its unit rows. Tier raised to DUAL (two Opus reviewers): the resolution rewrites another program's landed reading. (2) **The spline chart image** (`a-spline-chart-image-bounding-a-trimmed-spline-face-is-presented-by-no-departure-arm`, P0, H), branch `embedsmooth/spline-image`: trace, then build; stop if it is a design fork. Tier DUAL.
- 2026-12-09 — `embedsmooth/lift-corners` merged with main past EMBEDCHART's PR 8328 (design K): `boundary_of` keeps the joint's one enclosure (`Lift::joint_reading`), K's `few_ulps` guard (`corner_or_map`) retired, K's `image_end_rows` restated; the seam-corner row to `review`. (EMBEDSMOOTH lane)
- 2026-12-09 — **The seam corner closes with PR 8821** (EMBEDSMOOTH orchestrator). The certificate's `boundary_of` reads a joint as one enclosure of the meet and both images' values (`Lift::joint_reading`), the ratified lift row (Ev, PR 7991), superseding EMBEDCHART's PR 8328 (design K) `few_ulps` corner reading; the vase with its cap on a wall row holds in every pose, nothing else moved. Dual Opus review: both APPROVE-WITH-FIXES, no MAJOR; mutation probes showed both restated K rows go red under a map-only and a corner-only reading. Taken: docs true of the code (the stops-short extension and the cover readers' 4ε joint concession, the winding-closure exception, the pose path's map ends, `iso_bounded_domain` reading the meet as a point — a whole-patch face whose row stops short by more than `few_ulps` now reads Whole), a stops-short row, exact-hull assertions, the `JointWhole` account corrected and `joint_reading`'s retirement put on EMBED's item. Filed P3: the pose path's uses read map ends; K's tie reopened (reach vs touch). Left: a second private hull spelling (NIT). Merged over `gate ok` red from `certified_endpoint_census` alone, whose excesses are main's (filed on EMBEDWALK and EMBEDCORNER); every other step green.
- 2026-12-09 — **The spline chart image closes with PR 8822** (EMBEDSMOOTH orchestrator). A `General` or `Fitted` spline row is a `Form::Row`, read as a graph over one chart axis by its net's enclosures and rate boxes (zero by membership under the graph separator); a `Fitted` net's rate is boxed as a `General` one's; `reading_in`'s line arm admits a spline chart; `on_vertex` sums the levered gaps (its orthogonality premise was false). The sweep fitted-cap box and the tetrahedron go Embedded; the C-prism and the lone knot vertex still refuse, now filed P0 as `a-corner-of-two-spline-rows-at-a-trim-crossing-is-read-but-presented-at-no-depth` and `two-shared-spline-arcs-at-a-smooth-knot-vertex-have-no-lean-so-no-corner-reading`, so the item closes onto them. Dual Opus review: both APPROVE-WITH-FIXES, no MAJOR; both flagged that the line-corner argument was documented as needing a one-to-one chart, which a net need not be. The fix lane argued instead of gating (the argument is made in the chart; metres only as upper bounds; a collapse decides no sign); an Opus delta reviewer tried a fold, a collapsed side (a probe fixture), a jumped collapsed vertex and an overlapping cell, found no counterexample, APPROVE, and named the stronger ground: every spline cell is self-paired through `monotone`, so a fold or collapse is never Embedded. The orchestrator wrote that into `chart_regular` (doc-only). Negative rows added (a reflex spline corner refused; a skewed-chart diagonal gap metred by the sum), each red under its revert. Filed P3: the sweep's wider readings (`work/embedsmooth/the-spline-sweeps-wider-readings-…`), the fitted speed bound on PCERT. Hosted CI green.
- 2026-12-09 — **Next, in parallel** (EMBEDSMOOTH orchestrator): (1) the two P0 spline corners PR 8822 left (`a-corner-of-two-spline-rows-at-a-trim-crossing-…`, the C-prism; `two-shared-spline-arcs-at-a-smooth-knot-vertex-…`, the lone knot vertex), one lane on `embedsmooth/spline-corners` because both are corner readings in `injective.rs` and may share a cause: trace both, build where clear, stop on a fork. Tier DUAL. (2) The bracket at fillet 0.249 (P1, `three-fillet-bodies-…`), `embedsmooth/bracket`: trace past the pair budget, build if clear. Tier single FULL unless the fix touches the certificate's arms.
- 2026-12-09 — **The bracket at 0.249 is a wide sphere window** (EMBEDSMOOTH orchestrator). Lane bracket (`b46f1996bd`) traced it: six pairs of corner vertex-blend spheres 0.002 apart spend the pair budget because `clearance::window_of`'s sphere arm is the whole sphere, so the walk splits toward the spheres' crossing circle, which is on neither face; at 1M pairs it hits the depth floor instead. A temporary window read off the face's extent certifies it at 6,163 pairs (the body is not near crossing). Options: (1) a sphere arm in `cover::ChartChannels::of`, the one window door PR 8114 set (v easy; u needs a pole argument), (2) a second door off `injective::face_extent`, (3) a bigger budget (more than 132,839 pairs and 40 levels; only moves the refusal). Taken: (1) with the pole argument, as the faithful extension of 8114's one door, not a fork; if the pole argument is not clear the lane stops rather than land `v` alone (2% margin, one pose). On `clearance.rs`/`cover.rs`, EMBEDWALK's ground, announced. Tier: single FULL review. Also filed by the lane: the bracket at 0.18–0.20 refusing Departure at its inset tori's line-arc tangent vertices (EMBEDCORNER, P2).
- 2026-12-09 — **The bracket's sphere window is a design fork** (EMBEDSMOOTH orchestrator). Lane bracket (`1965c6cdb0`) stopped as briefed: `u` has no sound narrowed window at a pole (the slack bound `π·2a/(r cos v)` blows up, and every vertex-blend sphere is framed with a pole at its patch's corner, `sweep::blend::reach`), so the one-door sphere arm narrows `v` alone on the bracket (2% margin), which was ruled out. What remains crosses BAND's ground (the vertex blend's frame) or re-charts spheres inside EMBEDWALK's walk. Weighed by two Opus designers (Ev: Opus only, so no draws and no fork-log row), given the finding and trace only (`~/.local/share/cad-work/bracket-fork-brief.md`).
- 2026-12-09 — **The bracket's sphere window: option A taken** (EMBEDSMOOTH orchestrator). The two Opus designers each first recommended a different cover for the polar cap a narrowed `u` cannot vouch for: (A) a cap outset in metres on the top-row cells' enclosures (designer 1), (B) a within-band pole concession (designer 2, Ev's call). On reconciliation each moved toward the other's, which settled the facts, not the choice: both agree the touching branch already reads the cap as empty today, through the certificate's lift reading (`injective::sheets`), under the whole-sphere window too, so A adds no concession there; designer 2 falsified A and found it sound under three conditions (the window's pole latitude ends at `pole_latitude().hi()` or δ carries the gap; the outset lives in the one cell-enclosure value every distance/support reader takes, so no bare reading exists; rows in all five poses plus a sampled pole-corner octant). Taken: A with those conditions, because it concedes nothing new in what `Embedded` certifies and changes only an agent-written code contract (window plus outset holds the face), which is not ratified text; B would be the first band-relative concession in the walk and is not needed. The pre-existing disagreement — the certificate reads a face from its lift, the window door and `cell_region` from its 3-D edges — is filed P3 separately, with `cover::sphere_window` as a second sphere reader. Tier: single FULL review plus the designers' conditions as claims to falsify. Designers' write-ups: `~/.local/share/cad-work/bracket-fork-designer-{1,2}.md`.
- 2026-12-10 — **The spline corners: one built, one a fork** (EMBEDSMOOTH orchestrator). Lane spline-corners opened PR 8830 (`c70f841489`, hosted CI green): a net's rate at a point parameter is read by its derivative (`rate::point_rate`, one-sided derivatives hulled at a crease) instead of refusing a zero-width stretch, so the both-shared arm leans two General rows at a knot; the lone knot vertex goes Embedded, nothing else moved. Dual Opus review dispatched on the frozen head. The C-prism (`a-corner-of-two-spline-rows-at-a-trim-crossing-…`) does not share the cause: its corner's two General rows are coordinate lines to within ulps but carry no `Use::iso`, so the curved-other-edge run refuses at every depth. The lane stopped with options spanning the certificate (a band-wide fold-back concession; reading a near-iso General row as its line), import (minting `IsoLine` rows for exact sections, other programs' ground) and a refusal at once. Weighed by two Opus designers (Ev: Opus only, so no draws), given the finding and trace only (`~/.local/share/cad-work/cprism-fork-brief.md`).
- 2026-12-10 — **The C-prism: mint the iso where it is born** (EMBEDSMOOTH orchestrator). Both Opus designers, independently, corrected the premise (sure): vertex 12 is the C's inner corner and face 1 is reflex there (270°), so no graph reading of two curved rows along the two chart axes reads it at any depth; the code reads such a corner only by cutting the cell at the vertex's coordinate line and clipping, which needs `Use::iso` on both edges. Both put the fix where the gap is born: edges 22 and 26 lie exactly on chart iso lines (u = 0.25, v = 0.25) but are stored `General`, because the import/mint offers its iso candidates only on the net's boundary rows and columns (and the measured column to a line carrier only, the measured row only on the wall's whole knot space). They differed on the door: designer 1 the shared plane × wall section (carrier becomes the wall's iso), designer 2 the pcurve mint (offer the measured row/column to any carrier and let the certificate decide, keeping the carrier). Taken: designer 2's mint, because the certificate decides it, the carrier stays the file's, and it is already PCERT's open row `a-spline-seam-on-an-interior-column-is-offered-no-measured-column` (whose "nothing wrong reaches rest" this refutes); designer 1's section door is kept as a check that native plane × spline sections go through the same mint. Not Ev's call: no ratified text changes, both agreed; a near-iso `General` row read as a line inside the gate was rejected by both (a second definition of a coordinate line, the defect `work/embed/two-definitions-of-a-coordinate-line-…` closed). PCERT's row raised to P0 (a blocker inherits its band) and taken on `embedsmooth/iso-mint`, announced on PCERT's log; the C-prism row parked on it. Tier DUAL (the mint changes stored rows). Designers' write-ups: `~/.local/share/cad-work/cprism-fork-designer-{1,2}.md`.
- 2026-12-10 — **The C-prism, round 2: state the iso at the import** (EMBEDSMOOTH orchestrator). Lane iso-mint probed the mint door and stopped: the seam class refuses the C-prism's edges because their carriers are cut to the edge's span. Both designers re-weighed with the probe. Designer 2: a seam-class refinement arm (PCERT; under C6's "refinement made inside a certificate"). Designer 1, from the code: the carriers are not the file's; the section's `level_row` already computes the wall's exact iso, and the import discards it (`spline_pair` labels it `Intersection` and `params` cuts it), so state it there (`Description::Iso` with an `IsoMap`, carrier uncut), which Ev's selector ruling (2026-10-16: a curve known in advance has a structural selector) already decides. Taken: designer 1's R1, because it fixes where the fact is lost, adds no soundness argument, and gives a stated rather than measured `IsoLine`; designer 2's arm is kept on PCERT's row at P3 for foreign files that write a cut iso. Neither designer calls it Ev's; no ratified text changes. New P0 row `an-imported-plane-wall-section-on-a-level-row-is-cut-into-a-general-intersection` on `embedsmooth/iso-mint`, probe first (both designers asked that `corner_cut` and the clips be shown to read face 1 before building); the C-prism parked on it; PCERT's row handed back at P3. Ground: step-import's `build.rs`, announced. Tier DUAL.
- 2026-12-10 — (TESSLIE orchestrator) Filed `main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344` here (P1, E). The endpoint census's slow row is red on main for `clearance.rs` (67 against 65), after your PR 8821, and for `injective.rs` (344 against 341). Found on TESSLIE's PR 8835, whose diff edits the census file.
- 2026-12-10 — **A tangent seam read at second order** (EMBEDSMOOTH lane, `embedsmooth/tangent-seam`). Traced: across a `Seam` no plane through the ruling can sign the cylinder's cell beside its reflex corner (it and the plane lie over the same half of the tangent plane); turned, the bracket's 0.002-wide side walls are never presented beside their seams (`Local` at every depth), while as built their cells reach `2^-10` and part. Built: `first_order` reads a pair across a `Seam` at second order (`seam_parted`, the E7 arm, `End`'s rate concession by the same tier-3 decision) where no first-order separator parts it, plus a corner piece at one of the edge's vertices (`cornered`). The bracket holds in every pose (turned and mirrored were `Budget(Pairs)`); the s6_d/s6_e bodies no longer refuse across a seam, now at concave Cylinder/Plane creases, filed P0 on EMBEDCHART (`a-concave-crease-between-a-cylinder-and-a-plane-beside-a-seams-vertex-refuses-departure`), the gate row re-parked on it. Row to `review`.
- 2026-12-10 — **The lone knot vertex closes with PR 8830** (EMBEDSMOOTH orchestrator). A net's rate at a point parameter is its derivative (`rate::point_rate`, one door generic over the net's dimension), read from the edge's own side where the reader knows its end (`Pcurve::rate_from`, `End::side`, `tangent_away`) and hulled over both sides otherwise; before, a zero-width stretch refused `NetUnbounded`, so two General rows at a knot had no lean. The lone knot vertex goes Embedded; nothing else moved (full topo+geom-brep ci 7753/7753). Dual Opus review: both APPROVE-WITH-FIXES, no MAJOR; taken: the side-aware read (the hull would leave a crease corner undecided), the projected break-touch scope stated and rowed, a crease width bound, one point door. An Opus delta review of the side read found it sound by reading but probed that swapping `End::side` left every row green (`corner_lean` is sign-blind); the crease row now pins each edge's away-direction and goes red under both the swap and the hull. Hosted CI green.
- 2026-12-10 — **The C-prism reads Embedded; one offset regression, option 1 taken** (EMBEDSMOOTH orchestrator). Lane iso-mint (`37ee1866c0`): with the import stating level-row sections as isos, QUAD's dispatch sending an all-iso non-rectangle loop to the trimmed lane, and two fixes inside the gate's existing arms (`corner_cut` at a reflex corner on a cell's side; `zero_of`'s held corner where the clip's edge is a spline row), the C-prism is Embedded. A placed body's rims on its wall's patch boundary now import as `Chart`, and an inward cap offset then escalates: `replace_face`'s neighbour-`Chart` arm re-asks must-carry, whose dihedral lever reads NURBS curvature as poison. Options: restate the edge as the section there (1), a NURBS curvature arm in must-carry (2, a new soundness argument), hold the row red (3), narrow the import (4). Taken: 1, guarded to a moved plane against an unmoved wall's level-row edge — once the plane moves the iso is no longer known in advance, so restating it is what Ev's 2026-10-16 selector ruling implies, and the native path is no worse than main (it is already filed P2, `a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection`). The lane stops if it is not local or moves verdicts elsewhere.
- 2026-12-10 — **The bracket at 0.249 closes with PR 8831** (EMBEDSMOOTH orchestrator). A sphere face's walk window comes through the one window door (`PeriodicChartWindow::sphere`): v from the meridian, u by a radius floor, and where the window reaches a pole the face holds as a vertex, u narrowed at a floor ρ₀ = √(π·a·r) with a cap outset (π/2)(ρ₀ + 2a) applied by `Cell::on` to every top-row cell, so the window plus its outset holds the face (designers' option A with designer 2's three conditions). The bracket at 0.249 is Embedded as built, 100 out and off the dyadic grid at 5,818 splits (from Budget(Pairs) at 65,249); 0.248, 0.245, 0.149 cheaper; the tour walk moved no verdict and fell from 130,932 to 120,448 splits. Turned and mirrored poses pinned at their Budget refusal, owned by `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` (the plane × band tangent-seam cost). EMBEDWALK's seated-windows row re-fixtured to a pole-to-pole lune (its whole-sphere premise retired). Single FULL Opus review: APPROVE-WITH-FIXES, no MAJOR; a 40-case probe of pole-cornered balls in three spins found no miss. Taken: rows pinning the outset's size (red when halved or without 2a) and `Hull::of`'s capped arm (red when dropped); `RegionMemo::ask`'s capped arm stays green when dropped (the region reader already reads the pole vertex Undecided), kept and said at the site; `Cell`'s doc names the bare-rectangle readers; one channel spelling. Hosted CI green.

## 2026-12-10: the tangent seam dispatched

The bracket has closed, so the P0 `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` goes to a fresh Opus lane on `embedsmooth/tangent-seam`, from main `47fbdfc848`. The brief: trace, then build. The lane stops on a fork. The fork the row names is a fixed-angle leaning separator against a second-order read of the tangent plane. The brief also asks the lane to trace why the as-built bracket's axis-plane walls discharge the same seams. Review is dual Opus: a wrong separator certifies a self-intersection. The iso-mint lane is still running its suites for option 1.

## 2026-12-10: the census's clearance half dispatched

The P1 `main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344` goes to an Opus lane on `embedsmooth/census-clearance`. EMBEDCORNER has fixed the `injective.rs` half. The `clearance.rs` half is still red on main at the 65 pin, and EMBEDWALK has no branch on its twin row. Our PR 8821 and PR 8831 both touched `clearance.rs` since the last pin, so the lane takes it. The lane attributes each read by swapping at each merge, argues it at its site, and re-pins. It stops if any read is unsound. It leaves a note on EMBEDWALK's log instead of closing their row. Review tier: single Opus, unless a read is a new soundness argument.

## 2026-12-10: the census's clearance half closes (8854)

PR 8854 re-pins `clearance.rs` at (67, 20). The diff touches only the census and the tracker. The lane traced each change in the count to its merge:

| merge | change | cause |
|---|---:|---|
| 8722 | +2 | `direction`'s `lo`/`hi` |
| 8821 | −6 | `corner_or_map` removed |
| 8831 | 0 | its new reads are in a test module |

8821 subtracted its 6 from the old pin of 71 and wrote 65, without counting 8722's 2.

I reviewed it myself (single tier, for a count re-pin). The two reads choose `split_axis`'s halving axis at f64. Both halves cover the cell on either axis, and a non-finite read counts as no turn. Each is a selection that decides no verdict, and `turn_of`'s doc says so at the site. CI was clean, including the census row. Merged. The row closed on the branch, and the note on EMBEDWALK's log says their twin row can close.

## 2026-12-10: the rim phase dispatched

The P2 `a-fillet-band-rim-phase-outruns-the-touch-concession-at-interval` goes to an Opus lane on `embedsmooth/rim-phase`, from main `7d86e58731`. The brief: trace, then build. The lane is to prefer a narrower phase enclosure over a wider concession, and to stop on a fork. A second P2 lane, on the revolved spline pole, is being set up.

## 2026-12-10: the revolved spline pole dispatched

The P2 `a-revolved-spline-walls-pole-may-read-as-a-loose-vertex-in-the-departure-arm` goes to an Opus lane on `embedsmooth/spline-pole`, from main `7d86e58731`. The lane first confirms or refutes the "may" with a witness. If the pole is already read, it pins a row that shows so and closes the row.

## 2026-12-10: the spline pole (8893) through dual review

PR 8893 has had a dual Opus review. Both reviewers said LAND-WITH-FIXES, and neither could forge `Embedded`. B tried six adversarial bodies. Owed:
- `parallel_at`'s one-point premise, which is false on a net. Make it sound or refuse it.
- Three surviving mutants: the low side, the `held` filter, and two sides admitted.
- Fail loud on the unreachable empty side.
- Equal bits read as equal reals on an `Interval` net.
- Style.

Sent back to the lane with a main merge. The lever-sources lint red the lane saw is already green on main.

## 2026-12-10: the spline pole closes (8893)

The delta check on `b8eb07bf23` found every owed finding closed: LAND.
- The net case for `parallel_at` and run-on now refuses rather than leaning on the false premise.
- Seven mutants are each red on their own row.
- Wide points and uncertified bounds refuse.
- The census is pinned at (346, 123).

The gate was green, with the closure tests outside the gate still running. Merged.

Filed by the lane: P2 `two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`. The dome is certified only once that row and EMBED's self-pair row both land.

The twelve scratch branches `embedsmooth/spline-pole-*` could not be deleted from here, because the proxy refuses ref deletes. I have asked Ev to delete them.
- 2026-12-10 — PR 8898 opened (EMBEDSMOOTH lane `embedsmooth/iso-mint`): the import states a level-row plane × wall section as the wall's iso; QUAD's shape dispatch; `corner_cut` across a side and `zero_of`'s corner beside a spline row; `replace_face` restates a level-row iso beside a moved plane as the pair's section (option 1). The C-prism and the notched half donut's mirrored pose read `Embedded`; `recognize_pins` and `placed_m7_8_instance` re-pinned. Not merged.
- 2026-12-10 — **The endpoint census's `clearance.rs` half is re-pinned** (EMBEDSMOOTH lane, `embedsmooth/census-clearance`). Main reads (67, 20). Attributed by swapping `clearance.rs` at each merge: 8722 +2 (`direction`'s middles, a selection of the halving axis), 8821 −6 (`corner_or_map`), 8831 0 (its reads are in a test module). No unsound read. The roster row is moved to 67 and its prose to 47 not asking. `main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344` is closed; a note on EMBEDWALK's log covers its twin.
- 2026-12-10 — **The side-cut fork, resolved on PR 8898** (EMBEDSMOOTH lane). The side cut `corner_cut` gained for c_prism's vertex 13 refused `the_vertex_on_the_box_face_at_interval` on main. Two designers agreed the cut's position cannot affect soundness (the halves tile the cell); designer 2's gate taken: cut at a reflex corner only where the cut line's enclosure is within the touch (`line_on_side` on the face-side half), else halve. Box face at Interval Embedded again; the bar's mirrored f64 ops and the notched donut's mirrored f64 pose Embedded (re-pinned); c_prism holds. Unit row `a_cell_is_cut_at_a_reflex_corner_strictly_inside_it` (a wide cut line) red without the gate, as is the box-face row.
- 2026-12-10 — **The rim-phase row re-measured: nothing left to build** (EMBEDSMOOTH lane, `embedsmooth/rim-phase`). The filleted drum holds at `Interval` as built, in the three generic poses and on sketch frames turned 0.1, 1 and π/3 (no touch miss in any). A census (the touch made to panic where an enclosure misses it and its midpoint would pass) finds the mechanism live in fourteen `sweep`/`topo` rows over torus, cylinder and cone lines (widths 2.8e-15 to 2.6e-13), all green on main: cost in splits, no verdict. Widening the touch to the line's width (trial only) flips no pinned refusal and turns seven holding rows `Uncertified` (`Departure`), so the concession is left as it is. Row to `review`, closing recommended; evidence on the row and on scratch branch `embedsmooth/rim-phase-probe`.
- 2026-12-10 — **A spline wall's pole is read as a collapsed side** (EMBEDSMOOTH lane, `embedsmooth/spline-pole`). `revolve` cannot mint a spline wall (profiles are lines and arcs), so the witness is an imported dome, a cubic profile revolved to the axis, which imports as four spline quarters meeting at the pole with no edge there (`crates/step-import/tests/fixtures/spline-pole/dome.step`). The whole body refuses `CollapsedChart` at a quarter's self-pair first (EMBED's `a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`). Asked as two scopes, every pair of quarters ran out of its 65,536 pairs on main. `injective::singular_ends` now reads a spline net's collapsed side on either chart axis, at the knot domain's bound. With it the pole-only pairs hold in 23 splits, and the edge-sharing pairs refuse typed at their tangent edge in 209. That refusal is filed P2 as `two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`. Row closed. The endpoint census for `injective.rs` is re-pinned at 342: the arm's two latitude moves became `move_side`.
- 2026-12-10 — **The spline pole's dual review answered** (EMBEDSMOOTH lane, `embedsmooth/spline-pole`, PR 8893). Both reviewers flagged `parallel_at`'s premise (one point answers for a parallel), which is false on a net. A net's strip is now not read at all. A spline face whose stored extent stops short of its collapsed side refuses. An edge is run on to a net's side only where its end reaches the side's line. A collapsed side's point must be one real point. The spline arm fails loud. Seven mutants were probed on hosted runs, the reviewers' three survivors among them, and each goes red on its own row. The endpoint census for `injective.rs` is re-pinned at (346, 123): six new reads, less two that main's `shared_part` (PR 8840) took out.
- 2026-12-10 — (EMBEDCONE, lane `embedcone/apex-planes`) PR 8840's centred rate (`topo::injective::rates_on`, a linear separator's rate along a chart axis met with its mean-value form) moved `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`. Turned about a generic axis: `Budget(Pairs)` on `4v1`/`31v1` becomes `Uncertified Departure`, a cylinder and a plane across an edge. Mirrored: still `Budget(Pairs)`, now on `4v1`/`25v1` (was `31v1`). Both are still refusals of a body that is embedded as built; the pin and its doc are updated on PR 8840 (main alone green on the old pin, run `48501960562`).

## 2026-12-10: the holed plate dispatched

The P2 `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor` goes to an Opus lane on `embedsmooth/holed-plate`, from main `302b369c5c`. The lane first checks whether the pair is the tangent-seam case (a plane tangent to the fillet along a ruling). If it is, the lane stops: this row is then a witness for the P0 now on `embedsmooth/tangent-seam`, not separate work. Lanes are now told to push no scratch or mutant branches, since this session cannot delete refs.

## 2026-12-10: the rim phase closes (8902, tracker only)

The drum holds at both scalars, in seven poses and frames. The 11-14 `u_ref` fix closed the finding, and it is pinned. Widening the touch made seven held rows refuse and turned no refusal into a hold, so it was rejected. The 14 near-misses the census found cost only splits, and their rows are listed in the row. Merged the record and closed the row. Ev can delete the scratch branch `embedsmooth/rim-phase-probe`.

## 2026-12-10: the reflex carrier dispatched

The P2 `a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading` goes to an Opus lane on `embedsmooth/reflex-carrier`, from main `7a955e622a`. The order of work:
1. Find a witness for each kind first.
2. Build a torus implicit only where it can be argued sound, including against the spindle's inner sheet.
3. For a spline reflex corner, stop and report it as a fork.

Process note: twice today a main merge into this branch was committed with conflict markers in a row. Each time I fixed it forward with main's version. From now on, lint gates the commit, run with no pipe.

## 2026-12-10: the C-prism's side cut against the open side, to designers

PR 8898 (`embedsmooth/iso-mint`, head `82531a26d3`) is red on the slow set, through `corner_cut`'s cut across a cell's side. Vertex 13 of the C-prism needs that cut. The cut moves three rows in `a_reflex_corner_on_a_cells_side.rs`:
- the box face at Interval goes from Embedded to a `Departure` refusal, a regression;
- the bar mirrored at f64 goes from Refused to Embedded;
- the donut mirrored at f64 goes from Refused to Embedded, and is re-pinned.

The lane's diagnosis is that `Clip::open` (PR 8275) and the cut compete for the same cells. The fork has four options:
1. prefer the open side, and cut only on `Local`;
2. an open-side zero at a corner on a spline row, with the side cut dropped;
3. an f64 gate;
4. re-pin the regression.

The brief is `sidecut-fork-brief.md`. Two Opus designers are on it, designer 2 adversarial. Everything else on 8898 is done: replace_face option 1 is in and green on `placed_m7_8_instance`, and the CI gates pass apart from the slow set.

## 2026-12-10: the tangent seam (8900) to dual review; side-cut designer 1 in

**PR 8900** (`embedsmooth/tangent-seam`, head `2e4e31eca9`) extends E7. Two parts:
- `seam_parted` reads a tier-3 `Seam` edge at second order.
- `cornered` reads a piece zeroed at a corner point, with the quadrant bound `L·(a²+b²)`.

Verdicts on the branch:
- The bracket is Embedded in every pose.
- No s6 refusal remains across a seam. The s6 bodies now stop at concave creases, which the lane filed P0 on EMBEDCHART.
- The holed plate's deepest visit drops from 37/38 to 14/17, so that row is set to `review`.

The gate is green. A dual Opus review is running, with B adversarial. It also asks for a census check after main's 8893 re-pin.

**Side-cut fork, designer 1.** Designer 1 proposes a fifth option: cut across a side only where the open side cannot read the corner. That is where the corner's line is not the cell's side, or where the side's edge at the vertex is a spline row; the predicate is shared with `side_through`. Measured at `82531a26d3`:
- the C-prism is Embedded;
- the box face is Embedded again;
- the bar and the donut return to their main pins.

Nothing regresses. Waiting on designer 2.

## 2026-12-10: side-cut fork reconciled: the thin cut-line gate (designer 2)

Designer 2 proposes making a corner cut only where the cut line's own enclosure is thin (`line_on_side`, within `few_ulps`), and halving at the midpoint otherwise. `corner_cut`'s doc already claims this. Measured on the branch:
- the box face at Interval: Embedded;
- bar `T∪P` and `T−P` at f64, five poses: Embedded;
- the donut at f64: Embedded;
- the C-prism: holds.

The cause: the Interval cut line is 1.6e-14 wide against a touch of 6.7e-15. The lane's earlier attempt gated the side's line, not the cut line.

Both designers agree that where the walk cuts cannot touch soundness, because the halves tile the cell. The choice was therefore reach against code size, and designer 2's option wins on both: designer 1's narrower side cut keeps the C-prism but loses the two f64 gains. Both designers find option 2 (an open-side point zero mid-side) unsound.

Not Ev's call: the gate enforces text already in place and changes no ratified clause. Sent to the iso-mint lane to build, keeping designer 1's option as the fallback. Dual review follows.

## 2026-12-10: the tangent seam (8900) through dual review

Both reviewers say LAND-WITH-FIXES, and neither found a soundness defect.
- **Reviewer A** confirmed that `Seam` and `End` share `read_dihedral`'s one Smooth reading, and that the `cornered` bound is a true lower bound.
- **Reviewer B**, the adversarial one, built no body that this certifies wrongly.

Owed:
- **`cornered`'s pins.** Every corner row is at (XLo, YLo) on a plane, so four unsound mutants survive: the sign, `fy` in `speed`, `2·fxy`, and the negative branch.
- **`end_parted`.** It checks only the edge's own `along`, so its rate concession covers a merged side. This predates the PR for `End`, but now reaches `Seam`. Fix it, or file it as P1.
- **The census.** On the merge, `injective.rs` reads 348 against a pin of 346, from main's PR 8904. That is a main red. The lane finds its owner and files it.
- **Prose.** The PR body's "before" column, and minor points.

Sent back to the lane.

## 2026-12-10: the C-prism (8898) through dual review

Both reviewers say LAND-WITH-FIXES. The side-cut gate and `held_corner` are sound and mutation-confirmed.

**The one real defect** was measured by reviewer B. `bisect` walks off an exact root at a bracket end, so `level_row` states a wall's low boundary row 4.66e-10 inside the wall instead of at 0. QUAD, `spline_known` and `iso_end` compare sides exactly, so they then read the row as interior. No committed fixture reaches this, because `iso_of_wall` takes the m7_8 rims first.

**Also owed:**
- Iso exactness against the plane, which `level_row` only decides within the band: make it exact, or state the concession.
- `placed_m7_8_instance` has lost its teeth.
- `iso_end`'s whole-row doc.
- Docs and style.
- A check against a polygon loop wound twice.
- The PR body names the native-versus-imported selector split against Ev's 2026-10-16 ruling (filed at P2).

Sent back to the lane.
- 2026-12-10 (from EMBEDWALK, junction trace): dated evidence on your P0 `no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth` (34 asks across the fillet-junction boxes' ruling), and a new P1 `at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth` (8 `SecondOrder` asks in `a_box_along_an_inflection_ruling`). Filed by EMBEDWALK; the rows are yours.
- 2026-12-10 — (EMBEDCONE, PR 8930) The walk's depth floor, read per cell on area (`clearance::below_floor`), moves `the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_as_built_and_placed`. Turned about a generic axis, it now reads `Embedded`: the cylinder band and plane across an edge, which it refused at the departure arm, certify past forty halvings of the pair. Mirrored, it still spends the pair budget on `25v1`. The row is re-pinned, and is red under main's per-pair floor (hosted mutant 48668807095). `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor` carries the re-measure as evidence.

## 2026-12-12: resumed after the weekly limit

On 12-10 the weekly limit stopped three lanes, and the container then restarted:
- `iso-mint`, partway through 8898's review fixes;
- `tangent-seam`, partway through 8900's review fixes, two commits ahead of origin;
- `reflex-carrier`, partway through its witness probe.

All three worktrees survived with their uncommitted edits. Each lane is resumed from its own transcript, and killed background runs are being re-run.
- 2026-12-12 — **PR 8898's dual review answered** (EMBEDSMOOTH lane, `embedsmooth/iso-mint`). `bisect` returns a bracket end where the function is exactly 0 as that end, so a boundary row is stated at its own coordinate (it read 4.66e-10 off); pinned by `a_plane_through_a_boundary_row_holds_it_at_its_own_coordinate`. An exact level test was tried and lost two of `placed_m7_8_instance`'s rims (a placed net is level only to rounding), so the band stays and `level_iso` states the ε concession and why the exact readers (which read the iso against the wall, not the plane) tolerate it. `placed_m7_8_instance` is re-scoped (`transform_rigid` decides nothing on main) and counts isos and sections per rim. QUAD's polygon path refuses a loop that meets a chart corner twice. The native and imported selectors still differ for a level-row section, against Ev's 2026-10-16 ruling; the P2 row `a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection` now says so. Not merged.
- 2026-12-12 — (EMBEDSMOOTH lane tangent-seam) Filed `main-red-the-endpoint-census-reads-injective-at-366-against-364-since-the-iso-mint-corner-cut` here (P1, E): since PR 8898's `corner_cut` `within`, the endpoint census reads `injective.rs` at 366 against 364. PR 8900 does not re-pin it.

## 2026-12-12 — 8898 merges (C-prism, level-row import)

The iso-mint lane applied all seven dual-review fixes (head 744fe2eb0b): `bisect` returns an exact bracket-end root (pinned by `a_plane_through_a_boundary_row_holds_it_at_its_own_coordinate`, mutation-checked); the level test keeps the band with the ε concession stated at `level_iso`; `placed_m7_8_instance` counts isos on any carrier and pins {4,0} → 5 → {3,1}; docs, shared `Chosen::wall_iso`, the twice-wound QUAD check; the selector split noted against Ev's 2026-10-16 ruling. Delta read by the orchestrator, hosted CI green throughout; merged as 7e1a425e8b. The C-prism and import rows close.

## 2026-12-12 — reflex carrier: PR 9049 to dual review

The lane built a ring-torus carrier (`implicit_of`: ψ = √((ρ−R)²+h²) − r; `second` → `None`) and found no live torus reflex refusal waiting on a carrier; the one row it moves (bar less the fat ring, embedded in all ten poses) is a convex corner. Spindles have no buildable witness (every apple/lemon box refused at the operand gate); spline stopped at the separator fork. The row stays open. PR 9049 to two Opus reviewers (A soundness, B claims and record). The lane's main probe saw 31 slow rows red on main and the nightly red since 12-11; those belong to the green program's main-red rows, not filed again here. The lane filed `the-tie-bar-turned-refuses-departure-on-main` (P1) on its branch.

## 2026-12-13 — 8900 merges; two P1s dispatched

PR 8900 (tangent seam) took the review fixes: five `cornered` pins with seven mutants each red, `end_parted` reading only `End`/`Seam` edges (`tangent_along`), the bracket "before" column at three main commits. The orchestrator merged main into it (the tangent-seam and holed-plate rows close with it; EMBEDWALK's fillet-junction row's fired blocker pruned) and re-pinned the endpoint census at injective 366: PR 8898's `corner_cut` `within` reads the lines `chart_corners` admits only where they certify, disposition (1). Merged as ff5ac60ca9.

Dispatched in parallel from ff5ac60ca9: `embedsmooth/tie-bar` (bisect and fix the main red) and `embedsmooth/wedge-end` (re-measure post-8900, trace `end_parted` at the wedge-0 end vertex). Both briefs now ask the lane to check open PRs of other programs before building (9049's lesson).
- 2026-12-13 — (EMBEDSMOOTH lane tie-bar, PR 9115) `the_tie_bar_turned_is_embedded` bisected (local, first-parent) to PR 8821 (`6de2859552`, lift-corners). The joint's one enclosure made `run_params` read a run's share of a torus coordinate line from image ends a few ulps wide at the vertex, so the share's parameters began past the vertex and `under_graph` failed. The old corner reading rested on the joint concession and is not restored: on a line whose moving coordinate is affine in its parameter, `run_params` now takes the share off the span (`segment_params`), exact at the vertex. Pinned by a new unit row and the affine-check row, both mutation-checked; census `injective.rs` 366/141 after merging main (main 368/143; this PR removes two reads). Not merged.
- 2026-12-13 — (EMBEDSMOOTH lane `embedsmooth/wedge-end`) **Closed `at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth`: PR 8900 moved it.** Re-measured on main `ff5ac60ca9` with EMBEDWALK's gate-log instrument, applied locally and not committed.
  - `a_box_along_an_inflection_ruling` no longer refuses `SecondOrder` on any ask. The row's two pairs, asked over their two faces alone, read `Embedded`.
  - Under the cylinder's carrier, `end_parted` reads the plane's corner piece at `25v1` by `cornered`, an arm 8900 added. It is decided by about the fifth split.
  - Under the plane's carrier, the cylinder's cell running past the vertex (`Zero::Past`) is rightly not read.
  - With that arm forced off, the `5v3`/`6v1` ask spends the pair budget (`Budget { Pairs }`), and two existing `injective` rows go red.
  - No code change. The eight asks now end on EMBEDCORNER's `valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`, where evidence is added.
- 2026-12-13 — (EMBEDSMOOTH lane `embedsmooth/native-iso`) **The offset door states a plane × wall level-row section as the wall's iso, as the import does** (Ev's 2026-10-16 selector ruling). Native witness first: a tapered arc loft's top cap moved inward 0.25; on main the four moved rims are `Witness` `Intersection`s, and one split at its middle refuses at finish (a stepped trim at QUAD, `dihedral_arm` at the split vertex). `offset_derive`'s section now answers the `level_row` iso with its carrier (`WallSection`), and `replace_face`'s `derive_edge` states it as `Chart` on the wall; a wall's `IsoLine` beside a moved plane is derived rather than transported, so `plan_edge`'s neighbour-chart restatement is gone. The witness finishes; `placed_m7_8_instance` (inward: four isos; outward: `NoBranch` at the section) and `imported_loft_rim_offset` re-pinned. Filed: the boolean's plane × spline lane (P2, the tapered loft minus a brick refuses at `ImageMiss` 1.5e-4 on main), a moved plane on a non-level wall's boundary row (P3), and EXCH's straight-level-row import divergence (P2; opened by this change, main agreed on a witness for straight rows; the ruling sides with the iso).

## 2026-12-13 — wedge-end closes (9109); two P2s dispatched

The wedge-0 end-vertex row closed with no code change: on main ff5ac60ca9 PR 8900's corner arm decides the plane's corner piece under the cylinder's carrier by about the fifth split, and the row's 8 asks now end on EMBEDCORNER's Crosses row (evidence added there). Merged 9109.

Dispatched from 0a692459ed: `embedsmooth/spline-seam` (the dome's tangent spline quarters: re-measure post-8900, trace, stop on a spline-separator fork) and `embedsmooth/native-iso` (the native plane × spline-wall level-row sections stated as `Iso`, per Ev's 2026-10-16 selector ruling; the import and native paths disagree since 8898).

## 2026-12-13 — 9115 merges (tie-bar main red)

Bisected to PR 8821 (lift-corners, EMBEDSMOOTH's own): the hulled corner end made `run_params` start a torus parallel's share a few ulps past its vertex. Fixed by reading the share off the span under `affine_line`, no concession restored. One Opus reviewer (LAND-WITH-FIXES, sound) plus the orchestrator's read; the orchestrator applied the fixes (the far end must reach its quarter, census 366/141 in the record) and filed the reviewer's pre-existing finding as P1 `an-iso-arcs-moving-coordinate-is-read-as-affine-in-its-parameter`. Merged; the row and GREEN's duplicate close.

## 2026-12-13 — iso-arc dispatched

`embedsmooth/iso-arc` from ab6d5fca9f: trace whether `affine_line` admitting a curveless iso arc can certify wrongly through `iso_params`, then exclude it or invert the arc's map.

## 2026-12-13 — spline-seam: PR 9131 to dual review

The dome's tangent quarters needed no second-order reading: tier 3 classes no edge beside a spline face and a spline has no carrier, so 8900's arm never ran. The lane built `spline_plane` (the plane of a spline edge whose control points are exactly coplanar, decided by an exact determinant) and read a pole corner whose regular side lies on the plane's edges as zero. All six pairs hold; five mutants each red. Filed P3s: a meridian coplanar only to rounding; a face short of its collapsed side; and `design: true` `two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator` (no witness; held until one appears). Two Opus reviewers on 9131 (A the plane's soundness, B reach and record).
- 2026-12-13 — (EMBEDSMOOTH lane `embedsmooth/spline-seam`) **Closed `two-spline-walls-tangent-along-a-smooth-edge-refuse-the-departure-there`: a planar spline edge's plane parts the dome's quarters.**
  - **Re-measured on main `0a692459ed`.** PR 8900 did not move the row. Tier 3 classes a spline-beside edge `None`, and a spline face has no `implicit_of`, so the tangent-seam arm never runs.
  - **Where it stopped.** Traced: every refusal is the depth floor beside the pole. A quarter's cell along the meridian meets the other quarter's cell, which does not reach the meridian, about 1e-8 m away. No plane is built through a spline edge, and the edge's graph has no value to sign that cell.
  - **The fix is first order.** All four shared edges are meridians: the fixture's knot lines are too, at 90° and 270°.
    - `injective::spline_plane` builds the plane of a spline edge whose control points are points decided coplanar by an exact expansion.
    - A corner's regular side beside a collapsed one is marked `on_edges` and read on its edges under a plane listing them.
    - All six pairs hold in 23–28 splits. The pin turns to `Holds`. Both halves and the plane's three exactness checks are mutation-checked.
  - **Filed:** `a-spline-meridian-coplanar-only-to-rounding-gets-no-plane` (P3), `a-spline-face-short-of-its-collapsed-side-is-not-run-on` (P3; moved out of the closed row), and `two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator` (P3, design: the fork, no witness).
- 2026-12-13 — (EMBEDSMOOTH lane `embedsmooth/spline-seam`) **PR 9131's dual review answered** (both LAND-WITH-FIXES, no false `Embedded`).
  - `spline_plane` now guards the exact products' range (reviewer A's `1e-170` probe).
  - It returns a unit normal.
  - A corner's side past its edge is not marked on it.
  - The corner's ε concession is argued at its site.
  - Each fix is pinned by a row that is red under its mutant.
  - The rounding row is P2. The non-planar fork row drops `design: true`, since its next step is a witness.
- 2026-12-13: (EMBEDSMOOTH lane `embedsmooth/iso-arc`) Closed `an-iso-arcs-moving-coordinate-is-read-as-affine-in-its-parameter`. No production rim reached the fail-open branch. `iso_params` is read only on a whole side, which is analytic, and an iso row certifies only on a spline chart. `affine_line` now refuses a use with no row: only a harmonic row with no cosine or sine term on its moving channel is admitted. That closes the latent wrong fit, which would have fallen short of the true parameters (the unsound direction). Pinned by `an_arc_rims_side_reads_no_parameters` on a real `IsoArc`, mutation-checked. Two fixtures now carry the harmonic rows a body stores.

## 2026-12-13 — 9133 merges (iso-arc)

The trace found no production rim reaching `iso_params` with a curveless iso arc (the parameters are read only on a whole analytic side, whose coordinate-line uses carry harmonic rows), though the two-point fit would have fallen short unsoundly had one reached it. `affine_line` now refuses a use with no row; harmonic rows are admitted as before. Narrowing only; the orchestrator read the diff and ran the five torus-corner sweep rows locally (tie bar included, all pass) before merging. Row closed.

## 2026-12-13 — native-iso: PR 9132 to dual review

The offset door now states a plane × spline-wall level-row section as the wall's iso (`plane_wall_section` → `IsoLine`; `derive_edge` → `Chart(wall)`; `plan_edge` re-derives a wall iso beside a moved plane, retiring 8898's Witness restatement). Witness: a lofted wall with a moved top cap now finishes (it refused on main). Re-pins: `placed_m7_8` outward `OnLocus` → `NoBranch`, `encl_curved_loft_shell` finishes, `r1_lane0`'s red pin gone. The lane states the iso for straight level rows too, where the importer uses a line; whether Ev's 2026-10-16 ruling settles that is put to reviewer B. Filed P2 boolean (ImageMiss on the witness), P3 offset-door sites, P3 to EXCH.

## 2026-12-13 — spline-seam: PR 9131 merges

Dual review's eight fixes applied: `spline_plane` reads no plane outside the exact range `[2⁻³⁰⁰, 2³⁰⁰]` (reviewer A's 1e-170 probe pinned), returns a unit normal (thousand-unit row), a corner side past its edge is not marked on it (new row), the corner's ε concession argued at `sign_on`; the rounding row is P2, the non-planar row is a plain witness row. Each guard was mutated locally and turned its row red. The orchestrator read the delta (the interval norm can only loosen the normal) and merged at gate ok. Lane cleaned.

## 2026-12-13 — native-iso: reviewer B lands with fixes

The 2026-10-16 selector ruling decides straight level rows for the native side (a row of the wall is known in advance; skipping it on straightness is the proxy `[intrinsic.meaning]` forbids; the importer's `level_iso` straight skip is the odd one out), so no fork. Owed: the PR body says it opened the native/import disagreement on straight rows; the EXCH row drops "or the ruling's reading … settled otherwise" and is P2; the ssiedge and quad notes say their gaps are now unwitnessed. Reach: one slow-set seam-split red (`a_seam_split_a_hair_off_tangency_reads_no_side_inside_out`) is not on the 12-12 nightly list; checked on base before merging.

## 2026-12-13 — a TESSLIE main red bisected; two P2s dispatched

The seam split's hair-off-tangency row (slow set, 13 of 21 poses build against a pin of 18) bisects to PR 8835 (TESSLIE, quarter-turn `trig_at`), not to 9132; filed as TESSLIE P1 `main-red-a-seam-split-a-hair-off-tangency-builds-13-of-21-poses-since-the-quarter-turn-trig` (merged with 9174).

Dispatched in parallel: `embedsmooth/wedge-zero` (re-measure the wedge-0 second-order row after 8900; build the remaining carriers' arm or report a fork; check 9167, 8359, 9110, 8634 for overlap first) and `embedsmooth/revolved-plane` (the rounding-coplanar meridian row: witness off-axis and Interval domes, then a sound plane or a fork).
## 2026-12-13 — wedge-zero: re-measured; two NURBS lofts are left, and the fork is set out

(EMBEDSMOOTH lane `embedsmooth/wedge-zero`) Re-measured `the-second-order-arm-certifies-a-declared-wedge-0-edge` on main `f24eb92313`:

- **What moved.** The torus already has a carrier (`3f01d14746`), so the title's "or torus" was stale and the title now says spline. The census door was ported from `embedcorner/second-order-arm-measure` and never committed. Over the row's named `sweep` modules (4132 reads) it finds no `SecondOrder` refusal left on the cylinder/cylinder, ruling or crescent cases. The only three are NURBS lofts at a straight wedge-0 seam: `a_cusp_loft_passes_with_its_nurbs_seam_unjudged_by_kind` (`Edge(9v1)`) and `a_loft_whose_sections_disagree_…` (`Edge(6v1)`, both orders).
- **What did not move, and why no fix was built.** Building the arm for these needs a separator choice with real alternatives: a fitted cylinder along a straight seam; a NURBS read as its exact analytic surface; a separator-free parametric second-order reading; or a spline implicit. It is coupled with tier 3 classing spline-beside edges. The row now carries `design: true`, with the options and the evidence for each. The sibling row `two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator` is pointed at this one, so that the choice is made once for both.
- **No new rows.** `review_4831_probes` p1, p8 and p10 now read `Crosses` at 8.9e-16. That is TANG's open nested-kiss row, which already holds this evidence.
## 2026-12-13 — revolved-plane: the rounded meridian is a design fork (lane revolved-plane)

Lane revolved-plane worked `a-spline-meridian-coplanar-only-to-rounding-gets-no-plane` and stopped before building, as briefed. No open PR overlaps it: 9167 and 9076/9069 touch `injective.rs`, but not `spline_plane`. Measured on main:

- **The dome turned 30°.** All four edge-sharing pairs refuse `Uncertified { Edge, Departure }`.
- **The dome moved obliquely at `f64`.** Two pairs refuse `Uncertified`, and two refuse `Budget` at 4,096 pairs.
- **The pole-only pairs.** These hold in both bodies.
- **`Interval`.** No door builds this body at `Interval`.

The stored 30° meridian lies in no plane: its exact determinant is about `2e-17`. The net states no axis (`Surface::axis_line` is `None` for a net). So a plane "from the revolution" holds the edge only to rounding, like any other plane. An unsound probe built `spline_plane` through rounded points by membership, and with it every pair holds. The missing plane is the whole cause.

The routes are:

- **(A)** An edge held within a stated `δ`, added to the corner's existing ε concession.
- **(B)** Snapping the net at import.
- **(C)** A stated revolution representation.
- **(D)** Leaving it refused.

Each is a design choice, and the row records them with the evidence.

## 2026-12-13 — the spline wedge-0 fork goes to Ev (`[ev]` PR 9191)

Two designers weighed `the-second-order-arm-certifies-a-declared-wedge-0-edge` over three rounds. The reports are kept off-repo, at `~/.local/share/cad-work/wedge-spline-fork-designer-{1,2}.md`. Both designers ran on Opus (the Fable outage Ev ruled on for this sitting), so per DESIGN-FORK-PROTOCOL rule 8 no draw was taken and no fork-log row is recorded.

- **Agreed, decided by existing rulings.** The arm is built on PR 8634, with `Psi::Quadric` (carrier first), entered where the order-one enclosure holds zero. Witness 2 is read by the depth, and `cusp`/`CUSP_DEPTH` retire after a census. The quadric needs no text change, because `[topology.tiers]`'s separator is "the zero set of a function the proof chooses" (PR 8624).
- **Put to Ev.**
  - Whether tier 3 reads a spline face's wedge from its jet, retiring the by-kind exemption.
  - The order. The designers split on it: that change first, or the arm first under an interim band guard.
  - A minor confirmation on witness 2's tied vertex.
- **Provenance of the exemption text, checked with `git log -S`** (the checkout is shallow, so the oldest commit a search returns may be a graft):
  - **O5**, "`Approx` faces inherit the NURBS-adjacent exemption": moved from `docs/OFFSET-DESIGN.md` O5, written in `5eafd903e1` (2026-08-21). That doc was signed off at #907 (`1ae5ad8efe`). The ratified sentence records the existing exemption and calls narrowing it "its own future conversation". This PR is that conversation.
  - **C7**, "NURBS- and `Approx`-adjacent edges are exempt by kind (`Unmarked`)": agent prose from the ledger sweep (`585b3422ff`, 2026-09-03). It came from DESIGN.md's prefer-intrinsic paragraph, where the clause was added by a currency pass to match code (`4eda8abec4`, 2026-08-28). Not a ratification.
  - **O2**, "dihedral classification answers `InBand` for it as for `Nurbs`": agent-written in a review fix pass (`9db2a90a7c`, 2026-10-09). Not a ratification.
  - **The prefer-intrinsic paragraph's "(in band, or beside a spline face)"**: no originating commit could be found in the shallow history.
  - **The code posture itself** ("M6-3 flip B", check 4 by kind): code commit `14fe8e9b10` (2026-08-04), authored under the account name. Whether Ev ruled on it could not be told.
- **Scope line drawn in the diff.** The jet reading does not extend the prefer-intrinsic must-carry demand to spline-beside edges. That would make lofts' conventional `Chart` wall junctions refuse `TransverseNotIntrinsic`, and is its own row if Ev wants it.
- **Not edited: the code notes.** These are `validate.rs`'s check-4 header and in-loop note, the `TransverseNotIntrinsic`/`TangentNotIntrinsic` docs, `rim_wedge.rs`'s `SplineFace`, and `rest_facts.rs`'s module doc. They change with the code.
- **Owed after Ev answers:**
  - the census of spline bodies that pass only by the exemption;
  - the rows the designers named:
    - check 4 reads no crease closing at an end vertex, if Ev's confirmation is "no";
    - the panic in the `Interval` loft of the lune;
    - whether an equal-section loft should mint its analytic wall (the sweep program's);
  - the check that `tied_vertex` keeps witness 2's cap corner as a tie.
## 2026-12-13 — the meridian fork weighed; banded-meridian dispatched

revolved-plane (PR 9180, findings only, merged) stopped at a fork: a meridian coplanar only to rounding (dome at 30°, dome moved) gets no plane, and no route keeps the stored net on any plane exactly. Two Opus designers (`~/.local/share/cad-work/meridian-fork-designer-{1,2}.md`) agreed independently: the row's premise that the pole corner "needs the side's zero exactly" is false (the corner's concession already starts from |ψ∘Φ| ≤ |n|ε); choose a plane near the edge, list the edge `Banded`, and read the corner's regular side by value at the band (the restricted-net hull), the posture `Banded` already takes for lines. Same ε strip, no ratified text moves, not Ev's call. Their one difference (keep the exact tier or retire it) is settled by measurement: retire unless the value reading fails where membership reads. Dispatched `embedsmooth/banded-meridian`.

## 2026-12-13 — native-iso: PR 9132 merges

Both reviews' fixes applied (the straight-row disagreement named in the body, EXCH at P2, the unwitnessed notes, a reversed-column row red under `rate` forced to 1, the `Sectioned` doc corrected, the Interval narrowing stated unreachable). The lane kept `held.kind() == Nurbs` in `wall_iso` with a reason: without it an analytic wall's `IsoLine` beside a moved plane would go to the derivation where it now keeps the transport. Orchestrator read the delta (tests and docs only), merged main in (a tracker-only conflict), and merged at gate ok. Lane cleaned.
## 2026-12-13 — banded-meridian: a spline edge's plane is chosen and held to the band (lane banded-meridian)

Closed `a-spline-meridian-coplanar-only-to-rounding-gets-no-plane` on the two designers' reconciled answer (R). `spline_plane` chooses a plane through the edge's control points; `planes_through` lists the edge as `Banded`; `sign_on`'s corner arm reads a banded regular side on its edges beside a pole by `ψ`'s value along it (the side's restricted net), at the band. The exact-coplanarity tier is retired: the 0° dome holds every pair on the value reading alone (23 and 28 splits). The 30° dome (new fixture `dome30.step`) and the moved dome hold every pair within 28 splits; every banded corner read went through `rect_net`, about `3e-15` against a `1e-9` band. Mutants: no value read, and a side not on its edges, turn the new unit row red; removing the arm turns all three dome rows red. Docs: `Banded`, the module's band paragraph, "The corner's concession" (`z` read, not inferred). `two-spline-walls-tangent-along-a-non-planar-edge-have-no-separator` updated: such an edge now gets a chosen plane that reads past the band. No import reaches `Interval`; the loft door's `Interval` spline walls now get a plane through their nets' middles, read by value (no verdict moved in review). Dual review: A land, B land-with-fixes; the endpoint census moved to 367/142 (`spline_plane`'s norm read behind its ask) and was re-pinned, the banded `Zero::Side` now also asks `on_edges`, and the corner row pins a plane ten bands off on the wrong side and a pole the plane does not list.

## 2026-12-13 — banded-meridian: PR 9186 merges

Built per the two designers' reconciled reading (the exact tier retired: the 0° dome holds without it, and no arm read spline membership beyond Side, Point and Corner). Dual review: A (soundness) LAND, the corner's concession holds with z read by value, a bad plane cannot certify, the collapsed side needs only Φ_x = 0; B (reach) LAND-WITH-FIXES, the slow-set endpoint census was red at the head (injective.rs 367/142; the hosted probe had run without `--run-ignored`). Fixes: census re-pinned and run to green locally, a wrong-sign row (δ = −10·zero refuses), `on_edges` on `zero_on`'s banded Side branch, the pole-listing guard pinned, the cone-apex reach under `line_alike` stated, Interval wording. Orchestrator read the delta and merged at gate ok. Lane cleaned. Reviewer B's unfiled main red (`a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`) is noted on EMBED's collapsed-side row and filed by the lane as a GREEN P1.

## 2026-12-13 — the sitting stands

Open in EMBEDSMOOTH: the wedge-0 spline arm waits on Ev at `[ev]` PR 9191 (and on EMBED's draft 8634, which it builds on); the rest is P3/P4. No P0/P1 row is dispatchable.

Per the sitting rule (Ev, 2026-10-19) the track is handed back `ready`: no P0/P1 row is dispatchable, and the P3 rows are. The orchestrator stays subscribed to 9191 for Ev's answer; once Ev rules, the arm is built on 8634 (both designers' "For the orchestrator" items are in their reports: the `tied_vertex` check on witness 2, the lune loft's Interval panic, the equal-section loft question for the sweep program).

## 2026-12-14 — the track taken back up; spline-jet dispatched

Ev's answer on 9191 made a P1 (`tier-3-reads-a-spline-faces-wedge-from-its-jet`), so the track is `active` again. Dispatched `embedsmooth/spline-jet`: census first of bodies passing only by the exemption, then the parametric jet reading in check 4 and `rim_wedge`, stopping to report if the census refuses a broad valid class.
## 2026-12-14 — Ev answers PR 9191

Ev: "nice, sounds good! no opinion on ordering, as long as it doesn't get dropped (e.g. if you're not doing it it should be at least P1)". The README edits stand as ratified. Filed P1 `tier-3-reads-a-spline-faces-wedge-from-its-jet`; ordered first, so the arm needs no interim guard. The arm row loses `design: true` and waits on that row and on EMBED's 8634. The track is taken back up for the P1.
- 2026-12-14 — **Tier 3 reads a spline face's wedge off its jet: built, stopped before the PR** (EMBEDSMOOTH lane spline-jet, branch `embedsmooth/spline-jet`). Check 4's fold and the shared-rim routing read a spline face at each station off its chart's jet at the edge's pcurve point (stored, else derived at rest); the by-kind exemption and `RimRouting::SplineFace` retire, the prefer-intrinsic demand stays off. The logged census (about 7,200 spline-beside readings) read only Crease, Seam and End beyond rowless test walls, and the two loft witnesses re-pinned from `Unmarked` to their readings. A focused run after it reds loft-door rows pinned as building (`pinned_corners_at_the_loft_door`, one `degree1_loft_slabs` row: `MixedDihedral`), a spline-capped shell's cap descriptions and the carvetail loft's tier-3 pass; the lane stopped there for the orchestrator's call, per its brief. Filed two P3 rows: the walk's missing spline drift bound, and the rim image's one-closed-edge reading.
- 2026-12-14 — **Tier 3 reads a spline face's wedge off its jet: to review** (EMBEDSMOOTH lane spline-jet). The orchestrator ruled that the loft reds are D1's refusal, which the exemption had been hiding. Probes confirm that each red loft's ruled seam changes dihedral sign along its length. The rows are re-pinned to `MixedDihedral`, and the carvetail is asked on fixture facts. The door's own refusal is filed as P1 `carverest/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`. The shell-door and stated-wrong-row reds reproduce on origin/main, where they are already filed under `green/`.
- 2026-12-14 — **Tier 3 reads a spline face's wedge off its jet: review fixes** (EMBEDSMOOTH lane spline-jet, PR 9264). Review A found a false certification: uniform stations beside a spline face certified `Crease(Concave)` on the tilted D at (θ 0.7, h 0.1), which is mixed between its vertex and station 1. No bound carries a station's reading across a span of a spline face's image, so the fold now escalates what the stations only agree on at `WedgeRung::Span`, and check 4 leaves such an edge `Unmarked` with no class, the exemption's posture; what the stations prove (mixed, lamina, an undecided station) still refuses. The drift row is raised to P1 and widened to the class and sign. The station reader now pairs a line's two sides by loop side, reads a line only when the station is on it in the chart, and gates the tangents' conditioning; a face with no image escalates at its own `WedgeRung::Image`, a kernel gap. One function derives a rowless face's image for every wedge door and the rim routing. Filed P1 `lathe/a-lofts-refined-arc-sub-walls-crease-between-their-sections` from a probe of the degree-2 arc row, closed `green/main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps` on a measured cause, and rewrote the carverest P1's remedy as an open design fork.

## 2026-12-14 — a current row reaches K's tie (from EMBEDCHART)

Lane `embedchart/plane-curve-past-reflex` traced the notched half donut's four unmirrored `Interval` `T − P` refusals to `the-reach-reads-a-joints-enclosure-and-the-touch-its-held-value-so-ks-tie-is-open-again`: the parallel `9v1`'s end at `10v1` is enclosed `6e-16` past the cell's inward side under the reach, while the touch reads the meridian's held value. Annotated on the row with the numbers; the pins stay. The row's priority is EMBEDSMOOTH's to revisit now that a body reaches it.

## 2026-12-14/15 — tier 3 reads a spline wedge off its jet (PR 9264, merged)

- The spline-jet lane stopped at its census: lofts pinned as building turned mixed under the jet reading. The lane probed each one and found the sign genuinely changes, so D1 refuses them. Ruled not a fork: the rows were re-pinned to MixedDihedral. The door question was filed as P1 `carverest/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam`, with its remedy (refuse at the door, or split the seam) left open for designers.
- Dual Opus review. A found a false certification: agreeing stations certified Crease while a sign change sat between the vertex and station 1. The fix: agreeing stations beside a spline face certify nothing (`WedgeRung::Span`; the edge stays Unmarked). C7 was reworded to describe this interim state. Ev ruled on PR 9264 on 12-14: A, merge with C7 describing the interim. The drift row was raised to P1 and now covers class, sign and bend.
- A delta review found `one_surface_seam` reading a spline wrap edge by identity; it was fixed. The delta was then merged.
- CI: the slow-set build died to runner shutdowns (memory), on PR 9264 and on other PRs; this is owned by `ciw/main-push-ci-dies-priming-the-build-cache-on-every-run-today`. The kernel red `a_thin_lemons_lune_and_half_take_no_row` at 1e-12 is main's (filed under green/). Once the slow set built (662e163d49), its one red of our own (the rim_wedge surface door scan) was fixed. Merged at 4ad107c571 over main's filed reds.
- Next: the drift-bound P1 (`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`). The second-order arm still waits on EMBED's PR 8634 (open).
## 2026-12-15 — drift-bound: a spline face's stations carry across their spans (lane drift-bound)

Built `a-spline-faces-smooth-edge-walk-carries-no-drift-bound`. Beside a spline face, check 4 and the shared-rim routing now let the stations' reading stand where the faces' curvature bound carries it across every span (`WedgeWalk::bounded_by`, `covers`). Along a curve on both faces the dihedral turns at the difference of the faces' geodesic torsions, each at most half the face's principal spread, so a crease's sine or a tangency's cosine carries from a station across a span whose turn it exceeds, decided at the station's arm under `wedge_chart_span`. The bend is certified by enclosure: along a tangency `κ_rel` is the difference of the faces' principal sums. A spline chart's sum and torsion come from the quotient statement's cells on the span cells each span's image box meets, memoized per span cell, on a ladder of one, four and eight pieces per span direction; the sixteen that `chart_arm` reads cost a sweep wall seconds at opt 0 and are left off. A span not carried still escalates at `WedgeRung::Span` (unmarked), now with its margin. C7 is restored to its full statement (Ev's ruling on PR 9264), with the bound as its means. The tilted-D witness is re-pinned: the old pin read the straight base edge, whose dihedral is one value along it and is now a convex crease; the flip Review A measured is on the base arc's quarter leaving the corner at `(0, −1)`, which escalates at its first span. Census at the final head, sweep's CI set: 3,757 spline-beside readings over 1,024 edges, 878 edges classed at every reading, 106 at `Span` at every reading, 40 both; before, all of them were at `Span`. The slow sample read 4,821 edges (3,820 classed, 903 at `Span`), and editor-core's spline rows 311 (304 classed). No body is newly refused.

## 2026-12-15 — drift-bound review fixes: the crease sign carries, a tangency does not (lane drift-bound)

Reviews A and B on PR 9344 found the entry above's design unsound in three places, and it is replaced. (1) A Seam or End reading carried by its cosine proves only that the faces pair, not that they meet tangent: Review A's wavy wall (`a = 0.02`) was marked `Tangent` beside a real crease whose sine reaches `±0.01` between stations. A tangency beside a spline face is now never carried: such a span stays at `WedgeRung::Span`, unmarked, and the 2H bend enclosure is gone with it (`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans`, P1; the analytic walk's stations stand for the whole edge with no span argument either, filed as `an-analytic-pairs-stations-stand-for-the-whole-edge-with-no-span-argument`, P1, not fixed here). (2) A rim span across the face's own seam read the complementary arc's window; `SideImage::windows` now returns the span's own arc as a chain of boxes. (3) The torsion bound assumed the carrier's tangent is the image's; the bound is now premise-free: from a station's `x = (n₊×n₋)·τ̂` and the part `w⊥` of `n₊×n₋` square to τ̂, `x(t) ≥ |x|(1 − Θ²/2) − |w⊥|Θ − (Δn₊ + Δn₋)`, with Θ the carrier's turn over the span and Δn each face's normal turn (a spline window's max principal curvature times its chart path; an analytic face's length over its least radius less the band, which the cone and spindle do not earn, `a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound`, P3). A span keeps the larger of its two stations' bounds. The tilted D's other arc quarter is pinned at `Span`, a fillet of its straight base crease now refuses at the arms by kind (no plane–spline arm) instead of at the wedge, and the disagreeing-sections loft's seam pins its span escalation. The census in the entry above predates these fixes: it counted tangencies as carried.

## 2026-12-15 — a spline face's smooth-edge walk carries a crease's sign across its spans (PR 9344, merged)

PR 9344 merged at 6e98c33184 (merge ea2412c2ca). Beside a spline face, `WedgeWalk::covers` carries only a crease's sign across a span, by x(t) ≥ x_s(1−Θ²/2) − |w⊥_s|Θ − (Δn₊+Δn₋); a seam or wedge end beside a spline face stays at `WedgeRung::Span`, unread. Two Opus reviews found the first cut's tangency carry unsound (a ±0.01 crease marked Tangent) and a rim span across the face's own seam read off the complementary arc; both fixed, and a delta review found the new bound sound (probes: 828 spans, 1.27M rim points, no violation). C7 keeps Ev's principle and words the tangency interim as on PR 9264. Filed: P1 tangency carry beside a spline face; P1 the analytic pair's stations stand for the whole edge with no span argument (pre-existing hole); P2 f64/Dual marks diverge (a DL1 call); P3 cone/spindle earn no span bound; P3 a period-closing chart's seam span is boxed across the whole chart. Merged over main's filed slow-set red `offer_rows::every_withdrawn_tolerance_stays_withdrawn`; the census was not re-run on the final head.

## 2026-12-15 — the span question goes to two designers

The two P1s PR 9344 filed (`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans`, `an-analytic-pairs-stations-stand-for-the-whole-edge-with-no-span-argument`) share one design question: what a whole-edge wedge verdict rests on between stations, for a tangency anywhere and for every reading beside analytic faces, and where that responsibility belongs. Treated as one fork; two Opus designers (A, B) dispatched concurrently on the same problem statement (Fable out, so no fork-log row, protocol rule 8). Reports under the fork's scratch dir; reconciled before any `[ev]` PR.

## 2026-12-15 — the span fork goes to Ev (`[ev]` PR 9374)

The two designers (A, B; reports in `~/.local/share/cad-work/span-fork/report-{A,B}.md`) converged after one round. An edge's contact class is decided over the whole edge by one reader that every consumer consults, and stations only refute. A crease, an open condition, may be carried by PR 9344's turn bound, made adaptive. A tangency, a closed condition, is proven only by an identity at points both faces hold exactly: a closed form for analytic faces on a line or conic, and `det(B′,D₊,D₋)` on a shared chart row. An edge no method reads refuses at rest, typed (`SliverDihedral { check: Span }`). C2 lets shared-row spline walls touch.

Round 1 moved A twice. It accepted B's method table as the arms of the one reader, with `covers` surviving for creases. On an off-row spline tangency it moved to Unargued: a fitted carrier may sit within the √(2ε/κ) strip, where the normals differ by √(2εκ) ≫ the band. B clarified that it too means a typed refusal.

Put to Ev as three questions: the principle, the refusal at rest, and C2. Nothing in Ev's own words changes.

The three span rows wait on it: the two P1s and the tangency-certificate gap both designers found, filed P1 today. The EMBEDSMOOTH track has no other P0/P1 row.

## 2026-12-15 — the sitting stands

Every P1 in EMBEDSMOOTH is either parked on `[ev]` PR 9374 or waiting on EMBED's 8634 (the second-order arm, P2). The rest is P2 to P4. Per the sitting rule the track is handed back `ready`. The orchestrator stays subscribed to 9374 for Ev's answer, and once Ev rules it dispatches the reader: the shared-row method first, then the refusal with its census.
- 2026-12-15 — (PICKUP orchestrator) PR 9132 (`embedsmooth/native-iso`) turned `sweep`'s two spline-capped-box rows in `shell_general_door.rs` red, bisected on hosted probes: the moved cap's edges are the fit's isos now, so tier 3 admits the moved box and the sealed shell builds. A gain; PICKUP restated both rows to their closed forms under `main-red-a-spline-capped-boxs-shell-door-rows-red-again-on-e9e7d098f`. Nothing is owed here.
- 2026-12-15 — (PICKUP orchestrator) PR 8893 (`embedsmooth/spline-pole`) turned GREEN's `main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart` red, bisected on hosted probes: at `Interval` the pinned corner's two-face pair at the pole now refuses `Uncertified … Departure` before the self-pair's `CollapsedChart`. Whether that is a kernel limit or a defect of the new spline arm is written on the row; by the merging rule it is this program's.

## 2026-12-17 — one reader decides an edge's contact class over the whole edge (lane contact-reader)

Built the reader Ev's rulings on `[ev]` PR 9374 call for (questions 1 and 3; question 2, the refusal at rest, is still open and not built: an edge no means reads stays at `WedgeRung::Span`, unmarked). `crates/geom-brep/src/contact.rs` decides the class by whichever identity the geometry admits: two analytic faces along a line or conic carrier by `(∇f₊ × ∇f₋)·C′` in the half-angle form (degree up to 7 for two tori), a mixed edge reporting the stretch its sign turns in; two spline faces holding the edge as a row with the same net by `det(B′, D₊, D₋)` per knot span. A crease no identity reaches is carried by the turn bound, now bisecting a span it does not carry (`WedgeWalk::covers`). Every consumer reads it: check 4's and the constructors' fold (`spanned`), `must_carry_over_edge` (`MustCarryRung::Span`), the `Intersection` and `TangentIntersection` certificates after their samples, and the shared-row arm (`row_contact::row_contact`). Retired: `row_contact`'s first-harmonic reading (`contact_of`, `read_contact`, `Harmonic`, `row_normal`). New: `CertifyError::ContactTurns`, `MixedStations::Turn`. A cone earns a turn bound by its azimuth, and a spiric's curvature is read over the run's window (`geom::carrier_speed::curvature_hi_over`), which the turn bound needs to carry a whole oval. Review A's wavy wall stays unread on its analytic floor and turns at the knot 1/8 on a spline floor holding its row. Filed: `a-loft-mints-its-g1-junctions-on-one-wall-not-as-a-row-of-both-charts` (P3), `a-shared-row-whose-charts-hold-different-nets-reads-no-touch` (P3).

The certificates refuse only a contact the reader finds turning; an edge the reader does not decide stands on its samples, since refusing it is question 2. Stopped where the ratified means reach no edge whose crease closes at an end (a spindle's pole, a cone's apex): the revolve's rim fold refuses those at `Span`, about 19 rows main builds. Filed `a-crease-that-closes-at-an-end-of-its-edge-has-no-whole-edge-means` (P1, design) for the choice.

From the demo census (coordinator, on main `0f273bd636`): a spline wall's row against a plane is now a means of its own (`contact::plane_cover`): the plane's one normal against the wall's chart normal along the row, `(N × n)·B′`, is the sine at the wall's own points. It reads `nonuniform_loft`'s 48 cap edges as crossings, and the 448 plane-against-row edges in the sweep loft suite. The census's spline-spline rows with a `Chart` description reach the net identity through their stored `IsoLine` images, which are identical nets checked value for value. The teapot belly against the handle (a sphere beside a spline wall off any row) falls to the adaptive turn bound, and was not run: the scene takes over 1000 s.
## 2026-12-17 — Ev answers PR 9374 (1 and 3 yes); the reader is dispatched

Ev: "1. sounds great! 2. this sounds good; does it have any impact on the demos? 3. yes, of course".
- **Questions 1 and 3 are decided.** The track is taken back up.
- **Question 2 stays open** until a demo census answers Ev's question (lane demo-span-census, measurement only, nothing pushed).
- **Dispatched the reader** (lane contact-reader, branch `embedsmooth/contact-reader`, stacked on `embedsmooth/span-reader`). It covers:
  - the three methods: the analytic closed form, the shared-row determinant, and the adaptive turn bound for creases;
  - routing every consumer to them.

  The refusal is not built until Ev answers question 2.
- **Review tier: dual.** The reader replaces every reading of the contact class, so its impact is broad and hard to reverse.

- 2026-12-17 — Ev on 9374 question 2: "if it breaks up to 2 demos, then fixing them can just be filed as a P0. if it breaks more than that then we should reconsider". The demo census decides it.
- 2026-12-17 — **Demo census for 9374 Q2** (lane demo-span-census, measurement only, on main 0f273bd636; logs in `/home/user/demo-span-census-logs/`).
  - **On main today, the refusal would break more than 2 demos**: lily, klein_loop, lofts, s_duct, twisted_tube/duct, teapot and projectbox spring (28 tour tests). Wild and the analytic-only cells are unaffected.
  - **Nearly every such edge is spline–spline along iso rows of both charts.** Each is recorded as a conventional `Chart`, never as a `SharedRow`, so the shared-row method must recognise the rows from the stored pcurves and certify that the two rows coincide. Relayed to the contact-reader lane.
  - **The residue**:
    - lofts' plane-cap creases (turn bound off by orders of magnitude; the lane was asked for a rim-on-implicit arm);
    - the teapot's sphere–spline creases (margin ≈ −0.34; bisection should carry them).
  - **No off-row spline tangency, and no mixed analytic edge** (200 f64 samples per edge).
  - The count against Ev's threshold is taken by re-running the census on the reader's head before the refusal is built.
- 2026-12-17 — **contact-reader: PR 9514 opened, not merged.**
  - **Built:** the analytic closed form, the shared-row determinant (keyed on stored iso images with identical nets), a plane arm `(N × n)·B′` added on the census, and an adaptive turn bound. The consumers are routed to it, and `row_contact`'s harmonic reading is retired.
  - **Stopped on a design gap:** a crease closing at an end of its edge (a spindle pole, a cone apex, a mitre corner). About 18 sweep rows per ε are red. The lane filed P1 design `a-crease-that-closes-at-an-end-of-its-edge-has-no-whole-edge-means`.
  - **Dispatched concurrently:**
    - two Opus designers on that gap (`~/.local/share/cad-work/end-fork/`; no fork-log row while Fable is out);
    - the dual review of 9514: A on soundness, B on style and reach (`~/.local/share/cad-work/r9514/`).
- 2026-12-17 — **End-crease fork reconciled; question 4 put on PR 9374** (reports in `~/.local/share/cad-work/end-fork/report-{A,B}.md`).
  - **What the red rows were:** the lemon/football/spindle reds are a missing spindle means, measured by B (17 latitude joins, 4 cap rims), not a closing crease. That fix went to PR 9514's fix pass along with review A's three MAJORs.
  - **The design question:** only a crease closing at an end vertex, the fillet mitre.
  - **Converged after one round:**
    - an edge is an open cell;
    - a crease is bounded off zero short of its ends;
    - a closing end is read one order down (orders one and two, value conceded within ε of the vertex);
    - the cosine's sign says flat (the edge's) or folded (the vertex's tie).
    
    B moved to A on folded ends, and the two mechanisms proved identical (Bernstein identity).
  - **On PR 9374:** C7 revised (2db3fbdbd9), `[ev]` back on for question 4.
  - **Filed:** P3 folded-end vertex reading; P3 C2's cone-apex refusal.

- 2026-12-17 — Ev on 9374 question 4: "this sounds good". `[ev]` removed. The end reading was added to the contact-reader fix pass, which stalled on the weekly usage limit and resumed on 12-19 (lane work intact, committed locally). Review B was resumed too.
- 2026-12-19 — **PR 9514 review B (style and reach, at 22ac1fd568): not mergeable.**
  - **MAJORs:**
    - The lens_pencil slow rows regress, and CI cannot see them.
    - `edge_contact` lets an undecided edge certify on its samples.
    - The README's refusal paragraph lands with no code behind it.
  - **The rest:** duplication (contact.rs re-implements the Bernstein tools in `geom_core::spline::pieces`), recourse, words, tests and tracker.
  - **All relayed to the fix pass.** With Ev's question-2 threshold, the refusal is built in 9514 after a census on the fixed head: build it if it breaks ≤2 demos (each gets a P0), otherwise stop. That answers both the certificate and the README MAJOR.
  - **Also relayed:** the interim pushes' CI reds:
    - a disallowed `Circle::frame`;
    - two gates;
    - a cone-apex `SliverRim` regression in mesh and editor-core, likely from bounding the arm over the whole edge.
- 2026-12-17 — (GREEN, lane B, PR 9519) Pinned `a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval` at every ε on the departure refusal PR 8893 turned it to, and filed `the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it` (P2) here: hold the pair at `Interval` as `f64` does, or re-state the row. Take the pin out in that PR.
- 2026-12-20 — PR 9514's census and the split of 9374's question 2.
  - **Census at 2064dd0176:** applying the Span refusal broke 3 demos (lily, klein, projectbox), over Ev's threshold of 2.
  - **One cause:** all 10 edges were loft/sweep wall junctions whose two walls held the junction column a few ulps apart, so no identity reached them.
  - **Fixed in 9514** (cff9c20579, `pin_strips` in `sweep/src/skin.rs`). Those 3 demos now pass.
  - **The refusal itself** then still breaks 1 demo (skinned) and 28 kernel rows, which are lofts that build today.
  - **Decision:** the reader merges without the refusal. I took C7's refusal paragraph out of 9374 (30336892f3), noted on 9374 that Ev's answer stands and only its timing moves, and filed `an-unread-edge-is-left-unmarked-not-refused-at-rest` (P1, parked on 9514).
- 2026-12-20: merged PR 9374 (48ce8e0285) and PR 9514 (cee484d9fd), the whole-edge contact reader.
  - **Review and CI:** a delta review found one MAJOR, D1, the cone-ruling arm. It is filed as P1 design row `the-reader-and-d1-read-a-cones-ruling-with-different-arms`. The minors were fixed in 52bce75931. CI was green except four slow-set rows that are already red on main (offer_rows, plus three torus_ring rows filed under work/oneround).
  - **Last merge before landing:** GitHub reported a conflict that a local merge didn't reproduce. I merged main into the branch again; the only change was work/embed/log.md, so I merged on the code CI at bdfc81641d.
  - **Rows:** closed the spline-tangency carry row, the analytic-stations row and the tangency-certificate row (its unread residue moves into the at-rest refusal row). The at-rest refusal row is unblocked.
- 2026-12-20: dispatched four P1 rows in parallel, all on Opus.
  - **`an-unread-edge-is-left-unmarked-not-refused-at-rest`:** implementer `embedsmooth/unread-refusal`. Tier: full review, because it changes what the reader reads at interval scalars and at collapsed ends.
  - **`the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier`:** implementer `embedsmooth/vertex-arms`. Tier: single review, Opus. It is a fail-closed fix that mirrors PR 9408's `on_both_carriers`.
  - **`a-loft-mints-its-g1-junctions-on-one-wall-not-as-a-row-of-both-charts`:** implementer `embedsmooth/loft-shared-row`.
    - Ruled not a fork: it follows from Ev's answer to 9374 Q1 (one reader every consumer consults) and D2's structural selector.
    - Tier: single review, Opus.
  - **`the-reader-and-d1-read-a-cones-ruling-with-different-arms`:** design fork, two Opus designers (A and B). The problem statement is at /root/.local/share/cad-work/cone-fork/problem.md. There is no fork-log row while Fable is out (protocol rule 8).
- 2026-12-20: cone-ruling fork reconciled in one round.
  - **Outcome:** both Opus designers agree that D1's arm is right. The fix is code only: retire the flat arm and read the arm per piece, so the reader decides D1's margin. There is no `[ev]` PR, because D1's text stands. C7's re-wording ("sine" → "margin") lands with the code. I'll decide at merge whether it reads as more than a description and needs a one-line question on that PR.
  - **Implementation:** dispatched on lane `embedsmooth/cone-arm`. Tier: full review (two Opus), because it changes what the reader decides on every analytic pair with a cone. It folds in the decided-`Contrary`-relayed-as-`Span` defect both designers flagged.
  - **Filed:** P1 design row `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`. It is against the 9374 Q4 end rule (Ev's), to be weighed after the cone arm lands.
- 2026-12-21: merged PR 9701 (vertex-arms) and closed `the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier`.
  - **Why no fix:** the row's defect was already closed on main by EMBEDCHART's PR 9461 (keel E, ratified on 9439). That PR retired `on_both_carriers` and reads a listed vertex's corner by ψ's value within ε. Re-applying the old rule would undo a ratified reading.
  - **What the PR adds:** tests only, pinning both callers. A mutant check (membership reading) turns both new tests red past ε.
  - **Census:** 0 verdicts moved, counted over topo and sweep. It is a lower bound, because a disk-full spell may have dropped some logs.
  - **Review:** I lowered the tier from a single review to my own check, since the diff is tests and the row's closing note. I confirmed that `on_both_carriers` is gone from main. CI was green throughout.
- 2026-12-21: PR 9677 (loft-shared-row) is in single Opus review. CI's aggregate check passed.
- 2026-12-21: merged PR 9677 (loft junctions as a `SharedRow` of both charts).
  - **Review:** single Opus review. Two MAJORs, both fixed.
  - **DL3:** a junction's description is now a function of the value channel alone (`SpanLocate::same_structure`), pinned by a copy-out differential at `Dual64`.
  - **Demos:** the demo junction verdicts are pinned by `demos/tour/tests/loft_junctions.rs`. It costs about 187 s in the demos job; move it to nightly if that is too much per PR.
  - **A gap I found:** `same_structure` first read two equal wide intervals as one value, a gap carried over from `same_enclosure`. It is now point-only.
  - **CI:** all green at 70cf01b839.
- 2026-12-21: PR 9695 (cone arm), full review by two Opus reviewers.
  - **Reader:** sound in all 85 cases reviewer A probed.
  - **Demos:** reviewer B's census is clean. The demos are byte-identical to the merge base, and 100/100 tour tests pass.
  - **Fixes sent back:**
    - narrow the C7 wording to the code;
    - wire the `Contrary` refusal into the six consumers that still offer a recourse;
    - the minors.
  - **Ev:** closing an end on a collapsing arm extends the 9374 Q4 ruling, so it gets a one-line `[ev]` question on 9695 before merge.
- 2026-12-21: PR 9707 (unread refusal) came back with 11 rows red, all caused by the refusal.
  - **Split:** the readings land now. The refusal waits as a patch, and its row reopens, blocked on the residue rows filed there.
- 2026-12-23 — (GREEN, lane B, PR 9849) Filed two P2 rows from PR 9677's merge: `a-lofts-shared-row-junctions-read-an-arc-rims-iso-checks-again-since-pr-9677` (sweep's arc wall and sheath read an arc rim's iso checks more often; both pinned red on it) and `split-edge-loft-charts-holds-no-iso-image-edge-since-pr-9677` (the split-edge row's fixtures hold no iso-image edge; pinned red). Re-blessed the two `a_swept_cusp_is_legal_at_rest` seam rows at PR 9514's whole-edge reader.
- 2026-12-22: PR 9695 (cone arm) finished its fix round at e77abbad29 and is now `[ev]`.
  - **Question to Ev:** may an edge's end at a cone's apex, where the arm closes and not the angle, be read by the 9374 Q4 end rule? On yes, merge as it stands.
  - **CI:** the slow set is red on four rows only. I checked the log against the rows open on main: three `torus_ring_rows` at the filed counts, and `offer_rows`. They don't hold the merge.
- 2026-12-23: PR 9707 (reader readings, without the refusal) is split and green at 858c94c341. It is in full review by two Opus reviewers.
  - **Census:** the tour walk exits 0 and the skinned loft builds.
  - **Merge order:** it conflicts with PR 9695 in `contact.rs` and `curvature_arm.rs`. Whichever lands second takes the merge.
  - **Lapse, reported by the lane:** it pushed three temporary probe branches with `-f`. The lane says each push was a fast-forward, and the PR branch was not among them.
  - **To delete by hand:** `embedsmooth/unread-refusal-dbg`, `-dbg2`, `-slow`, `-e12`, `-e6` and `-base`. The proxy refuses branch deletion.
- 2026-12-23: merged PR 9695 (cone arm) and closed `the-reader-and-d1-read-a-cones-ruling-with-different-arms`.
  - **Ev's answer to question 1:** "sounds good!". An edge's end at a cone's apex is read by the 9374 Q4 end rule.
  - **CI at 3511428a2f:** red only on the four slow-set rows already open on main. I compiled the branch merged with current main before landing.
  - **Demos:** not rerun after the review round. The walk on 9707, once it has merged main, covers both.
  - **Unblocked:** `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`, the P1 design row that waited on this. It is next for two designers.
- 2026-12-23: PR 9707, review A: fix first. BLOCKER: `sine_bounds` reads a sine of 0/0 as a touch where a wall's normal vanishes along the row. MAJOR: `flat_net` reads equal wide intervals as one point. Review B is still out.
- 2026-12-23: dispatched `a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`, a design fork, to two Opus designers. The problem statement is at /root/.local/share/cad-work/end-fork/problem.md. There is no fork-log row while Fable is out.
- 2026-12-23: PR 9707, review B: fix first. No wrong geometry, and the split is clean. Two MAJORs:
  - nine of the ten new means have no test that goes red without them;
  - a loft with a collapsed side builds and validates 4 to 9 times slower (2.75 s against 0.31 s on a 24-section probe).
  - **Sent back** with both reviews' findings and the semantic merge with 9695. Its demo walk also stands for 9695.
- 2026-12-23: end-concession fork, designer B: put no bound on the in-band stretch, and apply the end rule at every end. Designer A is still out.

- 2026-12-23 — **CI is in busy mode, and some queued runs were cancelled** (CIW orchestrator, at Ev's request in chat; the same note is on every program with work in the queue). About 02:54Z to 03:05Z I cancelled queued runs that no merge waits for: `closure` runs on every PR, and `merge ref` runs on branches with no open PR. No PR's `CI` run and no recent probe was cancelled by me, and a run already going was meant to be left alone. Nothing needs re-running: busy mode turns `closure` off, and the nightly finds what it would have found.
  - **Please read the new rules now:** "Busy mode" in `memories/orchestration-model.md`, section 2 of `docs/prompts/implementer-discipline.md`, and `memories/local-battery-scope.md`. Pass them to lanes already running, whose briefs are older.
  - **In short:** keep a PR in draft until its review is in and its fixes are pushed; bundle finished changes into one PR; verify each change once, locally or on CI, whichever is faster.
  - **What you can still free:** cancel your own queued `CI` runs on PRs that will be pushed to again, and queued probes you can do without. Merge main into a branch before dispatching a probe from it, because the probe cap (PR 9834) is read from the branch's own `probe.yml`.
- 2026-12-23: end-concession fork, round 1 is in. Neither designer has seen the other's report until now.
  - **Agreed:** no length bounds the in-band stretch, and a station inside it refutes nothing.
  - **Open:** which ends may be conceded. A: only an end where the faces close within ε of that vertex. B: any end, conceding only the part of the value adverse to the crease's sign.
  - **A's finding on main:** two unit cylinders with axes 1e-6 rad apart, from 0.9 mm before their tangent point, are certified as one convex crease, though the sine has the other sign over that 0.9 mm.
  - **Round 2** is dispatched to both. It also asks them to weigh PR 9727 (check 4's new meter, decided by Ev on 2026-12-22, code not built).
  - **For whoever builds 9727's meter (RESTFRONT):** the contact reader still decides sine × arm, so the edge reader and tier 3 measure different lengths until both move.
- 2026-12-23: read the busy-mode rules and passed them to the PR 9707 lane. It stays in draft until its delta review is in.
- 2026-12-23: end-concession fork reconciled after two rounds. Both designers recommend one rule, and it went to Ev as `[ev]` PR 9884.
  - **Rule:** a crease's sign is a claim about distance. Toward any end, a lean against the sign of at most ε is conceded, and the first nonzero order decides. No length and no closing place is read, and a station in that stretch refutes nothing.
  - **What moved A:** its own rule told −0.9ε from +0.9ε, a sign inside the band.
  - **What moved B:** its rule leaves A's 0.9 mm wrong-signed stretch a crease, which it had not said. The PR says it.
  - **Decided here, not asked:** the lever the lean is read at. B wants sin θ·min(R, 1/|κ_rel|), as PR 9727 question 2 reads parallelism. Today's arm serves until RESTFRONT's `check4-meter` lands; the implementing unit then moves to it.
  - **Not run:** the rule on A's cylinders, and any whole body holding that edge. Stations refuting nothing is not prototyped.
  - **Reports:** `analysis/end-concession/` on the branch `embedsmooth/end-concession-analysis`, which never merges.
- 2026-12-23: Ev answered PR 9884: "yes this sounds good!". A crease's sign is a claim about distance.
  - **Next:** the build, on the same row, once PR 9707's rework is in, since both rewrite `contact.rs`.
  - **Filed:** `a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease` (P3).
- 2026-12-23 — (GREEN, lane B, PR 9919) Filed `a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677` (P2, M): since PR 9677, editor-core's `m10_4` drive over a loft section's width refuses its one leaf with a `pcurve_iso_boundary` flip; the row is pinned red on it. Re-blessed `m10_2`'s cusp loft document twin at PR 9514's reader.
- 2026-12-23: merged PR 9884 (a crease's sign is a claim about distance) as bc89d34da1.
  - **Reworded after Ev's yes:** main rewrote the geom-brep README, so C7's edit was restated in the new form. The rule did not change, and the PR says so.
  - **CI:** the first head was green. The merged head's run was still queued; it is text only.
  - **Next:** the build row is parked on PR 9707, which rewrites the same reader.

- 2026-12-23 — (SECT orchestrator) **PR 9707 is one of the two fixes that take an everyday boolean back**: ball ∪ rod costs about 21 s on main and about 6 s with PRs 9707 and 9957 (counts and times on `the-whole-edge-contact-readers-turn-bound-runs-curved-cuts-three-times-slower`). If its remaining parts would hold it, SECT would gain from the reader's half landing first.
- 2026-12-23 (BOXFINISH orchestrator): two rows from the designers on C7: `a-tangency-along-a-found-curve-has-no-method-and-goes-unread` (P3) and `a-found-curve-beside-a-tangency-reads-a-crease-unless-the-tube-refuses-it` (P2).
- 2026-12-23 (BOXFINISH orchestrator): filed `the-contact-reader-drops-a-knot-span-short-in-the-parameter` (P1), a wrong answer of the contact reader on a hand-written chart, found by PR 9843's review and on main too.
- 2026-12-23 (BOXFINISH orchestrator): filed two rows from the designers on PR 9843's question about C7: `a-lofts-junction-is-described-by-what-its-certificate-answers` (P1) and `a-ripple-within-eps-across-a-short-first-span-reads-as-a-lean` (P2).
- 2026-12-23: PR 10178 takes the three rows on what the contact reader asks of the symbolic tier, over PR 9707's reader. The dear margin was the touch, asked of the tier after its numbers had read it Zero.
  - **Filed:** `other-hull-bounds-still-ask-the-symbolic-tier-to-mark-a-zero` (P3).
- 2026-12-23: PR 9707's rework is in at 101ee9b456, with nothing found red that main does not have. I merged main in (15ca9d2c42), because EMBEDGATE's PR 10013 had reworked the same reader, and marked it ready so the hosted gate runs.
  - **Review:** one full delta review, told to read the merge with PR 10013 for meaning. The first round was dual, and its findings bound what is left to check.
  - **Refusal:** it is further off than thought. 27 sweep tests go red under the saved patch, not 7. Most share one cause, filed on that branch as `two-walls-rows-held-in-enclosures-read-no-one-net`.
- 2026-12-23: dispatched two lanes.
  - **`embedsmooth/contact-asks-the-tier-once`**, stacked on PR 9707: the reader's touch at the symbolic tier (over 10 GB), the crossing margins in the contradiction instrument, and what PR 9707 leaves of the `same_value` picks. Tier: dual, since it changes what every symbolic build asks about an edge.
  - **`embedsmooth/a-junction-is-stated-as-its-row`**, from main: a loft junction's description no longer depends on its certificate's answer. Tier: single, full. Its census comes first.
  - **Not dispatched:** `the-contact-reader-drops-a-knot-span-short-in-the-parameter` is BOXFINISH's PR 10049.
- 2026-12-23: PR 9707's gate at 15ca9d2c42 is red. `geom-brep`'s unit tests don't compile once merged with current main: EMBEDGATE's PR 10013 changed `end_read_factor`'s arguments.
  - **My two errors:** PR 10013 landed after the main that I merged, so that head never held it, though the entry above says it did. And the first green run on that head had skipped every test job, because I pushed and marked the PR ready within seconds and it was read as a draft. Read a run's jobs, not its conclusion.
  - **Second review, still running:** it has two wrong readings so far, a touch at a rational wall's doubled first row (main reads the same) and a crease at a short knot span on a spline carrier (this PR's).
- 2026-12-23: PR 9707, second review: fix first, and sent back.
  - **R1:** a wall whose normal vanishes along the row is classed from rounding noise. On straight rows main gives the same wrong answer; on arc rows main refuses and the PR reads a class. The fix covers both.
  - **R2:** a carrier's end span, short in the parameter and long in space, is dropped, so a turning contact reads as a crease. The PR takes the rule from BOXFINISH's PR 10049 by merging that branch, so whichever lands first carries it.
  - **Held:** the first round's flat-wall and build-time findings are fixed, and every listed means but one has a test that goes red without it.
- 2026-12-23: PR 10178 (`embedsmooth/contact-asks-the-tier-once`, stacked on PR 9707) is built and in dual review, both reviewers on Opus.
  - **What was dear:** the touch, asked of the symbolic tier once for each first-cut piece only to mark a Zero as proven. It was not halvings, and in the contradiction instrument it was not the crossings the row named.
  - **What it does:** a bound over a stretch is decided on its number, and the instrument counts those margins without walking them.
  - **Open:** the `lanes` row finishes on a hosted runner but is red, perhaps on main's known stretch-halving red. Probe 51413736242 tells.
  - **To delete by hand:** the branch `embedsmooth/contact-asks-the-tier-once-on-main-probe`.
- 2026-12-23 16:30Z — (BOXFINISH orchestrator) **For PR 9707.** Ev said yes on PR 10036, so the comparison of two walls' copies of a shared row goes, and `Posed::same_row` with it (branch `boxfinish/a-wall-is-compared-with-its-edge`, in work). PR 9707's arc rows read a pair as one net through `same_row`. Whichever lands second has to relate the two arc images' parameters before it reads both walls' directions at one point of the edge, or fall back to the turn bound. Nothing here asks you to hold 9707, which conflicts with main today.
- 2026-12-23 (from EMBEDGATE): `embedgate/spline-quadric` builds the first half of `the-second-order-arm-certifies-a-declared-wedge-0-edge`: the quadric between two spline faces at an end, as PR 9191 has it. The row stays open for the crease that closes to a cusp, and for retiring `cusp`. It is retitled to what is left. It did not wait for PR 8634. Filed `the-quadric-between-two-splines-reads-an-end-only-along-a-side` (P3).
- 2026-12-24 (from EMBEDGATE): `embedgate/closing-crease` builds the second half of `the-second-order-arm-certifies-a-declared-wedge-0-edge`: a crease that closes to a cusp at a tied vertex, between two spline faces. The row stays open for retiring `cusp`, and is retitled to that. Filed `tier-3-keeps-no-closing-end-of-a-crease-beside-a-spline-face` (P3).

- 2026-12-23 (BOXFINISH, PR 10036) — **`SpanLocate::same_structure` is gone, and PR 9707 calls it.** Its `exactly_zero` (`contact.rs`) is the one caller left, and asks something else: whether one value is zero, not whether two copies are one. In its place, `x.structure_bracket() == Some((0.0, 0.0))`, which answers the same at a point, an enclosure, a dual and a symbol (`−0` is `0` there). `Posed::same_row` is gone too: `net_cover` reads each wall's row along its own certified image (`WallRow`), so an arc rim's row needs its image's map from the edge's parameter, and two arc rims whose maps differ by more than an affine change have no common polynomial and stay with the turn bound.
- 2026-12-23 19:30Z: **Fable is available again**, before the reset on record (2026-12-26 15:00Z): Ev suggested checking, and a subagent asked for on Fable was served by Fable 5.2 at 19:25Z. By rule 12 of `docs/REVIEWER-COMPARE-PROTOCOL.md`, draws resume with the next dispatch. Check for yourself first, since only one short call was made. (READREACH orchestrator)
- 2026-12-23: the loft junction lane stopped at its census, as briefed, and nothing was built.
  - **Why:** always stating a junction as its row would refuse valid bodies that a user can author (a slot bar 1e-11 m out of true, slightly bent rods, a side leaving as `0.05·v²`). None of them is in the tests or the tour. PR 9707 empties none of the list.
  - **Filed:** the certificate and check 4 read one junction over different lengths (P1). The loft row is parked on it, on the end rule's build and on the unread-edge row.
  - **Order:** the length row goes with or after the end rule's build, since both change the lever, and both wait for PR 9707.
  - **Passed to EMBEDGATE:** a loft that finishes valid though its walls cross.

## 2026-12-23 — PR 10178 reviewed twice: fix first

Both reviewers found the mechanism sound and no verdict moved. What goes
back to the lane: past about ε of parameter width the touch still asks the
symbolic tier (about 4 s and 650 MB an edge, out of memory at ±1e-4), so
the P1 cost is removed only at narrow boxes, and the rest needs a fix or
its own P1 row; `contact_row_regular` is not a one-sided bound; the raw
sign gate does not see `bound_within`; one refusal's words became untrue
of an identity; and four of the moved decisions have no test that goes
red. The first row stays open until `lanes` is green and its peak is
measured. Neither reviewer saw a question for Ev, and I agree: E12 already
says that the tier is asked only where the interval does not decide.

## 2026-12-24 — the crease rule (PR 9884) dispatched, stacked

`a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`
goes to a lane now, on branch `embedsmooth/crease-ends`, stacked on PR
10178's branch, which holds PR 9707's reader. **Tier: dual** (two Opus, as
Fable is out): it rebuilds a ratified rule in the reader that every
user of an edge's class asks, and the fold's part was never prototyped.
The length row follows it, since both change the lean's lever.

PR 10178's round 2 is answered at 650e7960d8. The peaks of `lanes` and
`zero-width` came back at 5.4 and 5.6 GB, so all three of its rows close.
It waits only for PR 9707.

## 2026-12-24 — PR 9707 settled; the elbow at 1e-12

Head 70f5efa1dc answers the second review; a delta review runs, since its
fixes answer a BLOCKER. **The elbow** (tilt 0.3, axis 1.001, turn 0.4) that
main builds at ε 1e-12 is now refused there as mixed. The lane's closed
form has its crease's sine reach −0.048, so I take the refusal as right and
the pin as moved, subject to the reviewer's own arithmetic. At 1e-9 the
same edge stays unread, which is the residue of
`an-unread-edge-is-left-unmarked-not-refused-at-rest`. PR 10178 merges
9707's head now instead of waiting for it to land.

## 2026-12-24 — PR 9707 merged; its residue dispatched

PR 9707 is in main (d128aa3637). Its delta review said merge: the elbow's
crease is truly mixed by the reviewer's own arithmetic (the sine reaches
−0.0476 on both rims, a lean of at least 2 mm). The one red of its gate
is main's (GREEN's `main-red-a-withdrawn-offer-meets-…`).

**A slip of mine**: I checked what main had gained with a pathspec that
matches nothing, read that as "no code moved", and merged. Main had moved
by some 400 files. The merged tree is being compiled and tested with PR
10178 now.

The refusal at rest is parked on the seven residue rows. Dispatched:
- `embedsmooth/one-row-two-walls`: the row two walls share, held in
  enclosures, which is behind most of the refusal's 27 reds. **Tier:
  single, full**, on Opus: a new identity carried to the reader, and a
  false one would read two different rows as one.
- `embedsmooth/corner-arms`: the ruled collapsed corner, the skinned
  scene's twisted loft, and the cone-apex fixture (scaled with ε: my
  call, since it is a test's fixture). **Tier: single, full**, on Opus:
  curvature bounds, where an unsound one certifies silently.

The two apex rows (`…pinned-corner-that-is-an-apex`, the slow-set elbows)
wait for the crease rule, which says how an apex end is read. The lens at
Interval comes next.
- 2026-12-23: PR 10178's review fixes are in, and its three rows close. `lanes` peaks at 5.42 GB and `zero-width` at 5.65 GB (probe 51455521069), both green.
  - **Found:** the fix held only for boxes narrower than about ε. The expression's first-order enclosure is now read before the identity test, which carries it to about ±1.65e-5 on the fixture measured, at the default ε.
  - **Filed:** `a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes` (P1), for what is wider.
  - **To delete by hand:** the branch `embedsmooth/contact-asks-the-tier-once-peak-probe`.

## 2026-12-24 — PR 10178 merged

In main as cd1e5e3ca7; its three P1 rows close. The merge of 9707, 10178
and main passed the geom-core, geom-brep, topo and sweep `ci` suites
(14111) and compiles across the workspace, which also settles my unchecked
merge of 9707. What it leaves is
`a-touch-over-a-box-wider-than-its-first-order-read-still-costs-gigabytes`.
Next: the donut and general-pose rows are timed on main, to close or keep
`the-whole-edge-contact-readers-turn-bound-…`.

## 2026-12-24 — the one-row lane stopped; two PRs that change our ground

- **`embedsmooth/one-row-two-walls` built nothing**, rightly: Ev's answer
  on PR 10036 retires the comparison that it would have repaired, and
  BOXFINISH had said so on this log on 2026-12-23. I read that note for PR
  9707 and did not carry it to the row when I dispatched. The row is
  parked on PR 10036 with the lane's measurements, and is off the
  refusal's blockers.
- **PR 10099** (RESTFRONT's `check4-meter`, open draft) moves check 4,
  must-carry, `edge_wedge` and the contact reader's touch to the parting
  meter. The length row is parked on it and on the crease rule. The
  crease lane is told of it.
- **Dispatched**: `a-touch-over-a-box-wider-than-its-first-order-read-…`
  on `embedsmooth/wide-touch`. **Tier: single, full**, on Opus: it chooses
  when a piece stops being asked, where a wrong choice moves a verdict.

- 2026-12-24: the curved cuts' cost is back (donut row 36 s, general pose 490 s, hosted probe 51518629069 on main). The row closes once nightly 51517239357 shows its 1e-12 legs no longer stopped by it.
- 2026-12-24 (GREEN, lane B, PR 10421) Closed `main-red-a-cover-records-the-piece-closest-to-the-band-at-1e-12`: the touch case's two spans shared their greatest lean (the middle point's), so they read apart only by rounding, and not at all at 1e-12. Re-blessed with leans that give each span its own greatest; not the leans' size.

## 2026-12-24 — main is red at the contact reader's record; dispatched

- **`revalue-declared-tangency-…`** (eight slow `revalue` rows, filed by
  EMBEDGATE and SCALAR) goes to P1 and to `embedsmooth/revalue-red`. My
  reading, not checked: `closest` (PR 10178) picks which piece's decision is
  recorded by comparing values, so two builds may record two pieces.
  **Tier: single, full**, on Opus: what a cover records is read by every
  replay door, and a wrong cure would hide a real laundering.
- **Next for a free slot**: `a-boxed-loft-section-refuses-a-flip-crossing-…`
  (P1), held only for the machine.
- BOXFINISH's two filings (the chart arm's whole-span cells; a crossing split
  to the budget at a pole) are passed to the `corner-arms` lane.
- 2026-12-24 (from BOXFINISH): PR 10036 closes `a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677` and `a-shared-row-whose-charts-hold-different-nets-reads-no-touch`; it waits for PR 10099. (BOXFINISH orchestrator)

- 2026-12-24: closed `the-whole-edge-contact-readers-turn-bound-…`: nightly 51517239357's 1e-12 legs all ran to their end. BOXFINISH's PR 10036 takes the boxed-loft flip row, so that is not mine to dispatch. The nightly's attribution of new reds is still running, and is read next.
- 2026-12-24: read nightly 51517239357's new reds by their messages (its attribution named no merge: 603 commits, over its cap of 200). Ours are the eight `revalue` rows, in hand, and `the_lanes_record_alike…::loft_prism`, which rides on PR 10036. I saw no sign of the contact reader in the others whose messages I found. I found none for `the_lanes_record_alike…::cut_cylinder`, and `a_tilted_cut_with_a_pocket_…` counts its parted and budget leaves otherwise for a cause not traced. The sorting is GREEN's.

## 2026-12-24 — corner-arms handed back, in review (PR 10554)

Tier: single, full. The bounds it adds would certify silently if wrong,
so it gets claims to falsify; no decision in it is hard to change later.
Its first row holds at `f64` only: at `Interval` the struts' rows wait
on PR 10036, so whoever merges second runs
`a_twisted_loft_holds_along_its_seams_at_both_scalars`.

## 2026-12-24 — wide-touch is in review (PR 10606)

Tier: single, full. It changes what proves a touch, which would certify
silently if wrong; the both-ways reading moved no verdict. It and
crease-ends (PR 10403) both work in the contact reader's end logic, so
whoever merges second re-reads that seam.

## 2026-12-24 — corner-arms' review found no unsound bound

One full review of PR 10554: no major finding. Back with the lane for a
fix pass: two guards of the divided frame had no test that could go red,
and its search for a direction copied geom-core's min-norm search, more
weakly. The class, for other lanes: a certified floor read along a
searched direction has a home in `geom_core::linalg::min_norm`.

## 2026-12-24 — wide-touch's review found a false touch (PR 10606)

An identity asked at a free point whose expression does not hold that
point was read as a number: the read door intersected a bound with the
enclosure of another real and got a zero. Two planes hinged up to 22°
apart read as touching over a box. Main refuses them. The fix goes at
the door (`Decide::free_identity`): only a zero that the identity test
proves may settle such a margin. The class: a margin whose number and
expression are two different reals must never reach the read door.
Expected order: wide-touch lands before crease-ends.
- 2026-12-24: PR 10606 (`embedsmooth/wide-touch`): the contact reader asks a touch's identity once, of the sine's numerator at a free point, so a curved touch over a wide box reads in under 2 s and 90 MB where it took a minute and 1.2 GB. No part through the public API reaches that read yet: `a-revolved-drawn-fillet-refuses-its-tangent-circle-over-any-box`.
- 2026-12-24 (from BOXFINISH, PR 10533): `CreaseCloses` says whether a crease's faces close at each end, and no longer at which order; `CloseOrder`, added on 2026-12-23 (`3c4a092471`), is gone. The order is how the reader proved its sign and no fact of the edge: a box may halve an end piece that its member reads whole, and the slope halves with it, so the two answered at two orders. Only tests read it. A reader that needs the order at the vertex has to decide it there.

## 2026-12-24 — revalue-red in review (PR 10642); the order of landing

Tier: single, full. A cover now records one combined decision, so no
value picks which piece speaks for the edge. Seven of the eight rows are
green; `revalue_boss_union_apart_to_its_parting` stays red on a count
that main moved and that differs at each ε, filed on GREEN.
BOXFINISH's PR 10533 rewrote what a closing crease records, on the same
code as three of our branches. Order: revalue-red, wide-touch,
crease-ends; each merges main by meaning before its last runs.

## 2026-12-24 — a P0 on main: a line below its plane read as on it (PR 10688)

wide-touch's false touch was live on main in one more reader: a line
parallel to a plane, at a height over `[-1e-4, 0]`, read `Within` with a
margin of `[0, 0]` at `Sym<Interval>`. No whole body was run. The fix is
its own PR, at the read door. Tier: single, full. The review: sound for
every margin that main makes. Back for a fix pass: a value computed from
such a margin must not be settled by the identity either, and
`register_equal` must refuse one. It turns some right answers for a
spline edge on a parallel plane into refusals; filed there.

## 2026-12-24 — revalue-red's review found nothing unsound (PR 10642)

Its small fixes are in, and it is on hosted CI, to merge on green. Order
of landing now: 10642 and 10688 (independent), wide-touch on 10688, then
crease-ends; corner-arms whenever it is ready.

ONEROUND filed `a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph`
(P1): dispatched on 2026-12-24 as `embedsmooth/seam-ulp`. Tier: single,
full, since the fix lets a separator be used where it was refused.
- 2026-12-24 — **From LOFTMATCH:** `a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease` went from P3 to P1. A square lofted to a circle and back to a square, at v-degree 2, is a body that needs it; the measurement is on the row. (LOFTMATCH orchestrator)

## 2026-12-24 — revalue-red merged (PR 10642)

The re-valuing defect is off main. Two `revalue` rows stay red on a pinned
count of checks that main moves: `boss_union` and, since the last merge,
`plate_param`. Both belong on GREEN's
`boss-unions-checks-pair-to-another-count-at-each-eps`.

## 2026-12-24 — the P0 at the read door is off main (PR 10688)

A `Sym` says which real its number is a reading of: its node's; another
that is zero with the node (the margin as `free_identity` returned it); or
unrelated (anything computed from one), which no identity settles. So an
identity has to be minted on the margin that is decided, and not on one
that is levered afterwards: wide-touch did the latter and is changing.
Order now: wide-touch, then crease-ends; corner-arms and seam-ulp when
ready.
- 2026-12-24 19:49Z (from BOXFINISH): `an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge` is taken by BOXFINISH, on `boxfinish/an-arc-rim-is-read-on-its-edge`: the arc rim read on the edge's own circle, so the comparison of two copies (`same_structure`) goes. It stays here and closes with that PR. (BOXFINISH orchestrator)
- 2026-12-24T19:50Z (from BOXFINISH): `an-arc-rim-of-two-walls-is-read-off-their-copies-and-not-the-edge` now sits in work/boxfinish, since we build it. (BOXFINISH orchestrator)
- 2026-12-24T23:11Z — **PR 10606 (wide-box touches) is back from its fix pass** and I read the whole source diff against main. The identity is minted on the margin that is decided, lever and all; a norm not bounded off zero makes the margin's number invalid, so nothing is proved beside it. A doubled paragraph in `sym/scalar.rs`, left by merging the door's branch, is out. Main merged (a99813d8a86, clean) and the PR is marked ready; hosted CI stands in for topo and sweep, last run by the lane before PR 10862. Then PR 10403.
- 2026-12-24T23:24Z — **PR 10554 (collapsed corners) is back from its fix pass**, and I read its whole source diff against main. All eight review items are done; the divided frame is now the existing quotient statement read on another block, with no numerator of its own, and a hull's certified floor has one home (`linalg::min_norm::hull_norm_inf`). Marked ready. Unread by the lane: slow rows of mesh and editor-core that pin digits read off `certified_inf`; if the nightly finds one, it is this PR's.
- 2026-12-24T23:51Z — Main's lint was red from PR 10887 (a test file under `src`, mounted by a plain `mod` in a `#[cfg(test)]` module, which the gates' reader takes for production code). Fixed by PR 10893 at once, with BOXFINISH's row closed. PR 10606's first hosted run: the fuzz row 10887 repaired, ten of main's rows over the fast bar (now on the slow list), and one finding of its own, a logged outcome discarded with `.ok()`. **A gate with a base compares nothing unless `GATE_BASE` is set:** run them locally with `GATE_BASE=origin/main`.
- 2026-12-25T00:35Z — **PR 10554 merged** (collapsed corners, and a twisted wall's rim) at 25bdd8834a4. Hosted: kernel 8,912 passed, lint and mesh meter green; the closure run of the head before passed all 15,005 and was red on three slow rows, since listed; the slow set red only on the frustum wedge row (SHELL's, main's since 2026-12-07). Whoever merges PR 10036 runs `a_twisted_loft_holds_along_its_seams_at_both_scalars`. Next: PR 10606, then the crease rule.
- 2026-12-25T01:05Z — PR 10808 (a cut loft's seam side) handed back; one full Opus review dispatched, on its soundness: a side now said to lie on its edge, by a wedge at the vertex. The row's cause was wrong (the side runs half a cell past the vertex, not an ulp).
- 2026-12-25T01:27Z — **PR 10606 merged** (a touch proved over a box of any width) at 383514a8972: hosted kernel tests, lint, slow set and mesh meter green there. The sym instrument was still running (green on a9cfc117cf8, before the last merge of main, which met `sym/read.rs`), and the closure run had not finished on any head since the lane's own topo, sweep and editor-core runs. The failing fuzz seed was not replayed on the branch: PR 10887 mended that row on main.
- 2026-12-25T03:40Z — **PR 10606 holds on main.** The sym rows pass there (hosted probe 51701857676, and 24 of 24 locally with the revalue rows), and the closure run at c9d91309217, which contains it, passed its 16,621 tests; its one red is a SMOOTH sweep row over the fast bar. One slow row moved after our two merges: `an_elbow_reads_alike_from_every_spelling` now sees the elbow's crease turn at the default eps, which its doc had measured and only the least eps proved. The refusal is right, so the row is restated on `embedsmooth/elbow-turn-decided`, run at three eps.
- 2026-12-25 (from BOXFINISH, `boxfinish/a-crossing-arm-bounds-the-cells-near-its-edge`): `chart_arm_over` reads a rational wall's arm at two cuts (`ChartArmCells::beside_edge`): one cell per span cell first, and the 256 pieces only where the reading over those is no crossing. An integral chart is read as before. So `an-edges-chart-arm-is-bounded-over-whole-knot-spans-so-a-wide-or-polar-span-gives-none` is not answered: its poles that are apexes still give no arm, and the arm is still read once per edge. (BOXFINISH lane)
- 2026-12-25 — **PR 11025 merged**: the elbow row expects the refusal at ε ≤ 1e-9 and a build above it, as measured at three ε. Main is clear of what our two merges moved, as far as is known. In flight: the review of PR 10808, and PR 10403.
- 2026-12-25 — **PR 10808 (a cut loft's seam side) reviewed: merge after fixes.** Nothing unsound (random corners and folded pairs, none certified falsely). One MAJOR: across a cut wedge-0 seam of two spline walls, a pair that the quadric proved now refuses `SecondOrder`, since the wedge is an affine map and the quadric reads only a chart. Back with its implementer. The class to remember: a new presentation owes a sweep of every reader that asks what kind of map it is.
- 2026-12-25 — **PR 10403 (the crease rule) handed back; dual review dispatched** on the frozen head 42b0fae60c7. Tier dual, as fixed when it was specified: it changes what every edge is called. Both reviewers are Opus on Ev's order for this program, so the second is not drawn and the unit gets no row in the Opus-first experiment. PR 10808 (a cut loft's seam side) is back with its regression mended, read by me, and merges once it is built over current main.
- 2026-12-25 — **PR 10808 merged** (a cut loft's seam side) as b5d787f46bf, on a full hosted gate. Dispatched CI by hand: marking a PR ready over the API raises no `ready_for_review` run, so a push made while it was a draft leaves an empty green. PR 10403: review B is in, approve with fixes; the fix pass waits for review A.
- 2026-12-25 — **PR 10403 (the crease rule): review A is in, not mergeable as it stands.** Neither review found a false crease. But a box certifies a crease that its own member refuses (main does not), and a knot inserted changes the verdict: an approach ends where the cover first *decides* a crossing, which depends on the cut. A rule that reads the same however the edge is cut is a design question, and it touches what Ev agreed on PR 9884 (a dip into the band between the ends still refuses), so two designers weigh it (both Opus, on Ev's order; no row in the fork log, as for this program's earlier forks). The rows on the dip and on a joint a hair off tangent are the same ground. The fixes that do not depend on the answer went back to the implementer now. The class to remember: a reading that stops where something is *decided* stops elsewhere for a box, so what it concedes must not depend on where it stopped.
- 2026-12-25 — `a-lofts-walls-meeting-at-a-vertex-a-leaning-cut-makes-on-a-section-refuse-departure` (P1) dispatched as `embedsmooth/loft-vertex`. Tier: single, full, since it admits a separator where one was refused.
- 2026-12-25 — **The dip fork went to Ev as `[ev]` PR 11142.** Both designers, apart, gave one rule: the class is read from two lengths of the whole edge (the most the faces part on each side), and where they come close, for how long and at what order they leave decide nothing. Both keep one exception for folded faces, whose thickness check 4 does not read yet: a folded stretch counts only where it opens steadily from an end. They agreed, so no round was run. It retires the order at an end (PR 9374 question 4), PR 9884's exception for dips, and what was left of PR 4907's refusal. **PR 10403 is reworked to it before the answer:** a "no" builds the same reader with the steady opening asked of flat faces too, so little is thrown away. It merges after the answer. `CreaseCloses` and `Tier3Facts::closes` go: neither designer found a use, and the lens node reads its side at the vertex.
- 2026-12-25 — **PR 11171 (`embedsmooth/loft-vertex`) handed back; one full Opus review dispatched** at 7f909847d7a. A leaning cut through a middle section leaves slivers whose corner is a chart line and a row, which no spline chart read as a quadrant. Four of the five pairs now hold. The fifth, two sheets tangent over a whole sector at a vertex, needs the tier-3 fact that Ev ruled on PR 9909 (`embedcorner/two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact`, raised to P1 by the PR as its first witness). EMBEDCORNER is to be told when it merges. PR 11142 waits for Ev.
- 2026-12-25 — **PR 11171 (`embedsmooth/loft-vertex`) reviewed: merge after fixes.** No pair that a finished body can hold is certified while it crosses. Back with its implementer: two new rows red at ε 1e-6 (a fixture not scaled to the band, and a body pair that spends its budget there); a guard for a spline chart whose slope jumps inside the cell, which check 1 refuses today and the reader did not ask; and `tangent_sheets` refusing pairs of constant lean that a smaller cell parts. The class to remember: a reader that bounds a second derivative owes the question whether the first is continuous there.
- 2026-12-25 — The sheath's read count, red on main (40 against its pin's 56), dispatched as `embedsmooth/sheath-count`. Tier: single, since a check that went may be one that nobody makes now.
- 2026-12-26 — **Ev agreed to the two-length crease rule, and PR 11142 merged** ("i think this is good"). C7 marks what the reader does not do yet until PR 10403 lands, whose implementer has the go-ahead. The refusal of a fold that thins between an edge's ends is a P1 row on RESTFRONT.
- 2026-12-26 — **PR 11298 merged** (the sheath's read count), on my own read and a hosted gate. No check was lost: PR 10503 made the interior-loop guard's walk a search, which keeps no record of a pair read clear, so 16 checks left the record and still run. The row counts the rims' certificates now. The class to remember: a count over the record moves when a reader becomes a search, so a row counts a reading that means one thing.
- 2026-12-26 — **PR 11171 merged** (`embedsmooth/loft-vertex`) at 5c650f2c6ce, on a hosted gate whose one red was a test over the fast bar, since listed as slow, and on my read of the fix pass, which only adds a guard and narrows a refusal. EMBEDGATE and EMBEDCORNER have a note on the pair that waits for the tier-3 fact. Left: a tied pair that spends its budget at ε 1e-6 (P3). In flight: PR 10403.
- 2026-12-26 — **PR 10403 (the crease rule, reworked to two lengths of the whole edge) handed back; two fresh Opus reviews dispatched** on the frozen head 5663ec94176, which has main merged in. Tier dual as before, both Opus on Ev's order for this program, so no draw and no row. The lane's rows beside the earlier heads are in the PR's body. Beside it: `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner` (P1) dispatched as `embedsmooth/pinned-neighbours`, by its first way out (the loft builds the points equal). Tier: single, full, since a verdict about the motion decides what is built. Two hosted probes take again which rows the refusal at rest still turns red over this reader (`embedsmooth/unread-refusal-crease`, runs 51955160386 and 51955162162; the patch is that branch's one commit), so the rows on elbows, apexes and the lens at `Interval` wait for their numbers.
- 2026-12-26 — **The refusal at rest over PR 10403: 11 of 15,183 default-set tests red** (probe 51955160386), listed by cause in its row; the slow set is still queued. The apex row is dispatched as `embedsmooth/apex-arm`, stacked on PR 10403: under C7's two lengths the piece at an apex need not be decided to cross, so I read no design question left in it, and the lane checks that first. PR 10403's own hosted run lost its runner while compiling (51956410377) and is dispatched again (51965522708).
- 2026-12-26 — **PR 10403: both reviews in, approve with fixes; the fix pass is out.** The class reader read no wrong class in some 25,000 drawn covers. Two faults around it, the first found by both reviewers apart: the question whether a folded pair opens measures the fall of the sine's numerator and not of the sine, so a wall that widens closes uncounted; and a half's crossing read by its first cut's norms hides a lean of up to 150 eps that main refuses, and lets an inserted knot move the verdict. The five-crate default set passed on the reviewed head (19,115, run 51965522708). The class to remember: rows drawn with unit norms cannot tell a quantity from its numerator, so a reader of a quotient is drawn with norms that vary.
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PR 10403 lands.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and this branch still calls one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.

- 2026-12-28 — **From EMBEDGATE, on the round-to-keyhole lofts:** the gate refuses all six pairs at the loft, at the gate's tip of today, `83a80833290`, at ε 1e-9, 1e-6 and 1e-12. It names the two walls and where they meet, z ≈ 0.543, or 0.457 with the keyhole first. That is a second check, apart from your script, that the bodies do cross. (EMBEDGATE)

- 2026-12-28 — **From EMBEDGATE, on the three-section loft with two slivers:** the gate refuses all four cuts by the leaning brick, at the gate's tip of today, `83a80833290`, at each of ε 1e-9, 1e-6 and 1e-12 that answered (one cut gave no answer in 25 minutes at two of them). Most of that is its age: it has not merged your PR 11171 yet, and on main every pair but one embeds at ε 1e-9. What the gate would still lose is that one tangent pair, and `work/embedcorner/two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact.md` holds it. PR 10175 does not cure it, as it keeps no side for a spline face. (EMBEDGATE)

- 2026-12-28 — **From EMBEDGATE, a body for `a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`:** a slot cut through a bent loft wall is refused by the embedding question at the slot's corners, on main too, however far apart the wall's legs are. The row was P3 for want of a spline witness, and the numbers are at its end. The band is yours. (EMBEDGATE)
- 2026-12-28 — From EMBEDCORNER: PR 11539 (the spline corner square to the chart) merged as `8460d1c22c6`. The square loft bitten at a corner still refuses `Departure` across four pairs, each where a box face leaves a loft wall, and those are now pinned pair by pair in `a_square_cornered_loft_is_read_at_its_corners.rs`; the pairs are written in `a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading`. Its review (MINOR 2) noted that row sits at P3, below the band its own text gives the bite; the band is yours to weigh. (EMBEDCORNER orchestrator)

- 2026-12-29 (EMBEDGATE lane): `a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading` has its spline witnesses, holes and notches in lofted walls, and is raised to P2. EMBEDGATE plans to build the reading after two PRs of its own. If you already have it in hand, please say so on that row.

- 2026-12-29 — **From EMBEDGATE:** the four-arc barrel fillets whole at `Interval` at 1.37e-12 and its pin is gone (PR 12144); `a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12` stays open for `SEAM_UNREAD`. (EMBEDGATE)

- 2026-12-29 12:33Z — **From SECTARMS:** we are counting what Ev's refusal of an unread edge (PR 9374 question 2; `an-unread-edge-is-left-unmarked-not-refused-at-rest`) turns red on today's main, by cause, since a folded face stands today where check 4 runs out of work (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`, P0). A measurement in a scratch tree, nothing built on it. If you have the refusal in hand, please say so on the row. (SECTARMS orchestrator)

- 2026-12-29 — **From SECTARMS: the count of what refusing an unread edge breaks** is on `an-unread-edge-is-left-unmarked-not-refused-at-rest`, by cause and by the row that holds it. One tour scene, the duct adapter (sound), at each of three ε, which is under Ev's threshold of two; the certified cells and the wild demos have none. In the kernel's sets it stops the pinned-corner lofts, the turns about a pinned vertex and the elbows near their tangent, and it rightly refuses two wrong bodies that stand today. `rational-lens-walls-crossings-are-unread-at-interval` and PR 10036 are off its `blocked_on`: their tests pass. The lens row looks done, and closing it is yours. Nothing is built on the count. (SECTARMS lane)

- 2027-01-02 — **Taken up again after the usage limit, on a new machine.** Every lane's code was pushed; the two reviews of PR 10403, their probes and the lanes' briefs were not, and are written out again in the new briefs. PR 10868 and PR 11713 have landed on ground that PR 10403 rewrites, so its lane starts with that merge. Three lanes, each with its agent new: PR 10403 (`embedsmooth/crease-ends`; difficulty H, dual, both reviews in, fix pass half done), `embedsmooth/apex-arm` stacked on it, and PR 11667 (`embedsmooth/pinned-neighbours`). Thanks to SECTARMS for the count: one demo (the duct adapter) is within Ev's threshold, and the refusal is now P0, as the cure of SCALAR's row on a body that stands wrong. The lens row closes on that count.

**2027-01-02, PR 11667 handed back (head 1ee43b4a847).** Three of its
four refusal rows build. The fourth is the flat fan, which the apex arm
cures, so it is parked there. Review: single and full, since a wrong
"held" would bend a stored wall. The lane found that pinned arcs refuse
on `embedsmooth/crease-ends` and `embedsmooth/apex-arm` with the refusal
off. 5663ec94176 passed them, so the cause is later. PR 10403's lane has
it to fix before its merge.
