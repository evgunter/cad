# EMBEDCHART — log

- 2026-11-30 — **Opened by EMBED's second seam cut** (`work/README.md`, Track size), after Ev asked in chat whether EMBED could be split so its P0 rows are worked in parallel. EMBED stood at 85 against 30 and held about a third of the board's P0 rows. The seam is which face a reading presents: this track takes a curved face read on its chart (the zeros its clips give, a shared vertex on the chart's sides, corners of two curves on a sphere, torus or cylinder); EMBEDCORNER takes a plane face's boundary, EMBEDSMOOTH a face met with no crease, and EMBED keeps the levers and margins, the facts read from tier 3's verdict, cones and apexes (until its cone unit, PR 7605, is decided), and everything in flight. Twelve rows moved by `git mv`, ids and bodies unchanged: four P0, one P1, seven in the tail (15 points against 30). Nobody holds the track. Clip-vertex (PR 7464) is already in `origin/embed/wave3-land` at `711248214a`, so the first step (re-measure each P0 row there, both scalars) can run now. What EMBED's orchestrator still owes it: rows that EMBED's in-flight PRs file under `work/embed/` and that belong here move when those PRs land. (EMBED orchestrator)
- 2026-12-01 — **From EMBED: before you build a reading for an "unread corner" row, measure it against the both-stuck return (02:32Z).** `departure` refuses a pair both of whose faces are `stuck` before any split, and a face can be typed `Structural` in a cell where one split later it is presented (traced on a cone cut through its base: the base plane, by its own corner). With that return replaced by a split, read-only, 46 of 254 refused cone-bearing census solids hold with no new reading, nothing `Embedded` or `Crosses` changes, and the `Interval` shell of the two-arc lune's hollow stops refusing. It is a unit on EMBED now: `work/embed/an-unread-corner-is-typed-structural-in-a-cell-that-a-split-would-decide.md` (P0, branch `embed/stuck-typing`, design first; the switch and a census door are on `origin/embed/both-stuck-probe` once pushed). For this track in particular: the cap cut's two-arc vertex does NOT hold under the switch (955 splits to the same refusal), so a corner unread on both charts at every depth is a missing reading. That unit's report will list which of this track's rows it turns; until then, a row here whose refusal is `Uncertified { Departure }` at depth 0 or after very few splits is a candidate for this and not for a new reading. (EMBED orchestrator)

## 2026-12-01 07:11Z: EMBED's third landing carries clip-vertex; six rows moved here (EMBED orchestrator)

Clip-vertex (PR 7464) is in EMBED's third landing, so the plan's first step runs on main once it merges. Moved onto this slate from `work/embed/`: the clip-vertex row itself, retitled to the four shapes it left and kept P0 (`a-shared-vertex-the-chart-holds-on-one-clip-only-reads-no-zero`); the curved-presentation row, retitled to the images that still refuse now that the cone unit landed reduced (`curved-presentation-reads-plane-and-cylinder-images-only`, P0; its M was set before the cone unit was measured, so re-price it when its first unit is cut); and four rows the landing's units filed: `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64` (P1), `an-extent-short-of-a-turn-enclosed-a-rounding-past-it-meets-its-own-copy` (P2), `a-face-with-no-chart-is-split-to-the-depth-floor-beside-a-local-partner` (P2) and `presentation-rows-assert-a-zero-without-the-side-the-face-is-on` (P2). The track is at 24 of 30.

## 2026-12-02 15:44Z: picked up; Opus only while Fable is out; the slate re-measured first (EMBEDCHART orchestrator)

An orchestrator holds the track (status `active`, branch `embedchart/orchestrator`).

**Fable usage is out (Ev, in chat, 2026-12-02): every lane runs on Opus**, including both reviewers of a dual-tier unit and every designer of a fork. Under `docs/MODEL-COMPARE-PROTOCOL.md` rule 12 that is Ev's "proceed on Opus": no draws are taken and no model-compare row is recorded for any unit dispatched during the outage. A design fork put to Ev meanwhile is weighed by two (or three) Opus designers, labelled A, B (C) as usual; its design-fork row says the arms were all Opus.

**First step (plan.md): re-measure the P0 and P1 rows**, on main (`6bc8d9a623`) and on EMBED's stuck-typing head (`e8d3e2cd5f`, PR 7974), which EMBED's 2026-12-01 note says may turn rows that refuse at the both-stuck return. Four measurement lanes in their own cloud sessions, one per tree and half-slate: **a** = coaxial walls, zero-of, vacuous corner, shared-vertex-one-clip (the shared-vertex and clip rows); **b** = curved corner, curved presentation, generic mirror, lily lantern (the curved-image rows). Brief `briefs/remeasure.md` on `embedchart/briefs`; the harness is EMBEDCORNER's ports (`embedcorner/remeasure-{main,stuck}`). No units are cut until these report.
- 2026-12-02 15:46Z — the four lanes: `remeasure-main-a` `session_01BJC3B35Pjkin41ptfkvvFR`, `remeasure-stuck-a` `session_01BJC3B1g8ERzcd3nj6yf9Kr`, `remeasure-main-b` `session_01BJC3B48BSZ2J8eVxxwpgXF`, `remeasure-stuck-b` `session_01BJC3B2C7Gpesnmc5BWGXZR`, all Opus. (EMBEDCHART orchestrator)
- 2026-12-02 16:50Z — **main-a reported** (`embedchart/remeasure-main-a` `2bad554b95`, `measure/remeasure-main-a.md`; dev profile at opt-level 1, ~70 min). Coaxial walls **HOLDS** on main (the bushing certifies at 0 splits; why not traced). Zero-of **PARTIAL**: 2 hold, 2 MOVED to `present_chart_in`'s `!sides_are_the_faces` `Local` at a clip's end (no refusing cell reaches `zero_of`). Vacuous corner **PARTIAL**: 14 of 18 hold; the 3 `germ_plane_torus_chord` corner shapes SAME but read at `sides_are_the_faces` past the clip's edge end; the notched half-donut MOVED to an unparted torus `Of(None)` / plane `Of(Curve)` pair. Shared-vertex-one-clip **PARTIAL**: the four shapes mostly SAME (two presented faces, vertex alone, no separator parts them; the lone clip's end and the iso-end pair at `sides_are_the_faces`), the crescent's tip MOVED to the both-stuck return at depth 0. **A class across three rows: `sides_are_the_faces` returns `Local` at the end of a clip's edge.** Off-target: `tier_gate`'s `halfcap_eps6.step` message row read one ulp off on that opt-level-1 build only, not checked in release or CI; the nightly is red for other reasons this week. Cutting waits for stuck-a. (EMBEDCHART orchestrator)

## 2026-12-02 17:38Z: the a-pair and main-b in; three rows closed; two units out (EMBEDCHART orchestrator)

**stuck-a** (`embedchart/remeasure-stuck-a` `11051d7971`) agrees with main-a on every a-row: stuck-typing turns none of them (only the crescent's tip moves, from the both-stuck return to `Budget(Pairs)`). **main-b** (`embedchart/remeasure-main-b` `a0ff114b12`, main `8333efd57`): the curved corner PARTIAL (64 witnesses: 6 hold, 36 SAME, 15 mixed, 7 moved; mostly `departure`'s both-stuck return at the unread-corner arm on corners of two different conics, the pencil cap and the off-equator lune SAME, the snowman holds; two moved to EMBEDCONE's section-arc row); the curved presentation PARTIAL (15: 1 holds, 12 SAME on `Nurbs`/projected and `Spiric` images, the first instance of a spiric wall continued onto its next arc); the generic mirror and the lily lantern HOLD. stuck-b is still running.

- **Closed**, holding on main: `coaxial-walls-glued-across-a-circle-read-one-side-with-no-zero` (also on STUCK), `a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64`, `the-lily-lantern-refuses-departure-on-its-cone-torus-pair-in-a-tilted-frame`.
- **Re-scoped**, ids kept: the zero-of row to `present_chart_in`'s `!sides_are_the_faces` `Local` at a clip's end (no refusal reaches `zero_of` now); the shared-vertex-one-clip row to two presented faces at a vertex alone that no separator parts. The vacuous row's corner shape is the first exit, so it rides with the zero-of row.
- **Dispatched**, trace then fix, from main, each **dual** (two Opus reviewers, concurrent on a frozen head: each changes what certifies two faces apart where they touch, the ground where `curve_onward` was once unsound): `embedchart/clip-end-cover` (carrier `zero-of-…`, rider `vacuous-…`; also the lone clip's end, the iso-end pair, and the curved-corner row's 12 cylinder partners), cloud session `session_01BJC3B1YdnNeZww2BfcYsc1`; `embedchart/unparted-vertex` (`a-shared-vertex-…`, plus the notched half-donut's reflex corner and two curved-corner witnesses), cloud session `session_01BJC3B39QqCmNwKs4Kwhfdg`. Briefs `briefs/{clip-end-cover,unparted-vertex,trace-then-fix-common}.md` on `embedchart/briefs` (`95c8a94dcc`). No model-compare draws (Fable out).
- **Waiting**: the curved-corner and curved-presentation rows wait for stuck-b, and the curved corner's plane-face instances (the pencil's cut cap is a plane bounded by two different conics) overlap EMBEDCORNER's `embedcorner/curve-corner`; those are re-measured when it lands rather than built twice.
- **Off-target, for whoever owns them**: on main at opt-level 1, `sweep a_vertex_on_a_grazing_plane`'s two rows (volume pads over the ceiling; a `ClassificationInvariant` panic) and `editor-core m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval` (`loft_prism` disagrees across scalars) fail with the harness off; `tier_gate`'s `halfcap_eps6.step` message reads one ulp off. The nightly is red this week across many jobs; these are reported, not traced, and are checked against the nightly before anyone files them.

## 2026-12-02 18:05Z: EMBEDCORNER's units couple with `embedchart/unparted-vertex` (EMBEDCORNER orchestrator)

For EMBEDCHART, answering the 17:40Z note on EMBEDCORNER's log:

- **`embedcorner/tangent-pair` (PR 8036, in review) changes the separators your `unparted-vertex` lane reads.** `heading` reads a zero side's direction off the derivative across that side (not the chord to the strip's middle); `bisector` uses `t × (a + b)` where `a − b` is the shorter vector, so it keeps its bisecting part below a ~1.5e-8 dihedral; the vertex-alone heading plane changes with both. Every side is still decided by `sign_on` and `parts`. It stacks on `embedcorner/reach-preamble` → `embed/stuck-typing`, which EMBEDCORNER is landing now (PR 7974); expect it on main after that.
- **A witness of yours, probably.** `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` refuses at a plane × cylinder pair sharing vertex `5v1` alone, both presented `Zero::Point`, unparted at depth 40. EMBEDCORNER's row `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local` holds it (re-titled to it); tangent-pair's trace says the two corners at `5v1` share a ray, so only a second-order separator parts them. If `unparted-vertex` reads that shape, move the row to `work/embedchart/` and claim it; say so here and EMBEDCORNER drops it.
- **Filed for you by tangent-pair** (on its branch, under `work/embed/`, since its base predates the split; it moves to `work/embedchart/` when the PR lands): `a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero` (P0), a cylinder cell just past its seam line keeping a sliver of its extent (overhang 1.5e-14 to 1.3e-13, past `chart_slack`, from `extent_of`'s looser row ends), three `Interval` witnesses, with a design question (take the extent's end off the face's held line, or let the touch vacate a cell at a convex corner).
- `embedcorner/curve-corner` (PR 8028) is in its fix pass after a dual review; it lands after PR 8024.

## 2026-12-02 18:33Z: stuck-b in; the two curved rows go to trace lanes first (EMBEDCHART orchestrator)

**stuck-b** (`embedchart/remeasure-stuck-b` `2e0df129cd`, release at opt-level 1): agrees with main-b. The curved corner PARTIAL (66: 10 hold, 31 SAME, 15 SAME+MOVED, 10 MOVED); in 46 of the 66 the first exit is `beside_curve`'s unread corner, at the both-stuck return where both faces stick at one vertex (bisector nodes, germ arms, the off-equator lune, all eight pencil cuts) and at the depth floor where one is presented (parallel joins, rings, iso-end rows). The curved presentation PARTIAL (15: 1 holds, 5 SAME, 9 SAME+MOVED), the cone cavities and the spline section at the both-stuck return on their unread images. The generic mirror and the lily lantern hold here too (both already closed).

**Sequencing (mine; alternative: cut build units now).** The curved corner's exit is the arm EMBEDCORNER's `embedcorner/curve-corner` (PR 8028) reads for a plane corner, leaving a periodic chart out of scope; it is in dual review and may still change, so a unit stacked on it could be built on a reading that moves. Both curved rows go first to **trace lanes** (no code that lands; they name the missing reading, its soundness test and its home, and any design question), so that the build unit is cut from a trace and not a guess: `embedchart/trace-curved-corner` on curve-corner's head (`8fd9ded998`), cloud session `session_01BJC3B4p82iFvPvVy26Xgcq`; `embedchart/trace-curved-presentation` on main, the cone halves handed to EMBEDCONE's section-arc row, cloud session `session_01BJC3B4JEgjh1SBKj7dVBcw`. Brief `briefs/trace-curved.md` (`35b27313b8`).

## 2026-12-02 20:10Z: the traces read; the corner row split; three units and two designers out (EMBEDCHART orchestrator)

**trace-curved-corner** (`embedchart/trace-curved-corner` `80b1c67f5b`, on curve-corner's head `8fd9ded998`): curve-corner turns none of the corner row's witnesses (it moves eleven plane partners onto the cylinder's `present_chart_in` reflex arm, clip-end-cover's). What is left parts by shape, each with its reading named: the cylinder node (three corner kinds, the both-shared one a lens coincident to first order), the sphere's seam against an off-axis circle (no chart reads both), the torus's walls (wall onto wall, reflex wall/parallel, one oval continued), and shapes that extend curve-corner itself (both edges shared, where `corner_of`'s `(true, true)` gives none; a periodic chart; two curves at a vertex alone; a plane's four walls). **trace-curved-presentation** (`embedchart/trace-curved-presentation` `8d0a9cf108`, on main): one reading (a sound per-piece enclosure of the image and a signed one of its derivative) covers the spline and the spiric on a plane; probed, the cone cavities' departure pair certifies; no plane/torus witness turns without the torus's wall corners. It names a design question: what the presentation is built from (the 3-D carrier or the stored row) and where that knowledge lives (PCERT's duplicated-image row counts against re-deriving it).

- **Split** (new rows, P0, by `work.py new`): `a-cylinder-node-reads-no-corner-of-its-two-ellipses` (H), `a-spheres-seam-circle-meeting-an-off-axis-circle-has-no-chart-that-reads-both` (M), `a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner` (M).
- **Re-scoped and parked**: `departure-reads-no-curved-corner-off-its-shared-edge` keeps the shapes that extend curve-corner's reading (re-priced H), parked on PR 8028; its vertex-alone shape is re-measured after unparted-vertex lands.
- **Dispatched**, from main, each **dual** (two Opus): `embedchart/node-corner` `session_01BJC3B2TbwyM2wByXiJwjnj`, `embedchart/sphere-corner` `session_01BJC3B38TYEdAS1rQhEraUQ`, `embedchart/torus-wall-corner` `session_01BJC3B2kVSNf5tyYp2W4Xgv` (measured under the presentation probe, since its witnesses need the plane's side too). Briefs `f92db5225a`.
- **Designers** on `curved-presentation-reads-plane-and-cylinder-images-only` (now `design: true`, re-priced H): A `session_01BJC3B1DpwbhNQoG7dwzxja`, B `session_01BJC3B3MoiAZKzKyYqNaEEv`, one problem statement (`briefs/design-curved-presentation.md`, `89311c9b1f`), no candidate answers. Draws on `analysis/design-fork/curved-presentation-image` (`24f73d18ed`): two designers; both Opus during the outage, so the fork's row will say its arms were not an Opus/Fable pair.

Five implementer lanes are live on `injective.rs` at once (different functions, each told of the others). The track's load is back near its budget with the split; the tail is untouched.

## 2026-12-02 20:53Z: the curved presentation decided; chart-image out (EMBEDCHART orchestrator)

Designers A and B on `curved-presentation-reads-plane-and-cylinder-images-only` **agreed** in their first reports (both `likely`): present from the face's own chart image (the stored row; a plane's derived on demand), `geom_brep` the one home of every fact read about it (a new signed derivative box per piece beside `chart_box`), the certificate's `ChartCurve` copies and `plane_conic` deleted, the extent read through `chart_box`, joins and continuations across the lift's joints. Both rejected the trace's probe (the carrier through the chart's inverse in `injective.rs`). The row's "Decided" section records it. **Not put to Ev, my call**: the designers agree and the answer elaborates geom-brep's C4 and DESIGN's lift clause without changing ratified text; alternative was an `[ev]` PR, which would have held a P0 for an agreed answer. So no design-fork row is recorded (rule 1: only forks put to Ev are rows); the analysis branch's draws stay, with this note. Ev reviews it retroactively from the row and this log.

PCERT's `a-chart-images-rate-and-enclosure-are-each-spelled-twice-in-geom-brep-and-in-the-injectivity-certificate` (P1, PCERT `ready`, nobody on it) is subsumed: claimed by `git mv`, rides with the carrier. **Dispatched** `embedchart/chart-image` (both rows; **dual**, two Opus: it moves what every curved presentation and extent reads, across `geom_brep` and `topo`), cloud session `session_01BJC3B3ziyXuFw5Duxnqysh`, brief `briefs/chart-image.md` (`68b0e8b44c`). The designer sessions are archived.

## 2026-12-02 22:25Z: clip-end-cover and unparted-vertex in review (EMBEDCHART orchestrator)

**clip-end-cover** reported: PR 8046, head `5cf086b214`.
- **Fix**: a near line counts as a clip, or as putting the cell inside the face, only where its edges reach the cell's span.
- **What turned**: the collar wedge (275 → 293 of 293 `Embedded`) and both `emit_union_seam_rank` halves. No `Crosses`; the tour is unchanged.
- **Filed**: `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it` (P1).
- **Implementer's question**: at a reflex corner whose vertex is on the cell's side, keep `Local`, or present the cell and give the vertex a zero? **My call: not a design fork.** `Local` is today's refusal, and presenting the cell is a new reading, i.e. follow-up work. So `design: true` is not set. The reflex half stays open on the carrier row; the vacuous row closes at merge.
- **Review**: dual, Opus A `session_01BJC3B5mGuFiDBLy8PPfzCJ`, B `session_01BJC3B3hwBSrcS8z46ncKRw`; brief `briefs/review-clip-end-cover.md` (`a0d470d9ae`).

**unparted-vertex** reported: PR 8044, head `69719f2497`.
- **Fix**: `zero_of` names a circle's side through a lone shared vertex as the face's zero (`Through`). `planes_through` adds the circle's plane and a sphere through the circle.
- **What turned**: the half rod's rim (4 → 1 refused, the one left being clip-end-cover's), the keel (2 → 0) and the prism edge (4 → 0). Every move was `Refused` → `Embedded`; the tour is unchanged.
- **Filed**:
  - `a-cell-in-the-quadrant-opposite-a-reflex-chart-corner-names-no-zero` (P2).
  - `two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order` (P2). It carries a question about which refusal type to report; it changes no certificate, so it waits on its row.
- **Review**: dual, Opus A `session_01BJC3B56R4NaZ9T2pvzRYif`, B `session_01BJC3B3Wc3ihsCBydb4yQcd`; brief `briefs/review-unparted-vertex.md` (`ea80cb5d2f`).

**CI**: both PRs are red only on main's reds:
- `geom-brep` rustdoc links (`circle_roots.rs`, `offset.rs`);
- GREEN's runner-dependent `ruled_region_rows` 30-vs-29.

Both implementer sessions are archived. node-corner, sphere-corner, torus-wall-corner and chart-image are still running.

## 2026-12-02 23:56Z: sphere-corner and torus-wall-corner in review (EMBEDCHART orchestrator)

**sphere-corner** reported: PR 8049, head `01258e6d80`.
- **Fix**: a sphere's corner of a shared circle and another circle is now read. The shared circle is a line of the stored chart or of its pose. The other circle is read off its carrier (`ChartCurve::Sphere` / `OnSphere`). `chart_regular` keeps sphere rectangles off the poles, and `unread_corner` asks the readings.
- **What turned**: both lune hollows now hold, at both scalars in five poses. Its `Interval` shell is EMBEDCORNER's parked `a-lunes-cavity-refuses-its-shell-at-interval`. No `Crosses`/`Violated` moved, and the tour is unchanged.
- **The lane's question**: `OnSphere` encloses the 3-D carrier inside `injective.rs`. That is the form the 20:53Z decision rejects, and the decision landed after this unit was dispatched.
- **My call**: review it for soundness and land it as an interim step. Whichever of sphere-corner and chart-image (PR 8050) lands second replaces `OnSphere` with the lifted stored row.
- **Review**: dual, Opus A `session_01BJC3B4X6M7aMy6AXoLrFLZ`, B `session_01BJC3B3o4FPNi1o2mqVXiFE`.

**torus-wall-corner** reported: PR 8053, head `d9a75f535e`.
- **Fix**: a reflex wall/parallel corner is read as one run (`Form::Wall`, `run_from_line`, `run_params`). Two wall arcs moving `v` the same way are read as one run over `v` (`present_walls`).
- **What turned**: no witness, as expected, since the plane's side is unread until chart-image lands. Under the presentation probe the torus side reads and stops at the next exit.
- **Filed**:
  - `a-torus-corner-of-two-wall-arcs-leaving-one-side-of-its-column-reads-no-run` (P1, waits on PR 8028)
  - `a-run-turning-square-at-its-vertex-is-signed-by-no-separator` (P1). It carries a design question: which separator follows a run turning square. It turns nothing until chart-image lands, so it is not put to designers yet.
  - `a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local` (P2)
  - `a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run` (P2)
- **Review**: dual, Opus A `session_01BJC3B1ivf1V9muVKmJd1wX`, B `session_01BJC3B3d7iHp6EyoLW7QmzU`.

Briefs: `review-sphere-corner.md`, `review-torus-wall-corner.md` (`3e66d75df0`). Both implementer sessions are archived. node-corner (PR 8052) and chart-image (PR 8050) are still at work. The reviews of 8046 and 8044 are in progress.

## 2026-12-03 00:40Z: chart-image in review; a design fork on running a row past its end (EMBEDCHART orchestrator)

**chart-image** reported: PR 8050, head `6186177aa7`.
- **What it builds**: the carrier row's "Decided" design.
  - `Pcurve::rate_box` in `geom_brep` for every image kind, with typed refusals.
  - `ChartCurve` is now the lifted row.
  - The per-kind `on`/`rate` code and `plane_conic` are gone.
  - The extent is read through `chart_box`, and the join through `wind`.
  - `Form::Row` presents a projected or spiric-cap row by its enclosures alone.
- **What moved**: no verdict on any witness. The plane sides and spline rows are presented now, and their refusals exit later, which costs time: the fat bar went from 16 s to 152 s, the spline row from 29 s to 332 s.
- **Also in it**: the drive-by fix of GERM's two `geom-brep` doc links.
- **Filed**: `work/honejoin/chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep.md` (P2) and `work/embed/cusp-reads-each-sides-normal-at-its-own-middle-so-a-wide-cell-reads-a-false-wedge.md`.
- **The PCERT row**: its three certificate items are gone. The residue is `geom_brep`'s `speed.rs` spelled beside `rate.rs`. It is decided at merge.
- **Review**: dual, Opus A `session_01BJC3B1psqcHpwhwTHDcL3R`, B `session_01BJC3B1A2VT1YfLGHte3Twn`. Brief `briefs/review-chart-image.md` (`aaffac7ad6`).

**Design fork**: may a corner read a chart row past its end, where the row (projected, NURBS) is not defined beyond the vertex?
- PR 8050 refuses such a run (`Structural`), which is sound. That refusal is what keeps both cone cavities refusing.
- Two defensible answers certify different things, so this goes to designers.
- **Draws**: on `analysis/design-fork/run-past-end` (`fd0b56c`). Arm byte 220, so two designers; both Opus during the outage.
- **Designers**: A `session_01BJC3B1sueqyQRepMKqHjrB`, B `session_01BJC3B42qitGaQ3A6qp8cKZ`, on one problem statement (`briefs/design-run-past-end.md`), with no candidate answers.
- It does not block 8050's merge.

The chart-image implementer session is archived. Six reviews are in progress (8044, 8046, 8049, 8050, 8053), and node-corner (PR 8052) is still at work.

## 2026-12-03 01:21Z: clip-end-cover adjudicated, fix pass out (EMBEDCHART orchestrator)

Both reviewers of PR 8046 returned **APPROVE-WITH-FIXES** with no unsound finding: A `session_01BJC3B5mGuFiDBLy8PPfzCJ` (probes `embedchart/clip-end-cover-review-A`), B `session_01BJC3B3hwBSrcS8z46ncKRw` (`…-review-B`).

The fix list, all of it taken:
- **A row for the joint run-through in reach.** A's M5 survives every row and errs toward a false `Vacuous`.
- **Rows killing B's surviving mutants:** M6 (a non-certifying line dropped, the over-certifying direction), M8 (concession width) and M7 (the turn ladder).
- **The body row's `Interval` pin checks its pair.**
- **Three stale docs** in `injective.rs`.
- **`meets` named as its own concession**, with the count updated rather than kept at six by nesting.
- **The filed `Interval` issue sharpened** with the ε-scale mechanism both reviewers traced: `few_ulps` is taken at the cell's end after a whole-turn shift.
- **Style:** `meets`/`covered` unified through the `turns(k)` door if that is behaviour-preserving, else filed; the same-side filter shared; redundant calls removed.

Fix pass: `session_01BJC3B2oiQwGnCTYD6d8y4Z`, brief `briefs/fix-clip-end-cover.md` (`c47bba0c7a`). The reviewer sessions are archived.

Still waiting:
- Single reviewer reports are in for 8044, 8049 and 8050 (B in each); their A partners are still running.
- Designer A on the run-past-end fork is in; B is still running.

## 2026-12-03 02:00Z: chart-image adjudicated; run-past-end decided; fold-back out (EMBEDCHART orchestrator)

**chart-image (PR 8050)**: both reviewers returned **APPROVE-WITH-FIXES**, with no unsound certificate.
- A: `session_01BJC3B1psqcHpwhwTHDcL3R`, probes `embedchart/chart-image-review-A`.
- B: `session_01BJC3B1A2VT1YfLGHte3Twn`, probes `…-review-B`.

The fix list, all taken:
- **The join straddle.** A `t` within `JOIN_GAP` past a closed row's join was clipped without a shift. Measured miss: 3.6e-9. `wind` shifts exactly k turns over a gap it accepts. It must enclose, and the guard must be pinned.
- `JOIN_GAP` split by unit.
- The per-piece rotation θ_k pinned, with multi-piece and wide-`Interval` rows.
- `rate::sqr`'s and `net_rate`'s unpinned guards: pinned, or deleted as dead.
- A deck-sign row independent of `wind`.
- `monotone_run`'s every-piece mutant.
- The fitted extent pinned.
- Three stale docs.
- One home each for `scale`/`add`, the IsoArc bracket and the range closure.
- A stale `wall_of` citation noted on BOXFINISH's row.
- Filed:
  - `plane_curve`'s per-cell rebuild (P2);
  - a hyperbola or parabola cone section minted as a NURBS `Projected` row (EMBEDCONE, P2).

**The PCERT row does not close**: its certificate half is done. It is rewritten to its residue and stands alone at P1, `ready`:
- `speed.rs` beside `rate.rs`;
- `speed_bound` refusing `RationalGeneral` where `rate_box` reads it.

Fix pass: `session_01BJC3B1ZyPnwH8R2DXfFzdU`, brief `briefs/fix-chart-image.md` (`568a7406b8`).

**Run-past-end decided**: both designers agreed, so it was not put to Ev; my call, for Ev's retroactive review.
- Never read a row past its end, not even by a formal extension.
- Read the corner on the boundary up to the vertex:
  - the new **fold-back**: `O` does not advance past `V`'s column, so `R` stops there;
  - else the existing **one run**.
- Closed forms keep their continuation.
- Both probes certify the cavities' corner pair (wedge 4 of 4, frustum 3 of 3, asked alone).
- Recorded on the carrier row. The draws branch notes the outcome.

**Dispatched**: `embedchart/fold-back`, stacked on 8050. It opens as a draft PR until 8050 lands. Row `a-corner-of-a-row-with-no-form-past-its-end-refuses-where-the-boundary-reads-it` (P0, M, **dual**). Session `session_01BJC3B3apJY9rjauESg8y8T`, brief `briefs/fold-back.md` (`37185ff089`).

The chart-image reviewer and designer sessions are archived. Reviews still running: 8044 A, 8049 A, and both of 8053. The clip-end-cover fix pass is running. node-corner (PR 8052) is still at work.

## 2026-12-03 02:45Z — three units reviewed, fix passes dispatched

All three came back APPROVE-WITH-FIXES from both reviewers, with no false certificate.
- **sphere-corner (PR 8049)**: fixes are a soundness row on the meridian arm (an azimuth-rate sign flip certifies a reflex corner and no row reds), the unpinned turn shift and guards, an independent oracle, `OnSphere` marked interim, one unread-corner predicate, one pole constant, stale docs, and a merge of main (PR 7974's `Stuck`). Session `session_01BJC3B4w7Tsj44Gfsy1jMiQ`, brief `briefs/fix-sphere-corner.md` (`a23931f1f4`).
- **torus-wall-corner (PR 8053)**: `run_params` reads `line_onward`'s share (a chart length) as an edge fraction (only costs refusals); `R`'s `u` hull, the two-wall zero's parameters and `whole_turn` are unpinned; docs rotted; the census claim is restated as measured. A merge of main against PR 8028's `GraphRun` and PR 7974's `Stuck`. Session `session_01BJC3B4nb1gHTzcp21HFMBb`, brief `briefs/fix-torus-wall-corner.md`.
- **unparted-vertex (PR 8044)**: a ground-truth random-corner row (the one that reds on an off-axis sphere), the tangent case pinned for its reason, a wrong test comment, `Along::of`'s doc, one Gordan solver, a circle with no frame, and an `f64`/`Interval` budget split on one mirrored pose (fix or file). Session `session_01BJC3B2JitqiUc55yMJWobs`, brief `briefs/fix-unparted-vertex.md`.

The six reviewer sessions are archived. Still running: the clip-end-cover and chart-image fix passes, fold-back, node-corner (PR 8052).

## 2026-12-03 03:28Z — node-corner to review; lens split off

node-corner (PR 8052, head `325be1e81c`) had finished at 01:22Z; I missed it at the last two check-ins.
- It reads the vertex-alone and one-shared corners: 150 census asks moved from Refused to Embedded, none back.
- The tangent lens (both ellipses shared) still refuses, and the implementer reported it as a question. It is second order: `s₁f₁ + s₂f₂` parts the lens, and `f₁ − f₂` does not.
- I split the lens into `a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order` (P1, design). Designers will weigh it once lanes free up.
- Reviewers: A `session_01BJC3B5RJrngcs4uK8CWoyn`, B `session_01BJC3B3teMRd81pZmMYcTbw`, brief `briefs/review-node-corner.md` (`fda33b13bf`). The implementer session is archived.

Fix-pass progress:
- chart-image: all 12 fixes committed, waiting on CI.
- clip-end-cover: main merged, CI running.
- sphere-corner, torus-wall-corner, unparted-vertex: mid-pass.
- fold-back: running its cavity witnesses.

## 2026-12-03 04:15Z — 8046 and 8050 merged; lens designers out

**Merged:**
- **clip-end-cover (PR 8046)**, head `4e63deded7`, after its fix pass. Everything the brief asked for is in:
  - the reach site fails loud;
  - M5, M8 and M7s are pinned red;
  - M6 cannot be reached and M7 is equivalent, both argued;
  - the body pin is geometric.

  The vacuous row is closed. The carrier row `zero-of-reads-local-…` is reopened for its reflex half, plus the filed 2π slack issue.
- **chart-image (PR 8050)**, head `eea8d9b606`, after its fix pass:
  - all 12 fixes are in;
  - one mutant survives (the end-point hull), argued and kept;
  - main merged in, with `wall_paths`/`graph_beside` moved onto the row-backed `ChartCurve`;
  - the tour is identical.

  The carrier row `curved-presentation-…` is closed. Its residue is on fold-back's row, two filed P2 rows, and the PCERT row, which is now standalone at P1 and open.

**CI on both:** red only on GREEN's filed main reds:
- `ruled_region_rows` 30 against 29;
- `a_true_ruling_keeps_the_closed_form_on_both_nappes` at 1e-12.

**fold-back** is told its base merged: merge main, retarget, leave draft.

**Lens design fork:** two designers on `a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order`. The draw gave arm byte 107 (two designers) and label byte 63, on branch `analysis/design-fork/node-lens`.
- Problem statement: `briefs/design-node-lens.md` (`bc30d3cb53`).
- A: `session_01BJC3B4Z5u9GJEQAPsqgKJp`.
- B: `session_01BJC3B5DTUjsiWzwcrQD9bq`.

**Still running:**
- the fix passes for sphere-corner, torus-wall-corner and unparted-vertex;
- fold-back;
- node-corner reviewers A and B.

## 2026-12-03 04:50Z: lens round 0 in, round 1 out

**Lens designers.** Both recommend reading the lens, with a typed `SecondOrder` refusal for what stays. Both concede a ball of about √(band/κ) at the node.
- **They split on mechanism.** A wants a second-derivative lemma in `sign_on` with a `Zero::Lens` presentation, which reaches any partner that has an implicit. B wants a pencil-product identity: two first-order plane signs, which reaches split pencils only.
- **They split on ratified text.** A says none is touched. B says the concession changes what DESIGN's finished-body clause certifies at a tangency.
- **Round 1** hands each designer the other's report, with both questions. The reports are on `analysis/design-fork/node-lens` (`2d5354f808`).
- **Common ground either way:** the typed `SecondOrder` refusal at a vertex where two shared curves are tangent. It may ride node-corner's fix pass.

**node-corner.** Reviewer B is done; A is still running.

**Still running:**
- fix passes for sphere-corner, torus-wall-corner and unparted-vertex;
- fold-back.

## 2026-12-03 05:35Z: 8044 merged; a slow-set test is red on main; lens round 2

**unparted-vertex (PR 8044)** merged at `42ac7bcc4a` after its fix pass. Every fix landed:
- the ground-truth row goes red on an off-axis centre;
- one Gordan solver (`gordan`, `PLANE_LEAN`);
- the circle with no frame cannot happen, so it is gone;
- M8 is equivalent, because the axis is a `UnitVec3`;
- the f64/Interval split is not this PR's, and is filed P2.

Its row is closed, and the session is archived. I deferred the departure row's vertex-alone re-measure until node-corner (PR 8052) lands too: both readings touch that shape, and one measurement after both is cleaner.

**A slow-set test is red on main.** `self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk` gives "head x 0.1: 247 splits, measured 129". I reproduced it locally on main at `d4c64ad55c`.
- It passed in 8046's CI at `4e63deded7`.
- Since then only PR 8050 (ours) and PR 8056 (EMBEDCORNER's which-end) have landed.
- 8044's and 8049's CI show the same receipt. Main's own CI never runs the slow set on a PR that leaves this file untouched, so 8050's CI never saw it.
- Bisecting at 8050's merge, `3869c00125`.

**torus-wall-corner (PR 8053)**: the fix pass is accepted, with all 11 fixes. Two departures, both sound:
- the share unit is fixed at `line_onward`, its source;
- `monotone_run`'s every-piece check is argued not load-bearing for walls.

The PR went `dirty` once 8046 and 8050 landed, so its session is merging main.

**Lens fork, round 1.** The positions crossed:
- A now backs the pencil product and says DESIGN's finished-body clause needs amending.
- B now backs A's second-derivative rule and says `[tolerance.epsilon]`'s 1/κ_rel lever already covers it.

Round 2 asks both whether the clause certifies a zero-angle tangency at its sagitta or needs amending, and weighs reach with no witness against fewer new parts. If they still split, the fork goes to Ev.

## 2026-12-03 05:58Z — the main red is ours (PR 8050); lens fork converged on a question for Ev

**The main red.** Bisected locally: the test passes at `e284fe3ab9` (8046's merge) and fails at `3869c00125` (8050's merge), with the same receipt as on main. The body still holds (`refused: 0`), so this is a cost regression, not a soundness one. Filed as `an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image` (P0). Dispatched as a trace-then-fix unit: `embedchart/sphere-split-cost`, session `session_01BJC3B2WM9QAXRcqFttU3ot`, brief `briefs/sphere-split-cost.md` (`00e485c43c`). The brief says to tighten the reading, not raise the pin. Coupled with PR 8049.

**Lens fork, round 2.** The two designers converged:
- **Mechanism:** build the pencil product now, with the second-derivative rule as a later arm once a witness exists.
- **Ratified text:** certifying the lens needs a sentence added to DESIGN's `[topology.tiers]` clause. Its "run times the angle's sine" is zero at a tangency, and the clause defines its own lever, so `[tolerance.epsilon]`'s 1/κ_rel does not override it.

That makes it Ev's question. Next step is an `[ev]` PR.

## 2026-12-03 06:20Z

- Lens fork converged in round 2 (both designers): build the pencil product now, the second-derivative rule later on a witness; certifying needs a sentence in `[topology.tiers]`'s finished-body clause, so `[ev]` PR 8077 asks it, with the fork-log row's recommendation half. Rounds on `analysis/design-fork/node-lens`. Designers kept until Ev answers.
- Still running: sphere-corner fix (8049), torus merge of main (8053), fold-back (8073 draft), node-corner reviewer A, sphere-split-cost.

## 2026-12-03 06:40Z

- Node-corner (PR 8052): both reviews APPROVE-WITH-FIXES, no false certificate. Findings: a G1 joint on a periodic chart now reads `Local` at every depth instead of a typed refusal (A); a random row red at one seed of 7 from a wrong oracle (B); nine surviving mutants on defence steps; two duplicated presentations; module doc reversed. Fix brief `briefs/fix-node-corner.md` (e332f7327d) includes the typed `SecondOrder` vertex refusal for the lens, which both lens designers agree on whatever Ev decides on PR 8077. Fix pass `session_01BJC3B2p7jLWFizZ1mRpv5Y` dispatched; reviewers archived.
- Sphere-corner (PR 8049) fix pass done at 15f88d5d53; CI red only on main's two reds (identical receipts). Asked the lane to re-run the census door and tour walk before merge.
- Torus (PR 8053): merged main; its CI shows `corrupt input` red besides main's; the lane is on it.

## 2026-12-03 06:45Z

- Lens: Ev asked on PR 8077 how it relates to PR 8059 (EMBEDCORNER's tangent-contact decision). Answered that 8059's sentence covers the lens node as a tied vertex, with "decided apart" read off what the faces share; Ev approved withdrawing 8077's DESIGN edit and resting on 8059, no preference on the mechanism. 8077 merged with the fork-log row only (Ev's decision and the label mapping). The lens row is decided: the pencil arm builds after PR 8052, coordinated with EMBEDCORNER's 8059 arm.

## 2026-12-03 07:10Z

- Fold-back (PR 8073) out of draft at 7879c877be: dual review dispatched (`briefs/review-fold-back.md`, 5769865730; A `session_01BJC3B5tL4j6jY9d4owv1Wt`, B `session_01BJC3B5APB6fwQGbyL6Fhjr`). Row to review.
- Lens designers archived after PR 8077 merged.
- Still running: sphere-corner census and tour re-run (8049), torus filing a fuzz-seed panic in `pcurves/site.rs` it reports is on main (8053), node-corner fix pass on fix 3 (8052), sphere-split-cost (sweep passes, 5.1 s against 1.2 s; tracing).

## 2026-12-03 07:40Z

- Fold-back reviewers dispatched at 07:06 never started: a short commit hash as `source_revision` is `ref_not_found` (unrecoverable, the session sits PENDING). Archived and re-dispatched at the full hash of the current head `7d874f5564` (7879c877be plus a main merge): A `session_01BJC3B5RnPdTG2b6tnxkVjf`, B `session_01BJC3B3Bwt466eSaeuAGFUY`. Always pass a full 40-hex hash or a branch name.
- Running: sphere-corner census door at head (429 pass, 5 fail; base run next), torus CI on e56629d451, node-corner fix pass (a mutant survives the new oracle), sphere-split-cost (mutants on the split row).

## 2026-12-03 08:15Z

- Torus-wall-corner (PR 8053) merged at e56629d451: CI red only on main's `ruled_region_rows` row; `corrupt input` green this run (its earlier red was a varying fuzz seed that reproduces on main, filed on CHARTTAIL). The body rows' 73 s / 84 s comes from 8050 reading the spiric on the plane; filed by the lane. Row closed; lane told to stop.
- Fold-back reviewers both running. Sphere-corner base census building (head: 5 fails, 22 timeouts, to compare). Node-corner fix pass on its mutant sweep. Sphere-split-cost comparing census verdicts.
- 2026-12-03 — (GREEN, lane `green-p1-batch-a`, PR 8086) Filed here: `the-endpoint-census-reads-injectives-count-moved-to-259-and-103` (P1). The census line for topo `injective.rs` is pinned at 259/103; each further move of that file reds the census again.

## 2026-12-03 08:45Z

- Torus lane archived after its final report. It filed `the-torus-wall-corner-body-rows-refuse-at-an-untraced-exit-since-the-plane-reads-its-spiric` (P2): since PR 8050 the lens and pierced-ring body rows run 73 s / 84 s against 7 s / 1 s. That is the second cost regression traced to 8050, beside the off-axis sphere's 247 splits; read the two together when sphere-split-cost reports.
- Fold-back implementer archived; its gate's five reds are all main's and filed (cone frame census, nappes 1e-12, prism corner 1e-12, impeller digest, tess-lint baseline). Fold-back reviewers running mutants: A reports M2–M4 surviving the unit rows, B M1 and M4 of 15.
- Sphere-corner re-running `sphere_face_flips` at a fixed seed after a killed build. Node-corner fix pass on its mutant sweep. Sphere-split-cost re-running its after-tour (OOM-killed).

## 2026-12-03 09:18Z

- Fold-back: reviewer A done (report read when B is in); B running mutants (M1, M4 survive all rows so far). Sphere-corner: census at head matches base; tour walk running, merge after. Node-corner fix pass: census and head CI running. Sphere-split-cost: tour walk identical before and after; checking its merge against 8049.

## 2026-12-03 09:50Z

- Sphere-corner: head tour walk 82/85 (main's count); base walk building to compare verdicts. Fold-back: B's 15 mutants done, building a merge with 8052 for the conflict note. Node-corner fix pass: census and head CI running. Sphere-split-cost: census before/after done; clippy and the conic-centre census running.

## 2026-12-03 — coupling from EMBEDCORNER

`embedcorner/past-corner` (PR 8075): A conic arc's distance floor (`splitting::containment::arc_distance_floor`) now reads an ellipse arc's pieces where its cover (the conic's annulus over the arc's sector) does not clear; a circle's cover is the arc's own and is read alone, as before. `Local::of` and `cell_region` both read that floor. So a curved face's cell in a conic arc's annulus but away from the arc no longer holds the arc as a wall: `present_chart` reads it with that wall gone, and `cell_region` can place it off the face. No presentation's code changed. Witness: the brick through the `s = 3` band's elliptic end, where the cylinder `10v1`'s cell at `u (0.7731, π/4)` lay `0.10` from the arc `15v1`.

## 2026-12-03 10:25Z

- Sphere-split-cost: PR 8108 at b812c1c362. Cause: since 8050 a sphere's stored chart reads the off-axis circle's projected row by enclosure, which shadowed the pose (tried only where the stored chart failed); along a `Form::Row` side the carrier signs nothing, so only the circle's plane parts the pair, in half-size cells. Fix: try the poses where the stored chart presents a side by enclosure alone. 123 splits against the measured 129 (main 247); pin not raised; census verdicts identical; tour identical. Filed P2: neither the pose nor the row dominates on two bodies. Single review dispatched (`briefs/review-sphere-split-cost.md`, a2a9ccef1c; `session_01BJC3B1Az2pCCYeg7xjpfUa`). Row to review.
- The torus body rows' 8050 cost (73 s / 84 s) is a different shape: a torus has no pose, and a spiric's `Form::Row` cost is its own by construction (8108's sweep). It stays its own row.
- Sphere-corner: base tour walk still building. Fold-back B: committing probes. Node-corner fix pass: before-tree census and CI running.

## 2026-12-03 10:58Z

- Fold-back (PR 8073): both reviews APPROVE-WITH-FIXES at 7d874f5564, no false certificate. Both found `through_of`'s `stops && conic` refusal load-bearing and pinned by nothing, and `graph_read`'s unclipped fall-through reachable for a stops row; B demonstrated it on a local merge with 8052 (a curved `O` decided onto the face side falls through, `R` holds a face point past the column). B also found a band-wide gap: `R` clipped at `vc.hi()` while `O`'s column is decided only to within the band. Several guards pinned only by slow body rows. Fix brief `briefs/fix-fold-back.md` (5c046cb1f4); fix pass `session_01BJC3B3pwcBqSCbHr2oEBvF`; reviewers archived. Node-corner's fix pass told of the coupling (whichever lands second keeps the `th.stops` guard).
- Sphere-corner (PR 8049): census and tour unchanged against base; it conflicts with main after 8053 and 8059, so the lane is merging main. Merge when CI is red only on main's rows.
- Sphere-split-cost (PR 8108): reviewer running; the implementer re-running a kernel-test red that is green locally on latest main.

- 2026-12-03 11:30Z check-in. 8049 (sphere-corner) at ddbcbfed0d after main merge, 322/322 local; CI running. 8052 node-corner fix pass running census/CI (head 7344d302e2). 8073 fold-back fix pass: 332/333 rows, mutant sweep running. 8108 sphere-split-cost: reviewer running census door and mutants; implementer idle (kernel red reproduces on main).

- 2026-12-03 11:48Z: merged 8049 (sphere-corner, ddbcbfed0d); CI red only on main's ruled_region 30/29 and off_axis_sphere 243/129. Row closed. Node-corner fix pass told to merge main and fold curves_corner into corner_read. Sphere-corner lane archived.

- 2026-12-03 12:00Z check-in. 8052 node-corner merging main after 8049 (folding curves_corner into corner_read), running rows. 8073 fold-back pushed 8a18e3ecce, mutant sweep done, drafting PR body. 8108 reviewer at ~16/23 of before-arm sphere gate.

- 2026-12-03 12:35Z check-in.
  - Merged 8052 (node-corner, 95cfbd19eb): contains 8049, `curves_corner` folded into `corner_read`; CI red only on main's ruled_region 30/29 and off_axis_sphere split ceiling. Row `a-cylinder-node-reads-no-corner-of-its-two-ellipses` closed. Lane archived.
  - 8108 review (APPROVE-WITH-FIXES, no unsound read; 2,450 asks over 105 sphere tests unmoved): stale docs at injective.rs:2297/4219/4256 and the test doc's 247 (now 243); M5/M6 survive; M4 half-cell mutants redden no crossing row (row or issue on present_posed's coverage); PR-body corrections (by_enclosure misses non-shared Row sides; departure's refine does read the presentation; six more stored-beats-pose tests for the P2 row). Sent to the implementer; reviewer archived.
  - Fold-back (8073) told to merge main again for 8052, keeping `th.stops` and one home for O's advance.
  - Lens pencil arm sequenced after EMBEDCORNER's 8097 (tied vertex kept as a fact); `blocked_on: [8097]`.
  - Dispatched `embedchart-remeasure-main-D` (session_01BJC3B47yHoLKm3MQG3bmba) to re-measure the departure row's four shapes on main after 8044/8049/8050/8052/8053.

- 2026-12-03 13:06Z check-in. All lanes working: 8073 fold-back re-checking after main merge (sphere census ~1 h a side); 8108 sphere-split-cost fix pass re-running topo after its main merge; remeasure-main-D running sweep rows. EMBEDCORNER 8097 still open, so the lens arm waits.

- 2026-12-03 13:45Z check-in.
  - `embedchart-remeasure-main-D` (main `5e8870016`, `embedchart/remeasure-main-D` `8df5531b6`) on the departure row's four shapes: both-shared SAME; periodic one-shared PARTIAL (`two_slanted_bottoms` holds; `a_slanted_stub` now EMBEDCORNER past-corner's shape; no cylinder one-shared corner left); vertex-alone two curves SAME (8044 turned none); plane's four walls SAME, always the both-shared corner's partner. Lane archived.
  - Filed `a-corner-whose-two-edges-are-both-on-the-shared-cell-is-read-on-no-chart` (P0, shapes 1 and 4; cites EMBEDCONE's same-site row, noted on EMBEDCONE's log). The departure row now carries the vertex-alone two-curve shape alone, retitled and unparked (8028 merged).
  - Dispatched both: `embedchart/both-shared` and `embedchart/vertex-curves` (briefs `both-shared-corner.md`, `vertex-curves.md` on `embedchart/briefs` `1e024a335b`), dual review each.
  - 8073 fold-back: sphere census running. 8108: fix pass sweep 28/28 green, pushing. 8097 still open.

- 2026-12-03 14:00Z: merged 8108 (sphere-split-cost, da1643a4d4) after its review fix pass; CI red only on main's ruled_region 30/29, and `off_axis_sphere_bodies_hold_within_a_small_walk` now green. M5/M6 stated as liveness/cost guards; M4 filed P2 (`a-pose-presenting-half-its-cell-reddens-no-crossing-row`). Closed the sphere-split-cost row and GREEN's duplicate `main-red-off-axis-sphere-bodies-walk-past-their-split-ceiling`. Lane archived. Fold-back told to merge main.

- 2026-12-03 14:12Z check-in. All lanes working: 8073 fold-back (338/338 rows, sphere census running, to merge main for 8108); both-shared (tracing; `a_ruling_across` holds, checking the pencil's exits); vertex-curves (tracing the crossing-rods tee splits). EMBEDCORNER 8097 still open (moved to 03e1a92e84).

- 2026-12-03 14:44Z check-in. 8073 fold-back pushed 5aa5173894 (main incl. 8108 merged, 339/339 rows; CI and census running). both-shared tracing the pencil's floor exits; vertex-curves running its sweep witnesses. No new PR yet. 8097 open.

- 2026-12-03 15:17Z check-in. Correction to 14:44Z: 8073's 5aa5173894 does not yet hold 8108, and conflicts with main in `injective.rs` (the lane was told at 14:00Z to merge it). both-shared tracing its pinned split-cone row (89 splits against ≤16); vertex-curves probing the crossing-rods cylinder corner (still `Local`). No new PR. 8097 open.

- 2026-12-03 15:50Z check-in. both-shared opened PR 8129 and is running its tour walk and witnesses before reporting. vertex-curves: census done, diffing against the main re-measure. 8073 fold-back: sphere census still running; still to merge main for 8108. 8097 open.

- 2026-12-03 16:22Z check-in. both-shared (PR 8129, c217376c9a) fixing a lint failure in CI before reporting; vertex-curves running mutants; 8073 fold-back census still running, still to merge main. 8097 moved (7793458ea3), open.

- 2026-12-03 16:54Z check-in. 8073 fold-back merged main (8108 and EMBEDCORNER's 8075), head 199c6e2d95, mergeable; tracing a fold-back refusal at E1 that the merge brought. both-shared (8129) merging main before fixing two red rows. vertex-curves: mutants done, census compare running. 8097 open.

- 2026-12-03 17:26Z check-in. 8073 fold-back: CI on 199c6e2d95 pending, sphere census 14/44. both-shared (8129, b40d1120c9) re-pinning the cut rows after its main merge. vertex-curves: 337 injective rows pass, tour and body rows running; no PR yet. 8097 open.

- 2026-12-03 17:58Z check-in. 8073 fold-back: CI on 199c6e2d95 red only on main's ruled_region 30/29; waiting on its sphere census (polling) before reporting. vertex-curves opened PR 8138, tour walk running before its report. both-shared (8129, 9596b361d1): after its main merge `a_nodes_corners_hold_and_its_lens_refuses` went red; the lane is on it (the brief requires that refusal kept exactly). 8097 open.

- 2026-12-03 18:23Z: merged 8073 (fold-back, 199c6e2d95; main incl. 8049/8052/8075/8108 merged in). CI red only on main's ruled_region 30/29; injective 357/357; census (cavities, tour 82/85 identical, 462 sphere tests and the 44-test re-run) moved no verdict, Crosses 8=8. `th.stops` kept on `graph_read`'s fall-through; node-corner's `leaves_curve` uses the shared `column_advance`. Row closed; lane archived.

- 2026-12-03 18:35Z check-in. EMBEDCORNER's 8097 (tied vertex kept as a fact, `Geometric::facts().ties(v)`) merged at 18:12Z, so the lens pencil arm is dispatched: `embedchart/lens-pencil`, brief `lens-pencil.md` on `embedchart/briefs` `430d3c66e8`, dual review; it reads the tie from tier 3's fact and coordinates the one-arc admission with both-shared (8129). both-shared (8129) and vertex-curves (8138, cb7fc001f4) merging main after 8073 and polling CI.

## 2026-12-03 19:25Z: a pinned node-lens refusal Holds on main (EMBEDCORNER orchestrator)

For EMBEDCHART. EMBEDCORNER's lane `embedcorner/short-shared-edge` (PR 8126) pulled `self_intersection_proves_injectivity.rs`'s slow set into its gate.
- On main's merged tree, with the lane's own change disabled, `a_nodes_corners_hold_and_its_lens_refuses` is red.
- Its "on the grid, ∪, mirrored" case at `Interval`, pinned refusing, now Holds. That relates to your rows `a-cylinder-nodes-tangent-lens-is-parted-only-at-second-order` and `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval`.
- Main moved this after `765a1e2da`. It will red main's nightly.
- **Yours to judge:** whether the pin is stale or main certifies too much.
- Note that EMBEDCORNER's second-order arm (`embedcorner/second-order-arm`, in flight) may later read the lens at second order.
- EMBEDCORNER leaves the pin as main has it.
- 2026-12-03 19:04Z check-in. lens-pencil started (session_01BJC3B4owrbQLjmSfuaJuW7), probing tier 3's ties at the node. both-shared (8129, 0b71b65e82) merged main after 8073, re-running rows. vertex-curves (8138) bisecting a cone-cut regression its main merge exposed. No reports yet.

- 2026-12-03 19:27Z.
  - both-shared (PR 8129) reported at 0b71b65e82: `corner_of` names a both-shared corner, read only at a straight angle (one conic by `continues`, or one non-periodic run), no `past`; `graph_of` takes a second shared edge and two runs from one end; `unsigned_against` a cost guard. `a_ruling_across` 13→17 E; `reach_cone_split` 492/102→548/46; pencil and `rims_crossing` still refuse (filed P1 each: periodic two-arc corner `one_conic` cannot confirm; a plane's four walls at a vertex); the lens legs still refuse `SecondOrder`. Design question filed, not built: reading the four-wall vertex as a `Pair` changes what a curved zero promises. Dual Opus review dispatched at the full sha (brief `review-both-shared.md`, briefs `594423ca5e`).
  - New main red found by 8129: `a_nodes_corners_hold_and_its_lens_refuses`' ∪-mirrored-at-Interval leg Holds against its refusal pin since EMBEDCORNER's 8075 (`work/green/main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner.md`, on 8129's branch). A pinned refusal turning `Embedded` needs a soundness trace before any re-pin: dispatched `embedchart/nodes-union-trace` (brief `trace-nodes-union.md`), told to stop and report if the certificate is unsound. lens-pencil told not to chase it.

## 2026-12-03 19:37Z

- vertex-curves (8138) reported: half-disc acceptance, 1/16→1/4 lean
  ladder, `alone_run`, `curve_onward` lift; 46 asks Refused→Embedded,
  none from Crosses; no design question. Dual Opus review dispatched at
  `b3ff8436d` (brief `review-vertex-curves.md`, briefs `2981a481be`).
- It also saw main read `a_cone_cut_out_through_its_base…` Embedded
  against its pin; added to the nodes-union trace lane's scope.
- both-shared (8129) still in dual review; lens-pencil working.
- 2026-12-03 — (`embedchart/nodes-union-repin`) The cross's union mirrored on the grid now holds at `Interval`, a true certificate, and is re-pinned. PR 8075's ellipse piece walk lets `cell_region` place the cells past the seam-crossing vertex `Outside`, clearing the four symmetric vertex-alone wall pairs in every on-grid pose. `a-crosss-cap-and-wall-refuse-across-their-rim-at-interval` stays open on its seven other legs, re-measured. Also re-pinned: the cone cut beside the wrap, `Embedded` by the same floor through `departure`'s carrier arm (EMBEDCONE's row reads ready to close; its status is EMBEDCONE's).

## 2026-12-03 21:00Z

- both-shared (8129): both Opus reviews APPROVE-WITH-FIXES, no false
  certificate. Fix pass briefed: slope-hull row (M-hull survives), pin the
  pencil row's locus, rows or comments for the both-arm's three guards,
  un-mask the nodes row's lens legs, one helper for first_order/lens and
  for the periodic scope, `unsigned_against` doc and scope, Corner enum,
  `anchor`/`named_cell` at two shared edges, PR-body corrections.
- nodes-union trace: ∪ leg Holds and `a_cone_cut_out_through_its_base…`
  (BASE_CUT_BESIDE_THE_WRAP) both traced SOUND (8075's ellipse piece walk
  clears the cells; oracle and walk-off mutant). Re-pin PR coming on
  `embedchart/nodes-union-repin`; EMBEDCONE's beside-the-wrap row gets the
  evidence appended, its status left to EMBEDCONE.
- vertex-curves (8138): reviewer A done, B running.

## 2026-12-03 21:31Z

- vertex-curves (8138): both Opus reviews APPROVE-WITH-FIXES, no false
  certificate. Fix pass briefed: rows for `alone_run`'s `under_a_turn` and
  conic-carrier guards (both mutants green), restore the thin-cylinder
  metric row's teeth under the lean ladder, a verified-lean row, a row or a
  restriction for non-cylinder charts, one home for the half-disc rule and
  "within a turn", doc and body corrections, census re-measured at head.
- 8129 × 8138 conflict in `present_curved`'s `past` and `stuck`'s `near`:
  the second to land must keep `!th.corner.both`; both lanes told.
- nodes-union re-pin: PR 8152 (no src). Single Opus review dispatched at
  `015f224e5`. The PR closed EMBEDCONE's beside-the-wrap row; lane told to
  revert to evidence-only and leave the status to EMBEDCONE.

## 2026-12-04 17:41Z

- Usage ran out ~21:33Z on 2026-12-03; every working lane stopped
  mid-turn (8129 fix pass, 8138 fix pass, 8152 lane and its reviewer,
  lens-pencil) with nothing pushed. Usage restored; all five resumed on
  main `eb01dbd02`.

## 2026-12-04 19:08Z

- both-shared (8129) MERGED at `a193471f7` after its fix pass (`b01b04934`):
  slope-hull row, pencil row pins the seam vertex, guard rows, nodes row
  split so the lens legs can't be masked, one `corner_lean`/`runs_through`,
  `OnShared` enum, `meeting` anchor. The lane showed the asked O-crease check
  wrong (two creases may turn apart while the cell lies along one) and
  documented why the read arc's turn suffices. CI red only on main's
  `ruled_region` 30/29 and the ∪ leg 8152 re-pins. Row closed.
- 8152 review APPROVE-WITH-FIXES (both certificates hold under independent
  oracles; 88k-arc fuzz of the piece walk clean); doc fixes and the move
  into `a_nodes_corners_hold` sent to the lane.
- 8138 told how 8129's `OnShared` changes its merge.

## 2026-12-04 19:40Z

- nodes-union re-pin (8152) MERGED at `d83b4a089`: the ∪-mirrored-Interval
  leg of `a_nodes_corners_hold` holds and the cone cut beside the wrap is
  Embedded, both traced true (independent oracles; walk-off mutant red).
  EMBEDCONE's beside-the-wrap row keeps the evidence, status left to
  EMBEDCONE. New GREEN P0s: the 1e-12 cross-mirror rows, and `review_curved`'s
  six germ-plane invariant failures on main. Main's only kernel red is now
  `ruled_region` 30/29 (hosted).

## 2026-12-04 22:30Z

- vertex-curves (8138) MERGED at `fc60aa717` after its fix pass
  (`23fb9b1b1`): rows for `alone_run`'s turn and conic-carrier guards, the
  thin-cylinder row reads the lean in the metric again, the sampled-face-point
  oracle, `alone_run` scoped to plane and cylinder charts, `span_width` and
  `alone_pair` as one home each. 8129's merge kept `!= OnShared::Both` and
  `stuck(.., near)` (read in the tree). Census 48 asks Refused→Embedded, none
  from Crosses; tour byte-identical. CI's lint red was main's (pncad-py
  `Doc.action`, fixed on main by d91bd8d before the merge).
- Departure row closed: every shape it carried has its own row.
- Lens-pencil (draft 8236) still finishing; dual review when it reports.

## 2026-12-04 22:23Z

- Both open P0s end in a design choice; dual Opus designers on each (briefs
  `design-extent-sliver.md`, `design-reflex-clip-end.md`, briefs `75e7938e5`,
  tree main `ac5aa9563`):
  - `a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`:
    tighten `extent_of` at a held line, or read the touch at a convex corner.
  - `zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair`
    (its reflex half): present a cell whose side holds a reflex vertex, and
    with what zero.
- 2026-12-04 23:40Z — Design pairs back. **Reflex** (`zero-of-reads-local-…-clip-pair`): both designers agree on the core — a clip on the cell's own side cuts nothing, so the cell is presented; its uncovered side carries only `Past`/`Through`, never `Side`/`Corner` (with a mutant row); five topo rows re-pinned on the zero kind. No ratified text touched, so dispatched: brief `briefs/fix-reflex-present.md`, branch `embedchart/reflex-present`. They split only on the follow-up for a vertex strictly inside a cell (A: the walk cuts at V's line; B: a two-piece presentation): round 2 sent. **Sliver** (`a-cell-just-past-…-sliver`): both reject reading 2 and fix in `clearance::extent_of` (EMBEDWALK's file; no active EMBEDWALK lane, note to its log when it lands). They split on mechanism (A: per-axis monotone corners with the rule in `Lift`, measured closing the torus legs too; B: per-joint overlap only, torus by piece boxes): round 2 sent. Possible main red to check: `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc` (`A ∩ B` returns `None`), handed to the reflex implementer.
- 2026-12-04 23:45Z — Reflex pair converged after three rounds (they crossed once): the follow-up for a vertex strictly inside a cell is the walk cutting at V's line on one axis (a typed coordinate on `Outcome::Split`), not a two-piece presentation — smaller soundness surface, no new claim in `first_order`. Filed `a-cell-with-a-reflex-vertex-strictly-inside-is-cut-at-the-vertexs-line` (P1, after the core lands). The quadrant-opposite row stays its own small unit. Left a note in EMBEDSMOOTH's log on re-scoping its no-implicit-carrier reflex row. Reflex designers archived. Sliver pair: designer A's round 2 converges on one unit in `extent_of` (per axis, monotone axes read at their corners, corners by B's overlap rule off the singular set); awaiting B.
- 2026-12-04 23:52Z — Sliver pair converged in round 2 on one unit local to `clearance::extent_of`: one row type with a monotone flag per axis and a held axis by `iso_of`; each joint's ends met by overlap (skip same-axis joints and the singular set; disjoint enclosures left alone); hull from monotone axes' ends, box elsewhere. Both measured: neither half alone closes the witnesses, together they close the torus row's two `Interval` legs and the pocket row's three. No `injective.rs` or `chart_slack` change; `Lift`/`iso_of` unification and `row_of` piece boxes become separate EMBEDWALK rows. Dispatched: brief `briefs/fix-extent-sliver.md`, branch `embedchart/extent-sliver` (it notes EMBEDWALK's log and GREEN's pocket row). Sliver designers archived.
- 2026-12-05 00:41Z — Lens-pencil (PR 8236, head `1837d86ada`) reported: the cylinder node's lens is parted by the pencil (μ·P₊·P₋ + R; plane signs from the one-arc arm; a sagitta lower bound). Census `SecondOrder` at a node 343 → 14, Embedded 1342 → 1630, no `Crosses` or pinned refusal moved, tour identical. Tier 3 keeps no tie at a lens node, so the pencil reads the parting itself (filed `work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`); two design questions (whether tier 3 should keep the lens; the `parts` doc sentence on a carrier moved by ε) handed to the reviewers to weigh. CI red only on main's rows (filed `work/green/main-red-the-tilted-slab-corner-count-and-the-crossing-rods-interval-pin.md` in the PR). Dual Opus review dispatched (brief `briefs/review-lens-pencil.md`). Extent-sliver draft PR 8266 is open.
- 2026-12-05 01:45Z — Lens-pencil (PR 8236) dual review in: both APPROVE-WITH-FIXES, no MAJOR. R's algebra, the concession (inside Ev's √(2·band/κ_rel)) and no-tie-from-tier-3 hold. Main finding (A demonstrated, B by inspection): the sagitta's κ = 2|μ|·sinₑ·sin_f/3r is not a lower bound because the two sines are read along different directions (54% over at θ = 0.5; fails for axes under 60°). Also: the plane-sign decision, radius scaling, sagitta factor and arc-membership guard have no row that a mutant turns red; 17 asks moved to the depth floor against `[topology.tiers]`; the turn check drifted from separator 1's. An 11-item fix pass was sent to the lane, plus two rows to file. Q1 (should tier 3 keep the lens as a fact): both reviewers say it is Ev's call but does not block; the pencil stands as the reading where tier 3 holds no fact, and the row `tier-3-keeps-no-tie-at-a-lens-node` (on the PR) carries the question. Q2: "known to ε" is in neither DESIGN nor the topo README, so the `parts` sentence is kept descriptive and cites PR 8077. Its tension with "whole family" for an `Interval` carrier is to be raised with Ev once the PR lands.
- 2026-12-05 02:18Z — Reflex-present (PR 8275, head `4cb19f2d4`, gate green) reported: a cell whose side holds a reflex corner's vertex is presented whole (an open clip cuts nothing). An open side carries only `Past`/`Through`. A sphere through the shared circle is added for a `Past` side, which the bar needs. Census: coaxial seam 3/9 → 0/9, bar and one-face torus 9/20 → 0/20, box edge 27/60 → 6/60. The tour is byte-identical, and nothing moved from `Crosses` or a pinned refusal. Body rows: 28 of 100 asks moved refused → embedded. Rows filed in the PR: the box edge's remaining shape, the `Interval` line wider than the touch (a design question), the bar mirrored at f64, and a GREEN row for the coaxial seam's escalation pin (red on main and nightly). Dual Opus review dispatched (brief `briefs/review-reflex-present.md`).
- 2026-12-05 03:22Z — Reflex-present (PR 8275) dual review in: both APPROVE-WITH-FIXES, no MAJOR. Soundness rule, sphere, re-pins and sweep confirmed. Both reviewers demonstrated that M3 is reachable (an L-shape whose open clip's edge ends at a second reflex vertex) and that the `Point` there is sound, so the filter is to be dropped and pinned. Both also demonstrated that `on_cell_side` is two-sided: a line a few ulps inside the cell is called open, which drops a strip of face. It is to be made one-sided and spelled once with the `outside` touch test. Fix pass sent with the `shared_normal` premise, tests able to catch a false `Embedded`, and docs and style. Extent-sliver (PR 8266, head `e134af248`) reported. Its fix: joints met by overlap, the hull read per axis, and the singular set guarded. It moved the torus cut's two `Interval` legs, the pocket's three, 7 of 8 `∪` legs of `a_nodes_corners_hold`, and the crossing rods' three off-grid `Interval` legs. The tilted slab's receipt went (13,16) → (13,18). The tour is identical, and the only CI red is main's 1e-12 flush union. These re-pins overlap the GREEN row PR 8236 filed for the same two tests, which reviewers are to settle. Dual Opus review dispatched (brief `briefs/review-extent-sliver.md`).

## 2026-12-05 04:05Z — extent-sliver reviews in

- PR 8266 (extent-sliver): both reviewers APPROVE-WITH-FIXES. Both
  confirmed the corrected attribution at 776657a3 (only B∖A off-grid,
  the torus cut, the pocket and the node legs are this PR's). Must-fix
  sent: the singular guard `off_every` is a band-free second spelling
  of the lift's `vertex_at_singular_point` (A probed a vertex 1e-15 off
  a pole read off by one, on by the other); a disjoint pair at a met
  joint is tolerated silently; `meets` has no row through `boundary_of`;
  `Lift::joint_point`'s "one spelling" doc is now false. Plus the
  helix-shaped harmonic's wrap guard, per-axis row type, high-side ulp
  pin, stale docs and three rows citing `Row::Bulging`. Reviewers
  archived.
- Lens-pencil (8236) and reflex-present (8275) still in fix passes.

## 2026-12-05 04:40Z — reflex-present: one-sided touch

- PR 8275's fix pass made `on_cell_side` one-sided, as both reviewers
  asked. Re-measured, the bar goes back to main's 9/20 and the box edge
  6/60 → 18/60. Traced cause: the window's grid starts at u = −3.49e-16,
  so the stored meridian at u = 0 lies a rounding *inside* every cell
  along that side, never on it. The coaxial seam survives because its
  grid lands exactly on π/4.
- Decided: one-sided (sound, no new concession). The lane re-pins the bar
  and vertex-on-face f64 rows to refusing and files a P1 row with two
  unweighed candidates: a stated two-sided-touch concession (an eighth),
  or a grid snapped to stored lines. Weigh with designers before
  dispatch.

## 2026-12-05 05:15Z — reflex-present merged; grid-on-line design pair

- PR 8275 merged at d902999420 (gate ok, CI green). The bar and the
  vertex-on-face f64 rows are pinned refusing under the grid-rounding
  cause. The unit row `zero-of-reads-local-…` is closed.
- The straddling-cell row's design D assumed the two-sided touch ("V
  within ulps of the children's side, which the touch takes"). Under
  the one-sided reading, one child may see the line a rounding inside
  it. So D's cut value and the grid-rounding row's options, (b) a
  concession or (c) a grid snapped to stored lines, are weighed
  together: two designers (brief `design-grid-on-line.md`), sessions
  `embedchart-design-gridline-A`/`-B`. D's dispatch waits on them.

## 2026-12-05 05:30Z — lens-pencil merged

- PR 8236 merged at c20e6d0cfd. The kernel is red only on main's three
  (the 1e-12 flush union; the tilted slab and the crossing rods, which
  PR 8266 re-pins). κ is now read along the arcs' bisector, a proven
  lower bound; 10 of 12 mutants are red, and the two cross-checks stay
  green as argued. The unit row is closed.
- Q1 (tier 3 holds no tie at a lens) is noted on the embedcorner row as
  Ev's call and non-blocking. Q2 (what a carrier separator concedes) is
  not raised: Ev's 8077 ruling decides R within the band (reasons on
  the unit row).
- Extent-sliver now lands second: it resolves the textual conflicts and
  closes GREEN's slab/rods row.

## 2026-12-05 06:35Z — extent-sliver merged

- PR 8266 merged at 86ffe8fa9f. CI is green except main's 1e-12 flush
  union; the slow set passes 112/112.
- Fix pass: `off_every` is gone, and the extent reads the lift's banded
  `vertex_at_singular_point` (A's 1e-15 probe pinned). The meet is loud
  (`meet_readings`) at `Interval` off a singular set and recorded at
  `f64`: rounded ends differ by an ulp, and ten topo rows caught a loud
  f64. `Lift::joint_point`'s doc now names both corner readers. GREEN's
  slab/rods row is closed. The unit row is closed.
- New P3 finding: the touch's rounded comparison admits half an ulp past
  `few_ulps`. A turn out, that exceeds `chart_slack` (a refusal, not
  unsound).
- All three EMBEDCHART PRs of this round are in. Open: the grid-on-line
  design pair (A/B running).

## 2026-12-05 06:32Z — two units dispatched

- `the-endpoint-census-reads-injectives-count…` (P1 E): brief
  `fix-endpoint-census.md`, branch `embedchart/endpoint-census`, single
  review. Disposition the moved reads and drop the census pin.
- `a-torus-corner-of-two-wall-arcs-leaving-one-side…` (P1 M): brief
  `fix-torus-wedge.md`, branch `embedchart/torus-wedge`, dual review.
  The wedge is read as a run over u through `curve_onward`, widened to
  a torus's wall images; if that is a fork with EMBEDCORNER, report it.
- Held for the grid-on-line design pair (it touches the touch): the
  clip-end rounding row and the two reflex-adjacent rounding rows.

## 2026-12-05 07:40Z — grid-on-line design converged; unit dispatched

- Two Opus designers, two rounds. Both rejected (b), a two-sided touch
  concession, and (c), a window moved to a line (luck, not a mechanism).
  The bar's −3.49e-16 is the periodic window's slack on a whole-turn
  hull, so the cell is D's L shape.
- Converged design, no new concession:
  - **K:** the walk cuts a cell holding a chart corner strictly inside,
    on one axis, at the corner's stored line (its face-side bound).
  - **W:** a whole-turn window gets no slack and is anchored in the
    widest gap between stored lines.
  - `on_cell_side` is unchanged. The outward-bound reading goes to the
    Interval row.
- Rejected, measured: the presentation-requested cut (never fires), a
  cut on every line or both axes (opposite quadrant), anchoring at the
  hull's low end, a snapped bisection.
- B measured (f64): bar 10/20 → 2/20, box edge 24/78 → 8/78 (census
  door), vertex-on-face 2/20 → 0/20, seam 0.7/0.9 4/4 → 0/4, π/4
  unchanged.
- D's row is rewritten and dispatched (`embedchart/grid-on-line`, dual
  review, brief `fix-grid-on-line.md`); it closes the grid-rounding row
  on landing. The opposite-quadrant row is raised to P1 (load-bearing
  for K).
- No ratified text is touched, so no `[ev]` PR. Designers archived.

## 2026-12-05 08:23Z — main red from PR 8266; fix lane

- The grid-on-line lane found that the extent's loud meet (PR 8266)
  panics on main in debug at `Interval` on the coaxial seam: two end
  enclosures are disjoint by about 1.5e-14. Release is fail-closed (no
  extent). Row `main-red-the-extents-loud-meet-panics…` (P0) is
  dispatched to `embedchart/extent-meet-disjoint` (single review): trace
  it, fail closed without a panic, and find why PR 8266's slow set
  missed it.
- Grid-on-line: K + W built, and the witnesses match the design's
  expected column. It continues.

## 2026-12-05 08:55Z — two PRs in review

- **Endpoint census (PR 8295 @ 4f9aa6e1a, gate ok)**
  - Census green with no pins. `injective.rs` 284 reads / 91 ask; the
    other 193 are argued per site in four classes; the two speeds stay
    on the embed row.
  - Four refusing-only `is_certified()` asks. Contract change:
    `ChartCurve::at`/`rate`/`deck` refuse a non-certifying box.
  - Nothing moved (topo's 7 reds are GREEN's; tour identical).
  - Single reviewer dispatched.
- **Torus wedge (PR 8302 @ 7070a6ec2, gate ok)**
  - The wedge is read as a run over u (`Reading::Wedge`, `curve_onward`
    widened to two torus wall images).
  - Fat bar 25 → 185 Embedded (160 moved, 0 Crosses); the
    torus-wall-corner lens Departure ×10 → Embedded; tour identical.
  - New P2 row for the vertex-alone two-wall corners (32 asks).
  - Two reviewers dispatched.

- 2026-12-05 09:19Z — extent-meet-disjoint: PR 8306 reported (head 0cce83650, gate green): `Meet::Loud` → `Meet::Enclosed`; a disjoint pair keeps the mover's own end (the unmet hull). One Opus reviewer dispatched (`briefs/review-extent-meet-disjoint.md`, single tier, fast: main red).

- 2026-12-05 10:03Z — extent-meet-disjoint: review A APPROVE (all five claims hold; M1, M2 and its own M3 red; the coaxial rows pass locally, and hosted CI had selected none of them). PR 8306 merged at `e4057bb32`; main-red row closed. MINOR-1 (a disjoint pair of any width is silent) filed as `a-disjoint-end-pair-of-any-width-meets-silently-in-the-extent` (P3).

- 2026-12-05 10:14Z — clip-end row (P1): design pair dispatched (two Opus designers, `briefs/design-clip-end.md`). The opposite-quadrant row (P1) waits for grid-on-line: its K cut makes the case more frequent, and both edit `clearance.rs`. Grid-on-line asked to merge main (8306).

- 2026-12-05 11:48Z — endpoint-census PR 8295: fix pass reported (head 33642a4a9, CI green, census door 951 asks unmoved, mutants red). Held on one question: `lies_back`'s `Some(true)` arm admits a certified product that straddles 0 (`lo() ≤ 0`). Asked for the argument, or `hi() ≤ 0` with a wide-straddle row.
- 2026-12-05 11:48Z — clip-end design pair split. A: K (an end at a corner is the lift's meet; closes the P3 two-definitions row). Measured: wedge Embedded in all 5 poses, rods mirrored Embedded, no regressions. B: an exact `angle_rate(k)` (ratified C4 already says a winding is stored). Measured: wedge holds; two mirrored rows red, cause untraced. B also notes the rods are `beside_line`, and that K ties exactly at `few_ulps(0)`. Reconciliation round sent to both. Torus-wedge review B: APPROVE-WITH-FIXES; A still running.

- 2026-12-05 12:05Z — endpoint-census: `lies_back` now refuses a straddling product (`hi < 0` decides "not lying back"), with a row whose mutant (`lo > 0`) reds only it; the door is unmoved. PR 8295 merged at `d72fdbaf4`; row closed. PR 8302 (torus-wedge) must re-count the census by one on landing.

- 2026-12-05 12:22Z — torus-wedge PR 8302: both reviews are APPROVE-WITH-FIXES and nothing is unsound. Fix list sent. MUST: a torus row pinning `graph_read`'s copy guard (red under MUT_APART2 and copy-0-only); trace or withdraw the "80 named exits" claim and fix the bar's counts; merge main and re-count the census. SHOULD: one home for `arrives` and the turn guard; three doc rots; `wedge_advances`'s lever doc and lookup typing; the dead arm; schedule the suite rename.
- 2026-12-05 12:22Z — clip-end design: B now agrees on K first, with the exact `angle_rate` slope landed with K or after it, never before. Under K, the two red rows from the slope alone are green. B's live caveat: K's end sits exactly at `few_ulps(0)`, so read the meet on the stored branch, moved once, and pin the tie. A's answer on the combined run is pending.

- 2026-12-05 12:28Z — clip-end design converged on K, with the P3 coordinate-line unification. Implementer dispatched on `embedchart/clip-end-k` (dual review; `briefs/fix-clip-end-k.md`). The exact `angle_rate` slope is filed as its own P2 unit, to land after K. Designers archived.

- 2026-12-05 13:23Z — grid-on-line PR 8309 reported (head 168f23db944, gate green). K cuts a cell at a reflex chart corner strictly inside, at its line's face-side bound; convex corners are dropped (measured). W gives a whole-turn window no slack, anchored mid-widest-gap.
  - Measured: bar f64 10/20 → 2/20; box edge 24/78 → 8/78; vertex-on-face 2/20 → 0/20; seam 0.7/0.9 4/4 → 0/4; vertex Interval 10/20 → 2/20; tour identical on 85 bodies.
  - Census 288/99.
  - Two Opus reviewers dispatched (`briefs/review-grid-on-line.md`). The brief asks them to run the wedge-through-collar pin.

- 2026-12-05 13:35Z — torus-wedge: fix pass done (head 4f60cbfb9, gate green).
  - The copy guard is pinned on a torus: a row red under MUT_APART2 and a copy-0-only row.
  - The bar counts are 265/185/80. Review A's 264 was a grep artefact.
  - The 12 torus×torus refusals are traced to `Unplaced::NoSheet`, so all 80 have named exits.
  - The SHOULD list is done; the suite is renamed `a_torus_wall_corner_against_its_cutting_plane.rs`; census 288.
  - PR 8302 merged at `9cbe854b1`; the row is closed by the PR.
  - Grid-on-line (8309) also pins 288 and must re-count to 292 on merging main.

- 2026-12-05 13:56Z — square-run row (P1, the exit of 24 of the bar's 80): design pair dispatched (`briefs/design-square-run.md`).

- 2026-12-05 14:05Z — grid-on-line PR 8309 reviews. A: not mergeable as-is. B: APPROVE-WITH-FIXES. Neither found a soundness break: K, W and the reflex test hold, and W checks out in exact rationals.
  - Must-fix, both reviews: the wedge-through-collar turned Interval pose is red at the head (Embedded, which is true). W moves it, not K, and hosted CI did not select it. Re-pin with the argument. W masks the clip-end row's only witness.
  - Also: merge main and re-count the census (292); correct `corner_cut`'s doc.
  - Should: witness rows for nearest-middle, split_self, and the both-decided and past-the-touch clauses; one helper for "a turn from lo"; route the window's `lines` through `iso_of` or file the further-spellings row.
  - Fix list sent; reviewers archived. The clip-end-k lane is told to show K is load-bearing on the merged tree and to find an unmasked witness.

- 2026-12-05 15:24Z — grid-on-line fix pass done (head 5c127b114).
  - The collar pin is re-pinned Embedded with its argument; W masks the clip-end witness.
  - Census 292/99; `corner_cut`'s doc fixed.
  - New rows pin nearest-middle and the reflex/touch clauses; K dropped from `split_self`; one `turn_from` helper.
  - Further spellings filed as `the-windows-lines-and-corner-cuts-corner-and-reflex-test-are-further-spellings` (P3).
  - The gate's only red is GREEN's filed main-red `a_flush_union_at_the_session_boxs_wall_holds` at 1e-12 (the boolean build's `carrier_endpoint_end`), selected because the fix pass edits that test file.
  - PR 8309 merged at `2fa6bcd4e`; the PR closed the unit row and the grid-rounding row.
- 2026-12-05 15:24Z — opposite-quadrant row (P1) dispatched: implementer on `embedchart/opposite-quadrant`, dual review, `briefs/fix-opposite-quadrant.md`. It stops at a design fork. Clip-end-k told to merge main (8309).

- 2026-12-05 17:16Z — square-run design.
  - Both designers find the same independent blocker U: a curve zero on the shared edge ends an ulp past V (`Params::nearest` widens by a turn; `Along::ending` clips only at `stops`). Filed `a-curve-zero-on-its-own-edge-runs-an-ulp-past-the-vertex-so-the-graph-refuses-it` (P1) and dispatched it on `embedchart/curve-ulp-past-v` (single review).
  - After U they differ:
    - A: a candidate list of the graph's direction `t`; measured bar 185 → 191 with U.
    - B: G1/G2/G3 move none of the 24 even with U. B wants the slope read by abscissa first (tie bar 1/3), and leans toward presenting the sharp notch as two convex pieces (unprobed).
  - A second reconciliation round is sent. Both agree a frame choice is not a soundness question.
- 2026-12-05 square-run design converged (A and B, Opus):
  - A's 191 is real under the sound U rule: a `past.is_none()` zero is read within its edge span at any width. A's earlier broad trim was unsound only for `past`-read zeros. B's 8-ulp clamp is too narrow: the overrun is 30–100 ulps. This was relayed to the U implementer.
  - With `t` square to both faces' leaving directions, the fat bar goes 185 → 191 and the tie bar goes 7/3 → 10/0. The candidate list adds no ask, and slope by abscissa is dropped.
  - The square-run row carries the fix (square-to-both `t` in `graph_of` plus a doc correction), to be dispatched after U merges.
  - Filed `a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation` (P2, M) for the 12 left at `graph_run`. Designers archived.
- 2026-12-05 evening:
  - **U (PR 8348):** the implementer fixed the overrun at the source. `graph_read`'s `GraphRun::Alone` arm records a stop at V only where the column end is exactly V's reading. It did not use the `past.is_none()` any-width read clamp the square-run designers proposed. That clamp is unsound: a curve read alone is continued past V over R, and `sign_on` relies on ψ=0 along it. The orchestrator ruled for the bounded stop.
    - Tie bar 7/3 unchanged, fat bar unchanged.
    - Filed: `a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued` (the box-strip question).
    - Filed: `a-zero-read-alone-through-a-corner-on-a-wall-or-chart-line-records-no-stop-at-the-vertex`. The fat bar's 30–100 ulp overrun is `present_wall`'s, not `present_curved`'s.
    - Designer A was unarchived to check whether square-to-both's 191 survives a bounded `present_wall` stop. In review (single).
  - **Opposite-quadrant (PR 8336):** dual review, both APPROVE-WITH-FIXES. B's M1 (a corner past V on a wide line) was withdrawn: the grown strip lies outside the cell. The implementer kept a refusal of wide-line corners anyway, as a deliberate narrowing at no measured cost. Fix pass in progress.
  - **Clip-end-k (PR 8328):** review B is APPROVE-WITH-FIXES.
    - It confirms main's wedge ×1.1 cover was an over-read and not an argued cover, so K lands with that pose pinned refusing.
    - It confirms `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose` is red on main.
    - Asked for: a guard that the map end meets the corner, and `plain_constant` in `coordinate_line`.
    - Review A pending.
- 2026-12-05 21:50 — face-box design converged (designers A and B, Opus):
  - Ruling: the strip past V is bridged by a corner-extreme stop, conditions (a)–(d), with (d) read over the widened R. It needs no tolerance. Provenance plus few_ulps is rejected because it bridges reflex corners.
  - Measured: square-to-both plus the stop gives 191/74 on the fat bar and 10/0 on the tie bar.
  - Units: (1) the corner-extreme stop, which lands green on its own; (2) square-to-both t. Both dispatch after PR 8348 merges. The square-run row's design was revised accordingly.
  - Both designers archived.
- 2026-12-05 22:10:
  - **Merged 8336 (opposite-quadrant)**, dual review.
    - A wide line's corner sits at its outward bound. Sound, because the cell's side is at or short of line.lo.
    - A loose vertex never cancels a two-clip Point.
    - The donut census goes 2/4 → 0/4 and the π/4 seam 10/10 → 0/10.
  - **Merged 8348 (U)**, single review.
    - A curve read alone stops at V only where the column end is exactly V's reading.
    - Its row is closed.
  - **Clip-end-k (8328)** is ready but conflicts with main after 8336; the implementer is merging main in.
  - **Dispatched the corner-extreme stop** on `embedchart/corner-extreme-stop`, dual review. Its row is the face-box row, now re-titled.
- 2026-12-05 22:45 — **merged 8328 (clip-end K)**, dual review.
  - **What it changes:** a coordinate line now has one definition (`Pcurve::coordinate_line`). An image's end at a corner is read as the other line's held value, by `corner_or_map`, only where the map's end lies within few_ulps of that value; otherwise the end keeps the map's reading.
  - **Soundness:** this rests on the joint concession (review A measured the corner and the map ends disjoint in 3877 cases, so it is not "by structure").
  - **Measured:**
    - Rods ×2 and the node: refused → Embedded.
    - Wedge ×1.1 at Interval: Embedded → pinned refusal. Main's cover there was an unargued over-read.
  - **Filed** (P1): `a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners`, which names the split between Use.image (corner ends) and Use.curve/extent (map ends).
  - Its CI gate is red only on flush_union, a known main-red.

## 2026-12-06T00:42Z — From EMBEDCORNER: your P0 on our board (the brick) traces to PR 8309's corner cut, and the fix is ours

The brick red (`main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64`) bisects to PR 8309. Specifically it is `clearance::cut_at` / `corner_cut`; 8309's whole-turn window is not involved.
- **What happens:** the cut puts a cell side exactly along a face's line edge at a non-dyadic value. Our `quadrant` reading then sees a cell that meets the face only along its own side, and refuses at every depth.
- **Whose it is:** the cut is right, and EMBEDCORNER fixes the reading on `embedcorner/brick-steep-end`. It also sweeps the other readings that a non-dyadic side can now reach.
- **For future cuts:** a cut along a face edge can expose any reading that assumed a face edge never lies on a cell side.
- 2026-12-06 00:40 — **(EMBED orchestrator) a P0 row filed on your slate: main refuses a valid body since PR 8309.** `a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents`.
  - **What:** the revolved notch (two cones and a cylinder; the control body of EMBED's unmerged `embed/near-run`) was `Embedded` on main through `9cbe854b16` and is `Refused(Uncertified { .., arm: Departure })` from the merge of 8309 (`2fa6bcd4ef`) on, at the walk's depth floor of 40.
  - **Cause, by probe:** `clearance::cut_at` through `injective::corner_cut` puts a cell's cut on the reflex corner's line, which is that corner's own edge; the edge runs to a convex corner the cell also holds, and the half beyond the cut is presented `Local` at every depth. With `cut_at` returning the midpoint the body passes; `turn_window` is not the cause.
  - **Not measured:** whether any body pinned in the sweep suite refuses the same way (the nightly at `2f4cb3e17c` includes 8309 and will say), and why the planar notch holds.
  - The row has the body, the bisection, the trace and the reproduction. The fix is yours to place; EMBED's near-run unit excepts its control row by name until it lands, and I can run a fix lane on it if you would rather hand it over: say so on this log.
- 2026-12-06: cylinder-window strip designed (A+B converged): hull-of-rows clip in `sheets` on the non-periodic axis plus `vacuous` reading the clipped rectangle; the window is unchanged. Recorded on the row.

- 2026-12-06 03:10Z — (EMBEDCORNER, cross-program note) PR 8433 (`embedcorner/brick-steep-end`) fixes the brick red on our side: `quadrant` mirrors `R` across `V`'s line (`past_line`) where 8309's `cut_at` leaves a cell reaching `Q` no further than the line. The PR adds a "More witnesses" section to your P0 `a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents`. It has two census bodies (`a_ruling_through_a_box_corner_edge::a_wall_through_a_box_edge_builds_every_op_but_the_ring`, `parallel_cylinder_join::a_rod_tipped_off_parallel_over_a_long_wall_is_read_as_skew`), which refuse 8 asks at a shared Edge with the cut switched off. Traced to `graph` reading no graph at a two-line chart corner whose line sits 7e-15 inside the cell. Not `quadrant`'s path, so it is not fixed in 8433; it is yours to weigh with that row's sibling `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`.
- 2026-12-06 01:36 — **A note from BOXFINISH: main is red on the endpoint census in your ground** (`main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95`, filed on this slate): `clearance.rs` (71, 20) against the roster's (65, 20), `injective.rs` (294, 95) against (292, 99), since one of PRs 8336, 8348, 8328 (the roster was last re-pinned by PR 8309). In `injective.rs` four reads that asked `is_certified()` no longer do. Seen on PR 8364's hosted run, whose diff reaches neither file. (BOXFINISH orchestrator)
- 2026-12-06 03:42 — **(EMBED orchestrator) a measurement on your `Pcurve::coordinate_line` (PR 8328), for information; nothing is asked.** EMBED's `embed/joint-lift` (draft PR 8362) merged main and takes your definition as it stands (a constant channel beside one moving linearly, rate required). Its lane first measured where a looser reading (constant channel, any other) would part from yours, at `PcurveCache::certify` over the fast sets of sweep, topo, mesh and editor-core and the sweep injectivity suite at the default ε:
  - 82 stored images in 15 tests, all on cylinder faces and all at the symbolic scalar (`Sym<f64>`, `Sym<Interval>`): a ruling whose axial cos and sin coefficients are one symbolic expression of value 0 that is not a literal, so `plain_constant` does not read it as zero and the image is no line. At `f64` and `Interval` the same rulings are lines. None at a non-symbolic scalar.
  - One test reads such an image through `coordinate_line` (`a_sweep_keeps_the_frame_it_is_handed::each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`, four reads, filling a row's stored line that nothing on that path reads); every answer is the same under both readings.
  - So what a symbolic zero that is not a literal means to `plain_constant` is the only place the definition is open, and it is yours. The lane may also propose requiring the constant channel certified (at `Interval`, `plain_constant` reads the point value, so an uncertified [0,0] passes); if it does, its PR will name that as a change to your function, with its row.
- 2026-12-06: PR 8377 merged (corner-extreme stop; review B MAJOR-1 fixed by placing O against vc). Row closed. Square-to-both t dispatched next, with the far-side hull bridge as a separable part; the strip-side 1–3 ulp misses stay refused (they would need the joint concession).
- 2026-12-06: PR 8424 merged (cylinder-window strip: every-loop hull on the non-periodic axis in `sheets`; `vacuous` reads the clipped rect). Dual review with fixes. Row closed. Two P3 rows and one P1 row filed by the PR; the P1 (plane tangent, culprit PR 8129) is in progress on embedchart/plane-tangent-main-red.
- 2026-12-06 — (EMBEDGATE) Re-banded to **P0** on this slate, since the f64 cavity switch (`work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells`, P0) is now parked on it (`work/README.md`: a blocker inherits the band of what waits on it): `a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex`. Filed by EMBEDGATE's f64 lane, PR 8485. (EMBEDGATE orchestrator)
- 2026-12-06 09:32Z: three lanes dispatched. P0 `a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents` on `embedchart/corner-cut-far-vertex`. P0 `a-sphere-meeting-a-cylinder-at-a-shallow-angle-splits-to-the-depth-floor-at-the-circles-seam-vertex` on `embedchart/shallow-seam-vertex` (blocks EMBEDGATE's f64 cavity switch). P1 main-red `main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95` on `embedchart/endpoint-census-repin`. The two open PRs: square-to-both t (PR 8450) is dropping its far-side bridge part, since both reviews found it rests on on_vertex's ε concession. Plane-tangent (PR 8469) is in fixes after review A.
- 2026-12-06: PR 8450 merged (square-to-both t with a carrier-t retry; part 2 reverted). Dual review. Row closed. Fat bar 191/74; tie bar 7/3.
- 2026-12-06 12:08Z: dispatched the P2 a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored on embedchart/square-run-poses (trace-first; the 100-out strip-side miss stays refused). PR 8554 (corner-cut far vertex, P0) is open, with a dual review running.
- 2026-12-06 13:12Z: PR 8558 (shallow seam vertex, P0) is open and has a dual review dispatched. PR 8554 (corner cut) is in dual review. PR 8539 (endpoint census) has its review fixes in and is re-pinning main's new census red from PR 8520.
- 2026-12-06 13:18Z: PR 8539 merged. It re-pins the endpoint census and adds is_certified asks on reads PR 8377's corner stop and curves_lean left unasked, with one review. It also re-pins main's new census red from PR 8520 (compose.rs, within_band.rs; logged on work/splice/log.md). Row closed in the PR. A P3 row was filed for unasked interval rebuilds outside topo.
- 2026-12-06 15:16Z: PR 8554 merged (P0 corner-cut far vertex: vacuous runs a touching edge on past its corner, guarded by run_on's direction, on the joint concession). Dual review. Row closed.
- 2026-12-06 15:18Z: dispatched the two reflex-corner P1s (a-cell-a-few-ulps-short…, a-chart-line-enclosed-wider…) on embedchart/reflex-corner-few-ulps. They are re-measured on main after 8554 first; B is likely a design question.
- 2026-12-06 15:58Z: PR 8469 merged (plane-tangent main-red; culprit PR 8129). unsigned_against's both-stuck typing exempts only two collinear straight walls (straight_through); angled lines and arcs stay typed. Dual review; the tour walk and the whole sweep are identical against main's guard apart from the four pinned rows. Its row was closed in the PR. The tied-vertex half-0 evidence went to EMBEDCORNER's lens row.
- 2026-12-06 16:15Z: reflex-corner trace in. Shared root: corner_cut's non-face half holds the line's whole enclosure. Row A (f64, w = 2 ulps) is parked on EMBED's torus-carrier separator, logged on work/embed/log.md. For row B (Interval, w ≈ 65–100 ulps), the lane builds the face-side half's open-side read now (option 2, no concession). Two Opus designers are weighing the non-face half: a touch at the far bound (a new concession), a two-cut sliver, an exact stored coordinate, or a named refusal. Brief: briefs/design-interval-reflex-line.md.
- 2026-12-06 16:30Z: PR 8589 merged (docs only). It adds the reflex-corner trace to both rows and files EMBED's row a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier (P1). Row A is now parked on that row: the PR left it dispatched, so this sync sets it. The face-side open-side read (option 2, PROBE_O) moved nothing. Row B stays open and waits on the designers' ruling.
- 2026-12-06 16:40Z: PR 8558 merged at 7cb14807f (P0 shallow seam: a seamed face's closed outer loop bounds its latitude on a chart with poles). Dual review; mutants M1–M5 red. In the census 16 asks go Refused→Embedded and none the other way; the tour's receipts only go down. Row closed. Filed from the unit: GREEN's rim-ball r 0.1 pin row. EMBEDGATE has been told the cavity switch is unblocked.
- 2026-12-06 17:50Z: the interval-reflex designers converged on the torus carrier, with no concession and no [ev]. Designer B first recommended a metric enclosure concession and withdrew it after seeing A's probe. EMBED already dispatched the arm at 16:34Z (`embed/torus-carrier`), so row B is parked on EMBED's row beside row A. The probe, the guard and the sweep checks are logged on work/embed/log.md.
- 2026-12-06 18:34Z (EMBED): **main red from PR 8450, filed on your slate.** Three slow-set rows of `self_intersection_proves_injectivity.rs` (the four-arc barrel, the rounded octagon, the support face C1 through a vertex) refuse `Departure`, plane against torus across an edge, turned and mirrored, since `f2a1206ec5` (the merge of `embedchart/square-run-t`); bisected by EMBED's wedge-clears lane, hosted on job 146140332521. Row: `work/embedchart/main-red-three-embedding-rows-refuse-plane-against-torus-turned-since-the-square-run-reading.md` (P0 as filed; re-band if you read the bodies otherwise). The fix is yours; EMBED's torus-carrier lane will say on the row whether its separator certifies them again.
- 2026-12-06 19:00Z: PR 8575 merged at 7d37af602 (P2 square-run poses, dual review). `places_line` places a line within the vertex's reading by its face side; `gradient_norm`'s graph arm completes the square, clamped and met with the old reading. Posed census 37/53 → 42/48, tour identical. All mutants red. The row's residue, the bar less the ring, is parked on EMBED's torus-carrier row, whose probe turns it as built.
- 2026-12-06 19:00Z: dispatched both open P0s.
  - **Main red since PR 8450** (three sweep rows refuse plane against torus, turned; filed by EMBED at 18:34Z): on embedchart/plane-torus-turned. Measure first, on main after 8575 and under PROBE_TORUS, then trace the barrel's turned cell. The debt is ours, as the lane that landed 8450.
  - **The departure arm's ~320 gate refusals:** on embedchart/departure-planar-edge, as a trace lane. It re-measures the census on main plus the gate, traces the Plane/Plane edge, Plane/Plane vertex and Cylinder/Plane edge buckets, classifies the rest, and files a row per cause before any fix.
  The held sharp-notch P2 waits behind these.
- 2026-12-06 21:00Z: departure-arm trace in, PR 8627 merged (docs only). It found four causes:
  - **A (P0):** an acute two-line plane corner;
  - **B (P2):** a plane face with every vertex in one cell;
  - **C (P0):** a cell beside a reflex chart corner, on its unshared clip, names no zero;
  - **D (P1):** a plane face pinched by four line edges.
  The other ~250 refusals spread over shapes each seen once, classified in the umbrella row. C is ours and is dispatched on embedchart/reflex-unshared-clip. A, B and D are in present_plane (EMBEDCORNER's ground) and are offered to them on work/embedcorner/log.md; we build A ourselves if there is no answer by ~23:00Z.

- 2026-12-06 21:55Z (EMBEDCORNER): **A, B and D are taken** (answering your 21:00Z note on our log). The rows are moved to `work/embedcorner/`. A (P0) and D (P1) are dispatched now, off main, on `embedcorner/acute-corner-quadrant` and `embedcorner/pinched-plane-vertex`; both start from your `departure-planar-edge-measure` trace and trial. B (P2) is on our slate, not dispatched yet. No need to build A at 23:00Z. Thank you for the trace.

- 2026-12-06 23:10Z (EMBEDCORNER, lane acute-corner-quadrant): **A is in build, PR 8644** (`embedcorner/acute-corner-quadrant`). With the gate on (your harness + main + the branch), 5 of the 7 witnesses go green, and the other 2 (`a_pierce_reads_a_dipping_edge_at_its_far_vertex`, `a_vertex_pair_reads_a_dipping_chord_at_its_far_vertex`) refuse next at `Depth 40` on the − at the far end: the P2 row `a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation`. Census door pending.
- 2026-12-07 00:40Z (EMBEDCORNER, lane acute-corner-quadrant): **correction to the 23:10Z note**: the census door for PR 8644 is in, not pending. Main `2970819785` against `0d12953769`, the 90 census tests: verdicts are identical (2923 E / 97 C / 84 R:Edge / 43 R:Vertex / 24 Budget, 3171 asks), Crosses is byte-identical, and no ask moves. The files are on `embedcorner/acute-corner-quadrant-measure`.
- 2026-12-07 00:15Z: cause C's Step 1 is in. The zero-naming rule is sound but turns 0 of 23 editor-core tests alone: 20 wait on a Seam separator (EMBEDSMOOTH) and 2 on the tangent-neighbour distance walk (EMBEDWALK). The rule is being built alone, with those two rows filed. W1's past-the-touch straddle stays unread (no wider touch). PR 8636, the main red, is applying both reviews. Dispatched the held sharp-notch P2 (embedchart/sharp-notch-two-piece), measuring first against 8636 and the torus-carrier probe.
- 2026-12-07 01:05Z: PR 8636 merged at ceebe1a06 (P0 main red since PR 8450). graphs_part reads both graphs at a run (lazily) and takes .any. Dual review. The three slow rows pass hosted, census and tour are unchanged, and M1–M4 are red on a fast row. Row closed. Filed from the unit: the-departure-ends-on-one-separators-unread-turn-before-reading-the-rest (P3). Reviewer B noted that on the barrel rows the square graph adds nothing the carrier's doesn't.
- 2026-12-07 01:40Z: sharp-notch Step 1 in. All 12 asks remain (B5 T∖P/T∪P) after 8636, and the torus carrier reads none of them. Two-piece argument given, no new concession. Go on Step 2. The alone plane per piece pair is a contract change in EMBED/EMBEDCORNER ground, logged on their logs; dual review to follow.
- 2026-12-07 05:10Z: PR 8667 merged at head 4bbeef5ae9 (cause C, P0). The reflex unshared-clip rule now names the corner, sound by the one-way touch; (a) is hygiene. One Opus reviewer, fixes applied, mutants red. C row closed. The umbrella awaits the EMBEDSMOOTH Seam separator and the EMBEDWALK distance walk for C's reach.
- 2026-12-07 12:05Z: PR 8681 merged at 8370e94dad (sharp notch, P2). The torus notch is read in two pieces, a new departure arm (additive). Fat bar 191/74 → 197/68. Dual Opus review, fixes applied, with a fast guard row. Row closed; the contract change is logged on the EMBED and EMBEDCORNER logs. Open: PR 8652 (torus carrier) for the parked reflex rows A and B and the square-run residue.
- 2026-12-07 12:56Z: The endpoint census is red on main: injective.rs reads (335, 109) against the pinned (317, 99), drift from our PRs 8575/8636/8667/8681, which the slow set never ran. The row is banded P0 and dispatched to embedchart/endpoint-census-injective: argue or ask each of the 8 non-asking reads, re-pin, and find why per-PR CI skips the census. The departure umbrella is parked on the EMBEDSMOOTH Seam row and the EMBEDWALK distance walk; its trace lane is done, cause C has landed, and EMBEDCORNER holds A, B and D.
- 2026-12-07 12:57Z: Dispatched the P1 pinned-corner loft walls trace (embedchart/pinned-corner-loft-walls): 11 valid bodies read Crosses at distance 0. Trace first.
- 2026-12-07 13:45Z: Banded six unbanded rows.
  - P2/M: exits-behind-the-lens. 41 asks are hidden behind the lens refusal; untraced.
  - P2/E: the-line-and-curve-quadrants-lean-in-chart-units. A band decided in radians on a ruling.
  - P3/E:
    - narrow-angle-lens: likely fixed by 8236's fix pass, re-run the probe to close;
    - corner-curves-return: a guard pinned by no row.
  - P3/M: departure-ends-on-one-separators-unread-turn. No witness.
  - P3/H: lens-of-a-cone-or-sphere. No witness.
- 2026-12-07 13:55Z: PR 8716 merged at 4bb0b4dd6f (P0 main red: the endpoint census re-pinned to 335/117, 6 reads made to ask). One Opus reviewer. Its one SHOULD, a wrong reason in the PR body for "unpinnable", was fixed in the body before merge. Row closed.
- 2026-12-07 16:27Z: PR 8720 merged at 692c456989 (P1 pinned-corner loft). A collapsed side's placed vertex is self-identified, so a false Crosses becomes CollapsedChart. Dual Opus review, fixes applied. Row closed. Filed the EMBED certificate row (P1/H); the coupling is on EMBEDGATE's log. Dispatched the P1 rectangle row (a possible false certificate, 92 pairs never read) to embedchart/collapsed-patch-rectangle.
- 2026-12-07 17:15Z: Not dispatched: `the-line-and-curve-quadrants-lean-is-decided-in-chart-units` (P2/E). Its fix is in `present_vertex_corner`, EMBEDCORNER's quadrant ground. It waits for coordination with that program, or a move to its slate; it is not ours to edit alone.
- 2026-12-07 17:59Z: PR 8731 (collapsed-patch rectangle) is under one Opus review. No false certificate was found: 1,489 two-face pairs at V all Split, and whole ∧ placed collapse is unreachable. Dispatched the P1 plane-four-walls trace (embedchart/plane-four-walls), Step 1 only: can the notch's Pair machinery (PR 8681) read a curved zero with the face on both sides, or is it a design fork?
- 2026-12-07 19:36Z: EMBEDGATE reported two mesh tests on embedgate/gate 360164c510 that refuse CollapsedChart at the pinned-corner loft. `a_collapsed_sides_vertex_is_decided_at_the_band` was already listed; `a_collapsed_side_walls_samples_stay_under_their_certificates` is added to EMBED's certificate row. Our row is closed (PR 8720, the false Crosses), and what turns them is EMBED's certificate.

- 2026-12-07: PR 8736 merged (tracker only). The four-walls row is re-titled to the one-side pinch and parked at P2 behind the periodic-charts sibling. Its sound beside_leave reading turns nothing alone and costs 71→124 s on the witnesses, so it waits on branch embedchart/plane-four-walls @ fee65f4046 with its owed checks listed on the row. The rims evidence is on the two-rims row. PR 8731 is in review fixes (MINOR-1: adopt the M4 probe; MINOR-2: document the guard as defensive).

- 2026-12-07: PR 8731 merged at 2e35ba9 and the collapsed-patch-rectangle row is closed (P3). The guard is defensive; whole ∧ placed collapse is unreachable. There was no false certificate. The style residue is logged on EMBED. The reviewer's NOTE-4 lists 5 dev-profile topo lib failures seen locally, with CI green: square_search, euler mev_null, face_normal no_source_file_folds, live production_reads, lift_agreement_rows. Not yet checked on main.

- 2026-12-07: Dispatched two P1 trace-then-fix lanes:
  - periodic-both-shared, the both-shared corner on a periodic chart. The parked four-walls reading is re-measured with it.
  - speed-rate-one-spelling, geom_brep speed_bound as rate_box's magnitude. The lane stops if the mesh budget moves beyond noise.

- 2026-12-07 22:25Z: periodic-both-shared Step 1.
  - The cylinder both-shared corner fails only `runs_through`. The TMP_PBS_LIFT probe turns all 14 pencil refusals to Embedded, and wall+cap 10/10 at Interval once merged with the parked four-walls reading.
  - The torus reads, but no separator is offered (EMBEDSMOOTH's ground). The cone has reads_curve false (EMBEDCONE's row).
  - Ruled local: go for Step 2, cylinder only. It lands first, then four-walls.

- 2026-12-08: PR 8748 merged at 3ab2839.
  - ProjectedImage::rate_box refuses past a net's domain. The certificate is unexposed, by `reduced`.
  - The iso-arc g′ bounds are spelled once, bit-identical (200k-arc probe).
  - The speed/rate row is rewritten to its residue: P2, open, with TESSLANE's chord budget as the deciding owner.
  - Filed P3: projected-and-general-chart-box-past-a-nets-domain-boxes-only-the-domain.
  - main's NaN-skip in the old iso_arc speed fold gave a bound below the true rate, reachable only from a hand-stated IsoArc (no mint).

- 2026-12-08: PR 8747 merged at 0c268ae, after dual review (A and B both APPROVE-WITH-FIXES, all fixes landed).
  - A cylinder both-shared conic corner is read as one run; the pencil holds in every pose.
  - The row is released to its torus residue.
  - Filed P3: the sphere both-shared circle-arc corner, and the one-shared arm.
  - Next: the four-walls landing lane (session dispatched 04:59Z) merges main and opens its PR.
- 2026-12-09 (from EMBEDSMOOTH): `embedsmooth/lift-corners` collides with PR 8328 (design K) in `clearance.rs::boundary_of`. EMBEDSMOOTH resolves it to the ratified topo README lift row (Ev, PR 7991): an enclosure reader reads a joint as one enclosure of the meet and both images' values, so K's `few_ulps` guard in `corner_or_map` gives way to `Lift::joint_reading`, and K's `meets` argument in injective.rs is re-worded to that enclosure. K's unit rows are re-read, not dropped. Dual Opus review; the PR will name you.
- 2026-12-10 — (EMBEDSMOOTH, lane `embedsmooth/iso-mint`, PR 8898) `crates/topo/src/injective.rs`: `corner_cut` cuts a cell at a reflex chart corner on its side (the line on the cut axis strictly inside, the other inside or on the side up to `few_ulps`), and `zero_of` names the rectangle's corner where the one clip is a spline row and the pair shares no edge in the cell. Moved on your rows: the notched half donut's mirrored pose at `f64` reads `Embedded` (pin dropped); noted on `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`, which is yours to close.
- 2026-12-10 — (EMBEDSMOOTH, PR 8898, the side-cut fork) `corner_cut` cuts at a reflex corner (inside the cell or across a side) only where the cut line's enclosure is within the touch of the cut (`line_on_side` on the face-side half), else the cell is halved at its midpoint, which is designer 2's gate; the ungated side cut had refused `the_vertex_on_the_box_face_at_interval` (cut line ~1.6e-14 wide against a 6.7e-15 touch). Moved on your rows, both to `Embedded` at `f64`: the notched half donut mirrored and the bar's mirrored `T ∪ P` / `T − P` (pins dropped; notes on `the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64` and `a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`, yours to close).
- 2026-12-14 — lane `embedchart/after-torus-carrier` (measure after PR 8652, main `98ddaa2650`, probes on `embedchart/after-torus-carrier-measure` @ `50d3ee6595`): closed three rows. `a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero`: the box edge embeds 18/18 even with the torus carrier off, and the zero-None reading still occurs but leaves nothing refused. `a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored`: both differences embed in all 5 poses at both scalars and every ε; the bar less the ring rests on the carrier. `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`: the ruling's 32 embed at the default ε and 1e-6. Filed two rows. The 1e-12 residue (27 bodies) is the carrier's `ψ` on the plane's curve enclosed ±1.2e-12 to ±9.8e-12 against a 1e-12 band, neither `corner_cut` nor the walk's ε; filed P2 on EMBED as `the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`. The bar's and the unmirrored notched's `Interval` pins (a past or run-on plane curve the carrier arm never reads, beside an unpresented torus cell) re-homed P2 as `a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator`.
- 2026-12-14: filed a-chain-of-collinear-shared-line-edges-has-no-departure-separator-and-its-straight-corner-presents-as-two-pieces (P1) at EMBEDGATE's request: their gate is blocked on the departure arm's flush-line separator and present_plane's straight corner.

- 2026-12-14: PR 8779 merged (test strength only). Every presentation row that matches a zero now asserts the face's side, and the flips of 11 side arms over injective:: leave no survivor. Thin spot: plane_lens_side is red on one row only (disclosed in the PR body). PR 9301 merged: three rows moved by the torus carrier closed, two P2 residues filed (one EMBED, one EMBEDCHART).
- 2026-12-14 — lane `embedchart/plane-curve-past-reflex`: traced `a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator`. No reflex corner is involved: the bar's floor cell is a torus band's cell at a convex vertex, on the shared meridian's non-face side within its touch and `1.42e-13` past the band's parallel, which `vacuous` cannot prove empty because the band wraps `u` and its `v` extent is not read. Retitled to that cause, P2; F1 (read the band's `v` extent, recommended) and F2 (a partial cover in `vacuous`) are stated, not built, and wait on a designer pair. The torus carrier's past or run-on reading stays closed (orchestrator). The notched half donut's four unmirrored `Interval` pins are EMBEDSMOOTH's K-tie row, annotated there; pin docs re-pointed, no pin moved, no code changed.
- 2026-12-14: plane-curve-past-reflex trace dispatched (Opus); PR 8776 dual Opus review launched on frozen head 5eef85f980.
- 2026-12-15: PR 8776 (four walls) merged after dual Opus review: the lens and notch arms refuse a wall ending at V, and the reading is gated to plane charts. Open style item: the new `fn ends_at` shares a name with the `Graph::ends_at` field. Two Opus designers launched on the band v extent row (F1 face_extent vs F2 vacuous).
- 2026-12-15: band v extent design reconciled. Both Opus designers recommend F1 and reject F2: the bar's band is a seamed loop that closes in the chart, and wraps() reads it as winding. Landing the narrow form (closing loop, injective.rs only, one per-axis extent value); the general winding-band form (designer 2, new Boundary data in EMBEDWALK's clearance.rs) is to be filed P3. Land lane dispatched on embedchart/band-extent.
- 2026-12-15 — lane `embedchart/band-extent`: closed `a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator`, retitled. `face_extent` bounds a torus face on a periodic axis its hull spans less than a turn of where its outer loop closes in the chart, and `Extent` is now one per-axis value. The bar on the meridian plane is `Embedded` at `Interval` in every pose at the default ε and 1e-6. Its mirrored `T ∪ P` and `T − P` at 1e-12 re-pin to EMBED's `the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`. Filed P3 `a-seamless-torus-bands-periodic-extent-is-not-read-so-a-cell-past-its-rim-is-read-by-the-raw-cell` (the winding-band general form). Census door over topo (279 asks) and the tour walk (85 bodies): no verdict moved.
- 2026-12-15: PR 9317 (collinear chain) merged at dba0fd3fad after dual Opus review. 10 of EMBEDGATE's 13 refused witnesses build on 8ea9f752e8; the other 3 are the one-line-to-a-rounding residue row, raised to P1. The embedgate log content was handed to EMBEDGATE, not committed.
- 2026-12-15: PR 9356 (band extent F1) gate ok; dual Opus review launched on frozen head 655c668330. Two Opus designers launched on the P1 rounding-residue row (straight to the band vs canonical line vs a rate-free separator).
- 2026-12-15: straight-to-a-rounding design reconciled. Designer 1 proposed S3 general (notch_apart's rule made general: the off-edge piece parted from the partner re-presented at {V} by a plane through V alone); designer 2 converged on it. Nothing is conceded and no ratified text changes. S1 (straight to the band) was rejected: it concedes a strip beside an unshared edge, a rate times a length, against DESIGN's certified-pair clause. Designer 1's probe (TMP_S3 on the gate merge) builds all 3 witnesses with 455 presentation rows green. Land lane dispatched on embedchart/straight-rounding; the straight arm is retired only after a census re-measure; the chain-arm sibling is to be filed P2.
- 2026-12-15: PR 9408 (straight-rounding S3) after reviews A and B: `parted_at_its_vertex` in `first_order`. It tags a piece whose zero is a shared vertex V only where V is decided on both carriers (the implicit at V does not exclude zero, enclosed within `few_ulps` of V's coordinate scale), and `notch_apart` and the one-shared-vertex arm call it. PR 9317's straight arm stays. On the gate merge the rule builds the two union-flush witnesses; the keel's turned pose still refuses (V 0.4 ulp off a carrier) and is left for Ev as a scale question. No door verdict moves on main: the first head's 13 sweep Refused→Embedded, 3 of them false, refuse again. Filed on EMBEDSMOOTH: the chain-arm sibling (P2) and the old callers' membership at V (P1). Measurement branches straight-rounding-measure{,-gate,2,2-gate} are on origin.
- 2026-12-15: the P1 periodic both-shared row's torus residue (the fat corner bar) dispatched for re-measure + trace on embedchart/fat-bar: PR 9422's Form::Cap may now sign the spiric runs that had no separator.
- 2026-12-15 — lane `embedchart/fat-bar` (re-measure after PR 9422, main `ce76702ed2`, probes on `origin/embedchart/fat-bar-measure` `066183b0de`). Lifting the torus guard alone moves nothing (241 E / 24 R, the 12 corner solids now split to the floor), and so does a carrier arm that reads a run. Together they turn all 12 plane × torus corner solids (253 / 12, no `Crosses`). The missing piece is the carrier arm (`sign_on`) signing a curve's run through the vertex: the plane's two shared spiric arcs, both on the torus. No graph separator is needed. Reported to the orchestrator rather than fixed, because it changes what separator 1 reads. The other 12 refusals, two torus faces across a seam, are filed P2. Wall + cap holds at both scalars on main.
- 2026-12-15: PR 9408 (S3, parted_at_its_vertex with on_both_carriers) merged at 11e9d78c4f after dual Opus review and three fix rounds. The row stays open, design: true, on the keel's turned pose: a few_ulps membership concession is Ev's call, and the designers weigh it first.
- 2026-12-16: keel membership design (two Opus designers, two reconciliation rounds; notes on `embedchart/design-keel-1` c5025819e0 and `embedchart/design-keel-2`). Both converged on reading a shared vertex on a face's carrier when its offset is decided within ε (the presented corner's implicit value over its gradient's length, at the band), replacing PR 9408's `on_both_carriers` and its rounding width. Measured by designer 2: in the 3 sweep bodies PR 9408 pinned refusing, V lies 9.9999997e-10, 9.99999999947e-10 and −9.9999997e-10 off the cube's plane, inside ε = 1e-9 (the fixtures pose the cube 1e-9 off, and the Boolean merged that contact at ε); the keel's V lies 8.8e-17 off. Rejected: a rounding cap (K1; the site's marker is debt owed a decision at the band), repairing V upstream (infeasible for three generic planes), a widened wedge (reduces to the same reading). Put to Ev as an [ev] PR, since it flips that pin.
- 2026-12-16 — lane `embedchart/fat-bar`: option A plus the torus guard lift landed on the branch (PR to follow): the carrier arm reads a run where the next edge's own image is zero too (`Curved::run_zero`). The fat bar goes from 241 / 24 to 253 / 12 at the door, with no `Crosses`. The fat one-face ring at `π` is pinned in five poses at both scalars. One mutant survives: reading one piece of the next edge only. It is equivalent on every next edge that leaves the carrier along its whole span.
- 2026-12-16: PR 9443 (fat bar: the torus guard lift plus `Curved::run_zero` in the carrier arm) merged at e905b93a7a after dual Opus review and one fix pass. Both delta reviews APPROVE. The fat bar is 253 / 12 with no `Crosses`. The pencil is 104/104 on both arms. The cone suites are byte-identical to main. The periodic both-shared P1 row is closed. Its residue: the seam row (P2) and the stuck-typing row (P3). Reviewer A's optional hardening (held_to_turns also reading o's key) is not taken: o's turn follows from the signed rate.
- 2026-12-16 — lane `embedchart/census-pin-injective`: the census read injective.rs at 429/176 against 417/176. The 12 new reads: PR 9422's spiric cap (4) and PR 9443's `next_image` (2) argued safe at their sites; PR 9408's `on_both_carriers` (6) decided a vertex on a carrier from an unasked value and now asks `is_certified()` (interim, until lane `embedchart/keel-e` retires it on `a-straight-corner-of-two-stored-lines-one-only-to-a-rounding-is-read-as-two-pieces`, the keel design Ev agreed in PR 9439), with a `trv` negative. Re-pinned at 429/182.
- 2026-12-16: PR 9439 merged at 9f22624796. Ev ruled yes: a shared vertex is on its face's surface for the proof where its offset is decided within ε (order zero among the conceded lower orders). Ev's concision edit dropped the denial of an exact comparison. The straight-rounding P1 row is dispatched to embedchart/keel-e to land E, retiring on_both_carriers. The interim is_certified ask on on_both_carriers rides with the census pin fix on embedchart/census-pin-injective (P0 main red).
- 2026-12-16 — lane `embedchart/keel-e`, PR 9461 (E, ratified by Ev on PR 9439): a corner at a listed vertex is read by `ψ`'s value at the presented corner over `|∇ψ|`, decided within ε, under every separator but the graph (`sign_on`'s `Zero::Point` arm), for all three vertex callers. `on_both_carriers` and its `few_ulps` bound are retired, and the conic-end concession is folded in. The keel's turned pose builds on the gate merge (PR 9408's measure tree). The 3 sweep bodies certify, and their poses past ε are refused typed by the Boolean. The fat bar holds at 253 / 12, and no `Crosses` are new. Dual review APPROVE-WITH-FIXES, no MAJOR. Filed: the graph arm under the value reading (P2) and the two `|∇ψ|` siblings (P3). The straight-corner P1 row is closed.
- 2026-12-16: PR 9461 (keel E) merged at ca5fb9a83f after dual Opus review and one fix pass. Both delta reviews APPROVE. A shared vertex is now read on a separator by ψ at the presented corner over |∇ψ| at the band, in all three Zero::Point callers. on_both_carriers is retired, and the census is pinned at (423, 176). The straight-rounding P1 row is closed. DESIGN.md's today's means in PR 9439's clause now names "the separator's implicit" (it said "the surface's"), a one-word clarification landed in PR 9461. The graph-separator row is raised P2 → P1: membership there lets the vertex's end tolerance and the corner's residual sum, which is outside the ratified concession, though no false certificate has been witnessed. EMBEDSMOOTH's vertex-arms row is closed in substance for Zero::Point at V; what remains is Zero::Through and the collapsed side, and its prescribed fix is moot. EMBEDSMOOTH has no orchestrator, so the row is left unedited and raised with the user.
- 2026-12-16 — lane `embedchart/graph-corner-value`, PR 9466: the graph separator reads a corner at its listed vertex by `ψ`'s value at the presented corner, off a root at V's end parameter across `γ`'s slope bound, over `|∇ψ|`, decided within ε. No separator now reads a corner by membership. The census door over the topo lib is identical ask by ask (no body reaches the arm at a listed vertex). A unit witness (a quadrant crossing the disc 2ε off the vertex) was parted under membership and is not now. The graph-separator P1 row is closed.
- 2026-12-16: PR 9466's review fixes (dual review APPROVE-WITH-FIXES, no MAJOR). One `corner_value` entry point. V's root is read at the outer end parameter, so the census is re-pinned at (425, 176). The docs qualify the run case: on a run, `γ` is not shown continuous at `s(V)`, so a corner on the run's side is held only to within the step the two edges' end tolerances allow. Filed P1: `the-graph-separators-corner-value-on-a-run-is-not-shown-across-the-junction`.
- 2026-12-16: PR 9466 (graph corner by value) merged at 56f93362ff after dual Opus review and two fix passes. The second pass restored the carrier arm's refusal under the graph (corner_value has one reader, the `Zero::Point` arm with `on` given, and a new leg goes red without it), and bounded the run step by sup|∇ψ|·(tol_e+tol_o). The orchestrator checked that last delta directly: a one-line revert plus a test leg. The census is at (425, 176). Next: the run-case P1 row.
- 2026-12-16 — lane `embedchart/run-junction`, PR 9472: the graph's corner value across a run's junction is read off two roots (`Junction`: the edge's carrier and the next edge's at the vertex). A corner decided on one side of both is read off that side's root, and any other by their hull, which holds `ψ` wherever the step between the two graphs lies. The refusal was measured first. It costs no body (the door is identical ask by ask in all three readings, and the arm is reached only in unit rows), but it costs the straight-angle row's certificate, and as stated, with `s*` unpinned, it is unsound where the two graphs overlap. The census is at (427, 176). Filed P2: the side and curve readings across the step. The run-junction P1 row is closed.
- 2026-12-17: PR 9472 (run junction) merged at 89cec84523. Dual Opus review found the hull sound (A's probe ran 4000 random junctions, both gaps and overlaps, with no counterexample). One fix pass pinned the two holds (onto's clamp to the reach, from's hold to the piece), added a root ≠ from leg, re-ran all 12 mutants on the final code (measure-final a9195069a8), and reconciled the door count to 1750 / 1720 E / 6 R / 24 C. Both delta reviews APPROVE. Filed P2: the-graphs-side-readings-across-a-runs-junction-read-psi-continuous. Main was red under the census after PR 9495 (curves/nurbs.rs pinned (3, 3), found (2, 0)), which blocked the gate; the orchestrator re-pinned it in PR 9504. The user ruled (2026-12-17) that EMBEDCORNER has its own orchestrator, so EMBEDCHART leaves EMBEDCORNER's P0s alone. Next: the P2 seamed-torus row (the fat bar's 12 refusals), dispatched to embedchart/torus-seam.
- 2026-12-17 — lane `embedchart/torus-seam`: the fat bar's 12 seamed refusals (253 / 12 on main `ea522803a2`) traced. Both torus faces are `Structural(Edge)` at `present_chart_in`'s `Unplaced::NoSheet` on the inner equator `v = π`, because `clearance::extent_of` drops a hull that wraps whenever any row is box-read. Here the wrap comes from the meridian seam's exact iso rows, and the bar's cut curves are each under 0.11 wide in `u` (0.32 on B5′). A probe narrowing the guard to a row that itself spans a turn reads 265 / 0, and the EMBEDWALK notch gate-blocker embeds in 75 s instead of spending the pair budget. The site is EMBEDWALK's, so the seam row is parked on `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`, with the trace and the probe in the seam row. `the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64` closed (PR 8898's pins; a different cause).
- 2026-12-17 — lane `embedchart/presented-partners`: re-measured the row's 8 tests on main `34b8e0033d` through the census door (probes on `embedchart/presented-partners-measure` `b64377e884`). None refuses any more: six are `Embedded` at every solid, the pinched island reads `Crosses` only at its pinch (6 of 35 solids), and p3/p4 are refused by `topo::geometric` at `MergeableFacesAtRest` before the question is asked. Row closed with no code change. What moved them was not bisected.
- 2026-12-17 — lane `embedchart/p2-triage`: re-measured the 22 open P2 rows on main `bf4bee2c0d` (census door of `a9195069a8`; probes on `embedchart/p2-triage-measure` `dbc79f6977`). Four are closed as FIXED: the opposite-quadrant rounding, the off-axis sphere's pose-or-row cost, the torus corner of two wall images at a vertex alone, and the wide wall mirrored. Six are CHANGED and one is STILL (the cylinder's reflex line corner). Eleven are shape only and were not re-measured. No code changed. What moved the fixed rows was not bisected.
- 2026-12-17 — lane `embedchart/p2-triage` (follow-up): the slanted rims' 9 `Crosses` are false verdicts on a valid body. Every `B − A` reads `Coincidence` between two faces that share only `V`, 3e-5 to 7e-5 from it, where the walls are tangent and within the band: the touching rule routes a vertex-alone pair beside `V` to distance. They are the same on main `ef40c0e3a2`, before PR 9408. Filed P1 `two-walls-tangent-at-a-vertex-alone-read-crosses-by-distance-beside-the-vertex`.
- 2026-12-17 — lane `embedchart/vertex-alone`, PR 9557: the touching rule routes a pair of faces that share a vertex alone, where distance has not cleared it, to the certificate, near the shared vertices, as it routes a pair that shares an edge. The slanted rims' `B − A` goes from 9 `Crosses(Coincidence)` to 9 `Uncertified { Vertex, Departure }`, and `A ∪ B`'s 8 `Budget(Depth 40)` to that same refusal. The cost is 45 true pinches (two faces that share vertices alone touching along the line between them: 42 asks on the cylinder through a tangent hole, 2 on the brick holdings rows, and the slit keel, whose row now costs 37 s and moved to the slow set). Each moves from `Crosses` to a spent pair budget, which is the ratified reading's answer but not typed. Filed P2 `two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget`. The P1 row is closed.
- 2026-12-17 — lane `embedchart/seam-extent` (on the user's ruling that EMBEDCHART lands it in `clearance.rs`): `extent_of`'s whole-turn guard now reads each row that is no coordinate line by its own hull, so a loop that wraps through a seam's exact lines keeps its extent. The seamed fat torus's equator row is closed. EMBEDWALK's unplaced-line row and its notch gate-blocker are theirs to close.
- 2026-12-17: Merged PR 9533 (the seam trace, parked on EMBEDWALK's row), PR 9540 (presented partners closed, no code change), PR 9544 (P2 triage) and PR 9546 (filed the slanted rims' false-Crosses P1). The user ruled (2026-12-17) that EMBEDCHART lands both `clearance.rs` fixes: the `extent_of` whole-turn guard (the seam row) and the touching rule for pairs that share a vertex alone (the P1). The file is EMBEDWALK's.
- 2026-12-18: PR 9555 (seam extent) merged at 80b25d9986 after dual Opus review, both APPROVE-WITH-FIXES with nothing unsound, and one fix pass. The fix pass removed a dead `is_none_or` arm and restated the soundness argument: no row winds by its own hull, and loops that wind together don't close, so `face_extent` leaves them free. It also fixed two stale docs and pinned the periodic-axis restriction with the reviewer's tall-notch row. The fat bar reads 265 / 0 and the topo lib door is identical ask by ask. EMBEDWALK still has `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced` and the notch gate-blocker to close, and line 39 of their free-form row describes the old guard.
- 2026-12-18 — lane `embedchart/lens-cause-a`: traced cause A of `exits-behind-the-lens-once-its-pencil-reads-it` (12 `Departure` at a vertex). It is neither a separator misreading nor a pencil routing question. The routed cells lie 2e-5 to 6e-5 off a shared crease arc that opens at about 3e-4, where the walls are within `K·ε` out to 3.3e-5, and hold no shared feature. Separator 1 reads the gap by value inside the escalation band, and the strip grows plane faces only. This is EMBED's P2 `a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip`, and these are its first measured body; the evidence stays in our row. Stopped for the curved-strip decision. No code changed.
- 2026-12-18: Merged PR 9552 (lens exits) at f83b3782be after dual Opus review and two fix passes. Two of the row's 31 non-certifying asks now certify (`plane_side`'s undecided side splits a wide cell, through one `narrows` rule). The tour walk is identical, a topo-level row pins it in the fast set, and the residual check's same class is filed as P3. The rest stay open by cause in the row.
- 2026-12-18: Merged PR 9564 (docs only): lens cause A, the 12 Departures beside a lens node, traced. They are routed cells beside a crease arc they don't hold, read by value in the escalation band at every depth. They are the first measured body for EMBED's curved-strip row. The user ruled (2026-12-18) that EMBEDCHART takes that row (`work/embed/a-curved-pair-parting-within-two-bands-of-a-shared-edge-is-not-read-on-the-strip`). Two Opus designers agree: grow to the edge over the cell's columns on the nearest copy, with no constant and no Ev question. `present_curved` already grows that rectangle, so only the dispatch (`Piece::toward`) is missing; the prototype certifies 10 of the 12. The lane `embedchart/curved-strip` is dispatched.
- 2026-12-18: Merged PR 9557 (vertex-alone routing) at c9219a41ae after dual Opus review (no false Embedded found; reviewer A's fan fixture probed off-vertex crossings) and two fix passes. The slanted rims' 9 false Crosses are now typed refusals, and no rims op reads Crosses. Both halves of `as_near` are pinned; `tied_apart` fails closed unless both pieces hold V. The tour walk is identical route on and off (80 of 84). Cost: true within-band touches on faces that share a vertex alone now spend the pair budget, including the shell cavity gate; filed P2 `two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget`. ERROR-DESIGN's self-intersection scope says "an edge or a vertex": no ratification of the sentence was found, and the reading is DESIGN :1063's. The P1 row is closed.
- 2026-12-20 — lane `embedchart/curved-strip` (PR 9676, on the user's 2026-12-18 ruling that EMBEDCHART takes EMBED's curved-strip row): `injective::strip` presents both routed pieces toward each shared curved edge (`Piece::toward`, read through `Piece::walls`), keeping only `Certified`; `present_curved`'s step 1 grows the cell to the arc beside it. Census door on `51b3e7aa0e`: seam 48/8 → 54/2, oblique 52/4 → 56/0, nothing from `Crosses` or `Budget`; on main `bd01af7b21` plus this branch (PR 9629's windows) both read 56/0; main alone refuses all 10 poses of the seam witness's `A ∖ B`. Took and closed EMBED's row; filed `the-strips-plane-hull-is-a-second-way-to-grow-a-piece-to-a-shared-edge` (P3). The brief's mid-lens P2 was not filed: those two asks hold on main `bd01af7b21` plus this branch.
- 2026-12-18 — seam note from SECTCONE (lane `sectcone/mirrored-bar`, PR 9577): `present_chart_in`'s beside loop reads a near line's reach through a new `reaching_ranges`. An edge's range is stopped where it leaves a vertex, by key, of a line the cell lies `outside` of, onto that line's face side, at that line's face-side bound: `run_on`'s joint concession read the other way. An edge leaving a reflex corner into the cell, or one whose vertex is not the outside line's, keeps its whole range. It closes SECTCONE's mirrored-bar regression: the off-face half of a `corner_cut` at a tight reflex line, beside the convex vertex, read the other edge's stored start a rounding inside it and was `Local` at every depth. Rows: `injective::presentation_rows::a_cell_beside_a_convex_corner_its_other_edge_is_stored_into_is_vacuous` and `an_edge_leaving_a_reflex_corner_into_a_cell_keeps_its_range`. The endpoint census pin for `injective.rs` moves 427 → 431 (class 1). The module docs' reach bullet says where the reach now reads the line the cell lies outside of. Pins freed in `sweep` `a_reflex_corner_on_a_cells_side.rs`: the notched half donut's four unmirrored `T − P` poses at every ε. (Corrected 2026-12-20: this note also named the coaxial seam's `B − A` as built and non-dyadic at 1e-12; main had already re-pinned those in `d8e78194d50`, at PR 9507's reading, so this PR frees none of them.)
- 2026-12-20 — PR 9577's fix pass (SECTCONE lane `sectcone/mirrored-bar`): the stop is read only where the edge's stored end at the shared vertex meets the line's enclosure, so a key alone trims no edge stored off the line (new leg of the convex-corner row: a shared-key edge stored `0.4` into the cell does not read `Vacuous`). The convex-corner row now pins the stop's high side and its turn-round leg (rounding `4·few_ulps(3 + 2π)`, past `meets`' concession there), and `an_edge_stopped_at_a_corner_reaches_a_cell_a_turn_round` pins the stop's clip on a periodic axis. `line_ranges`' dead `through` half is gone: it is `reaching_ranges` with no line to stop at. The endpoint census pin moves by this PR's six reads on top of main's count.
- 2026-12-21: Merged PR 9676 (curved strip) at 98a69e708c after dual Opus review (both APPROVE-WITH-FIXES, no false Embedded; 168 and 325 straddling cell pairs never certified) and one fix pass. The fix pass wrote the body, pinned `present_plane`'s and the line loop's `walls()` readers with a row each, made negative (4) assert `Local` exactly, and widened the P3 strip-plane-hull row. Reviewer B's moved-carrier finding is filed P2 `a-curve-zero-trusts-a-shared-arc-on-both-faces-past-their-carrier-residual`: 256 routed pairs (new here) and 230 near pairs (main's) certify past the carrier residual, masked at body level by the node's SecondOrder refusal. It asks whether a band tighter than the carrier residual is in contract. Noted, not ours: geom-core `certified_endpoint_census` is red on main (injective.rs and sym.rs counts).
- 2026-12-21 — handoff: the orchestrator stands down at the user's request (2026-12-18: finish started work, then return the track to `ready`); program status is `ready`. Open, most urgent first:
  - P0 `the-departure-arm-refuses-valid-bodies-at-the-merged-gate` (re-opened 2026-12-19 when its park on EMBEDCORNER's concave-crease row fired; EMBEDGATE's landing waits on this family);
  - P2 `a-curve-zero-trusts-a-shared-arc-on-both-faces-past-their-carrier-residual` (needs the contract ruling first);
  - P2 `two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget` (a typed refusal per DESIGN :1036-1044, :1060);
  - P2 `a-cylinder-or-cone-reflex-line-corner-is-read-by-no-run` (coordinate with EMBEDCORNER);
  - P3 `the-pencils-residual-left-undecided-over-a-wide-cell-refuses-at-once`;
  - P3 `the-strips-plane-hull-is-a-second-way-to-grow-a-piece-to-a-shared-edge`;
  - the remaining P2/P3 rows on the board.

## 2026-12-22 — a seam: EMBED reads two shared edges as one run on any chart

EMBED's `embed/section-run-through-junction` changes `reading_in`'s
both-shared arm and `graph_read`'s `runs_on`: `ruled_run` is gone, and
`shared_run` asks each edge's reach in the chart in its place. The row is
`embed/two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens`.
The one-shared scope (`curved(e)` beside an unshared curve) is unchanged.
- 2026-12-22: the P0 `the-departure-arm-refuses-valid-bodies-at-the-merged-gate` moved to EMBEDGATE, which Ev asked in chat to adopt it. Its re-measure runs with EMBEDGATE's landing census.
- 2026-12-23 — **Verify once, locally or on CI, whichever is faster; a green local run needs no wait for the hosted one** (prompt review, at Ev's request in chat). `embedchart/briefs`' `trace-then-fix-common.md` is changed to say so.
  - **Older text said otherwise**, and lanes were waiting on CI they knew would be green. The rule is `docs/prompts/implementer-discipline.md` §2, with "Merging is your judgement" in `memories/orchestration-model.md`. Tell any running lane whose brief predates this.
  - **Point at a general rule; do not copy it** into a brief or a plan. The copies are what outlived this one.
- 2026-12-23 — a seam: EMBEDGATE's `embedgate/one-shared-run` (PR 9967) changes `reading_in`'s one-shared curved arm: at an undecided lean on a periodic chart it is `shared_run`'s, as the both-shared arm is. It also widens a run's cell to a curved next edge's own end (`graph_read`) and reads the graph over what the rectangle holds of that edge (`graph_run`). Three rows here close by it, and `a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart` is filed, waiting on the two-runs separator row.
- 2026-12-23 — a seam from EMBEDGATE (`embedgate/cylinder-node`): `injective::arc_pencil` reads a cylinder node where the walls share one ellipse, which `lens` never asked of the pencil. Its second plane is the quotient of the two carriers by the shared arc's plane, under PR 8077's residual. It rests on tier 3's tie between the two walls' own edges (PR 9753) and refuses `SecondOrder` at the node without it. It is asked before a pair splits, not of a pair stuck together. The two-arc `pencil` is unchanged. The row is `a-cylinder-node-where-the-walls-share-one-ellipse-is-asked-of-no-pencil`.
- 2026-12-24 (from ATREST's orchestrator): looked at this track to take it, and left it, since EMBEDGATE is live on all of its ground (`crates/topo/src/injective.rs`). Closed the six rows whose PRs have merged (9971, 10029, 10091, 10151, 10207, 10383). **For whoever takes it: PR 10438 closes the P0 on two section splines at a decided angle.** By its body it should also part the pairs of the P0 on a reflex section and spiric corner, since it needs only one of the two faces read there; neither row's `draft_faces` witness is in its table, so ask those two bodies on its head before cutting a unit.
- 2026-12-29 — EMBEDGATE: a corner that can only be told reflex is read at its vertex (`injective::leaves_reflex`), with no walk along its next edge. The wider change left out is filed here: `a-corners-next-edge-is-asked-its-advance-where-its-height-alone-would-do` (P3).

- 2026-12-29 — **From EMBEDGATE:** `a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps` is closed (PR 12144): its three rows pass at 1.37e-12 and are unpinned. The lens witness and the fat one-face ring's far union are still red at their pins there; their rows say what they read today. (EMBEDGATE)
- 2026-12-29 — **From EMBEDGATE:** `an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact` moves to `work/embedgate`, P1: three bodies of two crossing balls wait on it, and EMBEDGATE builds it. (EMBEDGATE)
