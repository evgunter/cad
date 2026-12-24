- 2026-10-27 — **Opened** by the re-cut of FLUX and FLUXTAIL by logical thread (`docs/doc-ledger/flux-leaves-the-tracker.md`). Nothing dispatched; the slate is in `plan.md`.
- 2026-11-02 — (GREEN lane) Since PR 6013, eleven sweep slow rows pass the spline join and stop at this program's volume doors. They are pinned there on `green/main-red-sweep`, citing `a-projected-boundary-on-an-analytic-chart-has-no-volume-lane` and `a-torus-wall-trimmed-by-a-spline-rim-has-no-volume-lane`; each row gained a dated section with the counts.
- 2026-11-02 — (GREEN lane) Filed `a-torus-wall-holding-a-spiric-beside-a-spline-chord-has-no-volume-lane`: `germ_tilted_rod`'s steeper tilts refuse in `quad_lane`'s spiric lane on a torus wall that carries a spiric and another edge (most likely a chord). The germ pin cites it per cell.
- 2026-11-03 — **Picked up** (SPIRICARM orchestrator, branch `spiricarm/orchestrator`; status `active`). The board's P0/P1 slate has grown since the plan: `a-projected-boundary-on-an-analytic-chart-has-no-volume-lane` (P0, teapot wall 2's stop), `a-torus-wall-trimmed-by-a-spline-rim-has-no-volume-lane` (P0, its next stop), `horn-and-spindle-tori-have-no-representation` (P0, moved in from `work/issues/`), and `a-carried-cylinder-pair-marches-for-minutes-before-the-volume-lane-refuses` (P1).
  - **Horn and spindle tori are a design fork** (it would change the topo design page's D3 sentence "spindle tori have no representation", ratified text): dispatched to designers per `docs/DESIGN-FORK-PROTOCOL.md`, fork id `a-torus-reaches-its-axis`. Draw bytes `255 85`: two designers, labels recorded on `analysis/design-fork/a-torus-reaches-its-axis`. The row is unpriced until the designers' answer sets its scope.
  - **The two P0 volume rows (and the P2 spiric-beside-chord row) look like one missing mechanism**: a face on an analytic chart whose boundary carries a pcurve with no harmonic form. Dispatched a phase-0 decide (`spiricarm/chord-volume-decide`) to verify that framing, say whether the spline-chart fitted lanes generalise to it, measure the stops, and propose a staged spec. The plan's rule that a spec requires a decide is why this precedes any implementer.
  - **Sequencing (unilateral)**: the P1 carried-cylinder row waits on the projected lane's shape: its own constraint names a capability predicate of that lane, which does not exist yet. Taken after the decide reports, not before.
- 2026-11-03 — **Fork `a-torus-reaches-its-axis`, first reports** (labels only).
  - A recommends one widened `Surface::Torus` with signed R, admitting ring, horn and spindle tori, where a face sits on one piece by its vertices (the cone-nappe precedent). Retire the D3 sentence. Likely.
  - B recommends a new kind for one sheet (lemon, apple or horn) with signed R, with `Torus` staying the ring. The chart's shape is fixed by kind, so the compiler enumerates every arm that assumes a ring. Retire the D3 sentence and grow DESIGN [surfaces]' list. Likely; the horn is an unsure sub-fork.
  - Agreed by both: signed R; the revolve classifies by the arc, not the circle; `UnsupportedToroid` retires; the D3 sentence is an agent-written parenthetical from the M2 exit sweep (b846df1f10), not Ev's words.
  - Split: one kind or two. Round 1 is dispatched, each designer shown the other's report.
- 2026-11-03 — **Torus fork reconciled and put to Ev**: `[ev]` PR 6464 (`spiricarm/torus-axis-ev`). Four rounds; the positions crossed three times before converging on a separate kind for one sheet of a spindle or horn torus. Decisive was code evidence I verified myself: `topo::boolean::carrier_touch::reach` reads `min(r, R − r)` with no ring decision on its path, and `pcurves.rs`'s `has_singular_points` is a kind bit. The questions left for Ev are the horn (H1 or H2), the kind's name, and a locus sentence in [surfaces]. Fork log row 252; the reports are kept in the orchestrator's lane-private files and in the PR body.
  - **Class (logged at adjudication):** a non-exhaustive kind test (`matches!(… Sphere | Cone …)`, `if let Surface::Torus`) silently miscategorises any new surface kind, and the compiler cannot list such tests. The implementing unit owes an audit of every one of them.
- 2026-11-03 — **Chord-volume decide reported** (branch `spiricarm/chord-volume-decide`, scratch only).
  - **Corrections to the rows.** The spline-chart lanes take only `Pcurve::General`, so the reusable machinery is the curved-rim Taylor rule. "Conic trim" is any trimmed sphere or torus face. The cylinder has two gates.
  - **Every probed result holds chorded faces of both charts**, so no single chart's arm takes a cylinder × sphere row to SOUND. The pins also record which face the validator reads first.
  - **Recommended:** one rotational-chart Green lane, with a per-chart `F`/`G` table and an edge-term enum, built in three stages: cylinder, sphere, torus. It is not an Ev fork unless the torus's `∮v du` needs a transcendental.
  - **Dispatched stage 1** as `a-rotational-chart-green-lane-reads-projected-chords` (H; review tier **dual**, because the lane's shape binds two further stages and a wrong edge term reads as an improvement).
  - **Filed** `measuredoor/the-result-gate-re-reads-one-refused-face-up-to-four-times` (P4). The decide's other off-question findings (the misnamed refusal, a stale message, a possibly stale comment, pins that record face order) ride stage 1's spec.
- 2026-11-03 — **Ev ruled on PR 6464** ("1. H1 works 2. sure 3. sounds good!"): `Surface::Spindle`, one sheet of a spindle or horn torus, with the horn as the sheet's closed end and the [surfaces] locus sentence. Merged with fork row 252 completed. The horn row is priced X/20 and staged: (1) the sheet away from its apexes, which lands the football with conical ends; (2) the apex as a pole, which lands the football.
  - **Dispatched stage 1** as `the-spindle-sheet-away-from-its-apexes` (H; review tier **dual**, a new surface kind). It opens with a phase 0: a census of the exhaustive and the non-exhaustive kind tests, and a unit cut.
  - **Sequencing (unilateral)**: it runs concurrently with the rotational lane's stage 1. Their files barely overlap (`quad_lane.rs` will gain a `Spindle` refusal arm, a textual merge only). The build mutex serialises their local builds; hosted CI is unaffected.
- 2026-11-03 — **Spindle stage 1, piece 1 is up as PR 6473** (head `dd0018c0ee`). It adds the `Surface::Spindle` variant with every arm answered across the workspace: 80 files, a census of the non-exhaustive kind tests, and seven sweep defects fixed. Nothing builds a sheet yet, because the revolve still refuses one.
  - **The unit cut:** piece 2 is the revolve's arc classification plus the readers that make the conical-ended football build. It may split into 2a (revolve, pcurves, tier 3) and 2b (props, mesh, oracles, demo).
  - **CI:** the one red job is python's teapot north-star row. It has been red on main since PR 6441 and is filed as `splice/the-teapot-north-star-row-still-expects-the-point-split-refusal` (P1). So it is inherited, and does not block the merge.
  - **Filed by the lane:**
    - `shell/an-outward-ring-offset-past-the-spine-could-mint-a-spindle-sheet`;
    - `band/a-blend-whose-spine-is-inside-its-ball-could-mint-a-spindle-sheet`;
    - `exch/degenerate-toroidal-surface-imports-as-a-spindle-sheet`;
    - `export/a-spindle-sheet-exports-as-degenerate-toroidal-surface`;
    - `spiricarm/a-wide-apples-tube-angle-passes-the-latitude-windows-cut`.
  - **Dual review dispatched**, a concurrent pair (letter H) on the frozen head `dd0018c0ee`, lanes `spiricarm-rev6473-r1` and `-r2`, with identical briefs and nine claims to falsify.
- 2026-11-03 — **PR 6473 dual delivered.** Both reviewers returned APPROVE-WITH-FIXES on `dd0018c0ee`.
  - **Bilateral MAJOR:** tier 3's check 6 fills `flattened` only for sphere and cone faces, so `SheetApexReached` is dead code. A claimed guard is not wired.
  - **Bilateral MINORs:** `pcurves.rs`'s `has_singular_points` leaves the sheet out, and every apple fixture sits inside the wide-apple gap.
  - **Unilateral, R2:** a horn a hair past r gives NaN apexes (v* is spelled three ways with no home); check 6's `Err` branch exempts an undecided apex.
  - **Unilateral, R1:** `tessellate::lane_of`'s refusal text, and the `minor_radius` doc.
  - **Neither review could execute.** The box's disk filled under five lanes' targets, and both reviewers deleted their own targets and wrote their probes unrun. Both therefore ran under the same constraint: not a relaxation by rule 4, but a truncation by rule 6(e). The row records the pair as excluded from the tally.
  - **Reclaimed:** the decide's and both reviewers' clones and the decide's target, about 8 GB, leaving 15 GB free.
  - **Fix pass:** the union, sent to the implementer (resumed for its context and its warm target).
  - **Class (logged at adjudication):** a census of kind tests keyed on the variant being extended (`Torus`) is blind to the family the new kind joins (`Sphere | Cone`, "has a singular set"). Both reviewers found its misses by sweeping the family instead. A future kind's census sweeps every family it joins.
  - **Class:** an error variant whose only test is a `Display` sample can be dead code with every test green. Each new finding variant needs an executing row.
  - **Friction:** five lanes' targets (3.5 to 9.4 GB each) filled the disk within two hours. Dispatch briefs should name a target budget, and review targets are reclaimed the moment a report lands.
- 2026-11-03 — **PR 6473 fix pass taken** (head `f93ee4c03b`, read by the orchestrator). The union landed with five executing apex rows, which go red when the wiring is removed. v* now has one home, `geom::sheet_apex`. The census of error prose at head adds no mismatch: all are stale main pins, already filed. The row is `docs/dual-review-log/rows/PR-6473.md`, excluded under 6(e) (disk). Piece 1 merges; the unit stays dispatched for piece 2 (the revolve's arc classification and the readers the conical-ended football needs).
- 2026-11-03 — **PR 6473 merged** (piece 1). The red python job is inherited from main and annotated on the PR. **Dispatched piece 2** on `spiricarm/spindle-football`: the revolve reads the arc, plus the readers, oracles and demo that make the conical-ended football build. It may split into 2a and 2b. It reuses piece 1's clone and target, with a stated 10 GB budget.
- 2026-11-03 — **Rotational lane stage 1 is up as PR 6478** (head `e12e3c8d00`, CI fully green).
  - Phase 0: (h) holds (the cylinder × cylinder results hold only cylinder and plane faces), and (f) holds at the default ε (chord deviations 1e-12 to 7.8e-11 m).
  - **Now SOUND against an exact sliced oracle:** drum × rod (four ops), the fenced unions, the review probe's poses, and the blend's fillet leg.
  - The tilted-rod ∪ builds at the right volume but refuses at the census. Filed as `inside/the-census-reads-no-ruling-inside-a-chorded-cylinder-face`.
  - The cylinder × sphere and donut rows are re-pinned to their next stop. The P1 cost row is rewritten as a pure cost row.
  - **Dual review dispatched as two cloud sessions** (concurrent pair, letter H, frozen head `e12e3c8d00`). The briefs are identical, pushed at `spiricarm/review-6478-brief` (sha256 `615b46c9…`). Cloud sessions were used because this box's disk (9.5 GB free) cannot hold two more review targets beside piece 2's lane, and the protocol says to reduce simultaneous duals rather than narrow a method.
  - A container restart stopped piece 2's lane. Its clone survived with its commits pushed, and it was resumed with the post-restart cautions.
- 2026-11-03 — **Spindle piece 2 is up as PR 6486** (head `49d88cc0f1`, CI green). The football with conical ends now revolves.
  - **It stayed one PR**, not 2a and 2b. Tier 3's volume needs props, props opens the mesh's shape door, and half of it would not leave main sound.
  - **The revolve reads the arc**: `ArcInterior`, then `ArcReach` picks the kind. A new `RevolveError::SheetApex` covers stage 2's case.
  - **Edge certification:** a sheet distance (`Meters::Spindle`), plus six sign fixes for formulas that assumed R > 0.
  - **Tier 3** reads a sheet face's side with a walk of its loops.
  - **The oracle** has four bands, each checked against exact `∮πρ²dz` and `∮2πρ ds` with a wrong-sheet row; the lemon also passes admesh.
  - **Residue:** the tour stop was withdrawn and filed (`the-conical-ended-football-has-no-tour-stop`, P3). The lane closed LATHE's `revolve-axis-clearance-is-the-torus-convention-under-another-name` as retired by the change (the reviewers are asked to check that closure). The wide apple now builds and measures, but its tessellation refuses (evidence added to its row).
  - **Dual dispatched** as two cloud sessions on `49d88cc0f1`, with identical briefs (`spiricarm/review-6486-brief`, sha256 `d69e6f32…`).
- 2026-11-03 — **PR 6478's dual is delivered.** Both reviewers returned APPROVE-WITH-FIXES on `e12e3c8d00` and both executed their findings, so the pair is fair.
  - **Bilateral MAJOR, executed by both:** the chart term `o·A⃗` reads the carriers' vector area while `−∮F du` reads the images' region, and the ribbon between them (|lever|·length·env) is uncontained. R1 measured a 1e-3 miss at ε 1e-6 with L = 1e3; R2 measured a 7.7e-8 miss 1000 m out. The PR had disclosed it as "Unproven" but filed nothing.
  - **Bilateral MINORs:**
    - the swap rows' chart term is circular (the expected value is built with the function under test, so mutant M12 survives);
    - `branch_turns` is never nonzero;
    - the residual pad is unwitnessed;
    - the merged pins assert a chart kind only in prose;
    - the cut-loop accumulator has about five copies, a fresh duplication inside a unit that closes one.
  - **Unilateral, R1:** the `v_off` and `Line u′` mutants survive; rows behind `resolution_pad` pin far less than they measure.
  - **Unilateral, R2:** a `taylor` ↔ `quad` dependency cycle; sector breaks unwitnessed; the `exact` closure written four times; the old "conic trim" vocabulary left in pins.
  - **Tally candidates:** none (the only MAJOR is bilateral).
  - **Fix pass:** the union, sent to the implementer, resumed.
  - **Class (logged at adjudication):** a fixture whose expected value is computed with the function under test cancels that function's errors, so every row agrees with itself. Expected values come from an independent formula or computation.
  - **Class:** a "disclosed, unproven" gap left only in a PR body has no durable home. Implementer briefs already say a PR body is not a slate; this lane did it anyway, on a gap a reviewer then showed to be a soundness hole.
- 2026-11-04 — **PR 6486's dual is delivered.** Both reviewers returned APPROVE-WITH-FIXES on `49d88cc0f1`, with no MAJOR. Both executed their checks: each fuzzed `Meters::Spindle` at 400k draws and checked props independently. So the pair is fair.
  - **Bilateral:**
    - `SheetApex` is decided before the arc's interior, against the ratified arc rule (R1 MINOR, executed; R2 NOTE);
    - the sheet-selecting lever in `Meters::Spindle` is load-bearing and unguarded (dropping it gives 1271 under-reads, and every PR row stays green);
    - stale prose names the retired decisions;
    - the arc-holds-its-least-radius predicate is spelled two ways in `axis.rs`.
  - **Unilateral, R1:** the football's wrong-sheet row cannot go red alone; five new `copysign(major)` sites fall in LATHE's open copysign class; `matches!(Spindle)` is re-minted inside shared arms; a near-horn band mints R up to r + band.
  - **Unilateral, R2:** `assert_outward` ignores sheet faces; the sheet walk's slope is loose on a lemon; the LATHE row closed in this PR still has a live half (the in-band reading, settled by the arc rule); `meters_at` builds a whole `Meters` to read one bit.
  - **Tally candidates:** none (no MAJOR).
  - **Fix pass:** the union, sent to the piece 2 lane (resumed).
  - **Class (logged at adjudication):** a soundness argument written in a doc with no executing row is two reviews in a row's finding on this track (6473's dead apex arm, 6486's unguarded lever). Briefs for stage 2 will require that every new certificate ships with a fuzz or a mutant row that goes red without its load-bearing check.
- 2026-11-04 — **PR 6486's fix pass is taken** (head `de3d64a0da`, CI green). The orchestrator read it.
  - Interior before apex; the sheet lever is guarded by a seeded fuzz that goes red at three seeds without it; one home each for the arc predicate and `ê_r`; `geom::meridian_side` replaces five copysigns.
  - The reviewers' rows are adopted. Filed `lathe/a-sphere-class-arc-centre-just-across-the-axis-refuses-at-the-pcurve-mint` (P3).
  - The row is `docs/dual-review-log/rows/PR-6486.md` (fair pair, no MAJOR).
  - **Stage 1 is closed**: the football with conical ends builds. Stage 2 (the apex as a pole, which lands the football itself) is next on the parent row.
- 2026-11-04 — **PR 6486 merged; stage 1 closed.** **Dispatched stage 2** as `the-spindle-sheets-apex-is-a-pole` (H, dual): the apex as a pole, which lands the football, the apple and the horn's needle tip. It carries the stage 1 reviews' two rules: every guard ships with a row that goes red without it, and the census sweeps every family the code joins.
- 2026-11-04 — **PR 6478's fix pass is taken** (head `7473e98c0b`, read by the orchestrator: `chart_term_pad`). The bilateral MAJOR is padded and guarded; 14 of 15 mutants are red, and the 15th survives by design, stated at the claim site. The merged pins now read the face's kind, which caught one wrong pin. The duplication folded. The row is `docs/dual-review-log/rows/PR-6478.md` (fair pair).
  - **Filed by the lane:** the region term omits junction connectors, which is pre-existing in the harmonic lane too (P2); the projected edge cost weights are unmeasured (P3).
  - **The P1 cost row is re-measured in release:** 5.5–11.9 s per op. The march is the cost now.
  - **Stage 1 closed.** The orchestrator branch merge brought main's code in (PR 6486's `quad_lane` arm, auto-merged), so the head re-earns CI before merging.
- 2026-11-04 — **PR 6478 merged** (stage 1 of the rotational lane). **Dispatched stage 2** as `the-rotational-lane-reads-the-sphere-chart` (H, dual). It closes the P0 projected-boundary row and teapot wall 2's current stop, and it takes the P2 junction-gap row, which the sphere's F enlarges.
- 2026-11-04 — **Spindle stage 2 is up as PR 6497** (head `c7142ee577`, CI green). The football builds, as do the apple and the horn's needle tip.
  - `SheetApex` retires. At tier 3, an apex at a vertex passes as a pole does.
  - `edge_join::singular_at` now names the sheet. The second sweep pass found that it had hidden behind a `_ =>` catch-all.
  - Props add a zero-length rim at an apex. `cert_spindle` is the new mesh certificate. Six mutants each turn their row red.
  - **The horn snap:** a reach decided zero now stores an exact horn, `R = r`. I believe this is the kernel's practice at every kind boundary decided zero (the sphere's `R = 0`), and the reviewers are asked to falsify that.
  - **Filed:** `a-football-revolved-part-way-refuses-at-its-cap-meridians-certificate` (P3). The reviewers are asked whether P3 is right for a user-drawable revolve that refuses with a kernel-defect message.
  - **Dual dispatched** as two cloud sessions, with identical briefs (`spiricarm/review-6497-brief`, sha256 `ed4748b2…`).
- 2026-11-04 — **PR 6497's dual is delivered.** Both reviewers returned APPROVE-WITH-FIXES on `c7142ee577`, with no MAJOR. Both executed their checks: 22+ probe bodies on an apex measured exactly, and each ran a 200–240k fuzz of `cert_spindle` with 0 under-reads. So the pair is fair.
  - **Bilateral:**
    - `sheet_material_sign`'s two sheet branches have no red row (mutants survive), and one arm swallows any `Err`, an in-band escalation included;
    - the part-way row is under-banded (P3 → P1, taken);
    - the wrong-apex row is refused by edge certification, not by any apex reading (the same class as stage 1's wrong-sheet row);
    - three closure mutants survive everything;
    - the ladder allowance is argued, not derived;
    - `Chart::poles` dedups with an exact float compare;
    - the azimuth at an apex end is read twice.
  - **Unilateral, R2:** the horn snap moves a sheet's apexes by √(2r|d|), not |d|, so a near-horn apple drawn apex to apex refuses `SheetApexReached` with a recourse the user already followed. This falsifies my claim that the snap is the sphere's practice; the form matches, the metric does not. Also `read_seam_regions` is sphere-only (the PR body overclaims); `chart_iso_family`'s span change applies to every kind; `tangent::round` omits the sheet; editor-core's measure label.
  - **Unilateral, R1:** the fan-triangle row stops short of the horn, where its bound is tightest.
  - **Tally candidates:** none (no MAJOR).
  - **Fix pass:** the union, sent to the apex lane (resumed). The snap is to be decided in the metric that moves, with a stop rule: if it is a design fork against the ratified arc rule, it comes back to me.
  - **Class (logged at adjudication):** a wrong-X witness row refused by an earlier gate than the one it names cannot go red for X. Both spindle stages shipped one, so stage briefs now name the gate a witness must reach.
  - **Class:** a suite whose every face has the same sense cannot tell a sense-dependent reading's two branches apart. Look for other readings fixed only by a single-sense suite.
- 2026-11-04 — **PR 6497's fix pass is taken** (head `e6b2e75119`, CI green; the orchestrator read `sheet_major`).
  - **The horn snap** is now decided in the apex metric (`ApexEnd`, refusing `ApexEndOffSheet`). This is not a fork: `ArcReach` still picks the kind, and the near-horn band still refuses as a sliver, read in the metric the apex moves in.
  - The guards on `sheet_material_sign` are witnessed; there is a real apex witness row; the reviewers' bodies are adopted.
  - **Disclosed:** three snap mutants were not re-run after the order changed.
  - The review row is `docs/dual-review-log/rows/PR-6497.md` (a fair pair).
  - **Stage 2 is closed.** The parent row (`horn-and-spindle-tori-have-no-representation`) closes with it. The part-way revolve (P1) is the next spindle row.
- 2026-11-04 — **PR 6497 merged; the horn row is closed.** **Dispatched** `a-football-revolved-part-way-refuses-at-its-cap-meridians-certificate` (P1, M; single FULL review, an edge certificate near an apex) on `spiricarm/spindle-partway`.
- 2026-11-04 — **The sphere chart is up as PR 6509** (head `fe92371df8`, CI green).
  - **Premise (g) holds with a correction:** the pole rule needs the face's sense bit (`s_f·(1_N − 1_S) = W`), and it was checked on 131 face readings against Gauss–Bonnet. A pole on a loop moves its connector into the region term.
  - The P2 junction gap is closed on both charts by `connector_terms`.
  - **`cylinder_sphere_frame`:** 52 of 54 build at the oracle's volume. None is yet a legal operand: a later union refuses `Containment(PartialSphereFace)`. That is filed on INSIDE as `point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord` (P1).
  - Teapot wall 2 now stops at the handle's torus face.
  - **The lane closed the P0 and the P2 rows inside the PR.** The reviewers are asked whether each closure meets its row's "done when", and whether a cylinder × sphere result that cannot be a later operand leaves a P0 standing on INSIDE.
  - Also filed: `the-spiric-wall-lane-omits-its-junctions-connectors-from-its-region-term` (P2).
  - **Dual review dispatched** as two cloud sessions, with identical briefs (`spiricarm/review-6509-brief`, sha256 `7910ac19…`).
- 2026-11-04 — **PR 6509's dual is delivered.** Both reviewers returned APPROVE-WITH-FIXES on `fe92371df8`, with no MAJOR.
  - **Execution:** both ran it. R1 built 80 enclosure readings and R2 six pole-rule rows; neither found a wrong enclosure.
  - **Disclosed:** R2 read the style brief truncated and did not read the discipline doc or the plan's lessons. That is not an orchestrator relaxation (rule 4), so the pair stays fair, and the row notes it.
  - **Bilateral:**
    - the sphere's pads and guards are unwitnessed (about ten mutants survive every rotational row), stage 1's class again;
    - the INSIDE row is under-banded at P1 (taken: P0);
    - `at_its_volume` accepts `Pieces` on any run, reads the operand check off a substring, and has a 10⁴ ceiling slack;
    - teapot wall 2's pin reads only the message, stage 1's class again;
    - the corner pad is derivable (both gave an isoperimetric derivation; R2 adds a near-straight condition);
    - the closure's `m` has two homes.
  - **Unilateral, R1:** the twin-name lever's `abs` carries weight (an open loop certifies without it, executed); three docs describe a sense cross-check the route lacks; the refusal row runs under the own name only.
  - **Unilateral, R2:** the unit's own spec file was not on the branch; bodies that newly build have no truth checked.
  - **Tally candidates:** none (no MAJOR).
  - **Fix pass:** the union, sent to the sphere lane (resumed).
  - **Class (logged at adjudication):** "a pad or guard ships with a red row" was in this unit's spec and still went unmet for the sphere. Mutant scripts from review are the instrument that finds it. Future stage briefs require the implementer to run a mutant pass over its own pads before opening the PR.
  - **Re-band:** `inside/point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord` goes P1 → P0, in PR 6509. The orchestrator posts this note on INSIDE's log.
- 2026-11-04 — **The part-way football is up as PR 6521** (head `c974bfa84d`, CI green). A football revolved part way now builds as its lune. Lemon, apple, slim lemon, a lune past a half turn and a negative angle are each checked against θ/2π of the closed form plus the caps.
  - **The edge at an apex** is bounded by its distance from the nearer apex. The cone's `√|f|` is rejected, because on a sheet it accepts the other sheet; a mutant using it goes red.
  - **Where the band cannot decide a sheet lever near an apex**, the certificate takes the hull's certified reading (`Meters::certified`). The lane judges this allowed under DESIGN [verdicts]; the reviewer is asked to weigh it.
  - **A horn's part-way pinch** now refuses `NonManifoldAxisContact`.
  - **Filed:**
    - `a-horns-cusp-revolved-part-way-refuses-at-its-cap-meridians-certificate` (P2): at the cusp the two sheets are tangent rather than crossing;
    - `limb-2s-floor-on-a-sheet-reads-the-whole-torus` (P3).
  - **Review tier: single FULL**, set at dispatch. One cloud reviewer was dispatched (`spiricarm/review-6521-brief`).
- 2026-11-10 — **Resumed after a six-day pause.** The weekly usage limit stopped every lane on 2026-11-04 at about 11:00 UTC.
  - Nothing on the track moved meanwhile: both lane branches are where they stopped, and the program stayed `active`.
  - The sphere fix pass (PR 6509) had one local commit unpushed and 18 files modified. Its lane was resumed with a push-first instruction and a merge of main (about 3000 commits; `quad_lane.rs` and `rotational.rs` both moved).
  - **PR 6521's single FULL review was delivered:** APPROVE-WITH-FIXES, no MAJOR.
    - The apex fuzz ran 1M draws with no under-read.
    - The certified-interval fallback was judged consistent with [verdicts]: it chooses between two certified upper bounds, and the band decision on the result is unchanged. Not a question for Ev.
    - Found:
      - M7 is not equivalent; a cone row catches it.
      - The lune row cannot see θ's sign.
      - The witness row never reaches the side check.
      - The near-sphere football (R ≈ ±0.01) refuses part way, unfiled.
      - The horn-cusp row is under-banded (P2 → P1).
    - The fix pass was sent to the part-way lane, resumed.
  - **Class (logged at adjudication):** "a mutant declared equivalent without running every row of its subject" was wrong here. A row in another file caught it. An equivalence claim needs the whole subject's rows, not the PR's own set.
- 2026-11-10 — **PR 6521's fix pass is taken** (head `3de36b3eb8`, CI green). The orchestrator read `apex_grading`, which is a cut schedule and decides nothing. MINOR-2 (the near-sphere lune) is fixed in the unit: limb 2 gains breaks graded toward an axis end, and the lune row went from 4.5 s to 0.7 s. M1–M8, S1, S17 and G are all red. The horn-cusp row now builds its needle at 1e-6, and the four-arc horn refuses its mesh; both are recorded on that row. The row is closed. **The nightly on main is red on unrelated jobs** (editor-core battery, viewer, k-lint, 2026-11-10); those are not this track's ground.
- 2026-11-10 — **PR 6521 merged; the part-way row is closed.** Two P1 rows dispatched while the sphere chart's fix pass finishes. The torus stage waits on PR 6509, because it builds on the same lane files.
  - `a-carried-cylinder-pair-…` (M, single FULL review): measure the release split, then cheapen the dominant step on SPIRICARM ground or file it where it lives.
  - `a-horns-cusp-…` (H, dual): a phase-0 decide on a certificate at a tangency, with a stop rule for forks.
- 2026-11-10 — **PR 6509's fix pass is taken** (head `7c8e438b4e`, CI green, main's 3057 commits merged).
  - The sphere's pads now have red rows. Three are argued at their sites. The merged mutant battery is red except four, each argued.
  - The frame pins are structural. Teapot wall 2 reads its refused face's kind. The sense docs are corrected.
  - The orchestrator read the one unrequested change and accepted it: `a_cylinder_split_just_off_its_rim_vertex` allows `2·ε_mach·π` for the row's own f64 sum of two midpoints and π, which is rounding in the oracle, not the kernel.
  - The row is `docs/dual-review-log/rows/PR-6509.md` (a fair pair, with R2's reading shortfall noted).
  - **Stage 2 is closed.** The P0 projected-boundary row closes with the volume lane in. Its operand half now stands at INSIDE's P0.
  - **Next:** stage 3, the torus chart, which closes `a-torus-wall-trimmed-by-a-spline-rim-has-no-volume-lane` (P0) and teapot wall 2's stop.
- 2026-11-10 — **PR 6509 merged.** The sphere chart is in, the P0 projected-boundary row closes, and the operand half stands at INSIDE's P0. **Dispatched stage 3**, `the-rotational-lane-reads-the-torus-chart` (H, dual). It opens with a decide on the torus's `∮v du` under C9, and if no algebraic route exists it is an Ev fork.
- 2026-11-10 — **The cylinder-pair cost is up as PR 6805** (head `c2b6282453`, CI green).
  - **Phase 0 split** (release, perf): march and carry ≈ 0.7 s; edge certification 5–6 s; island winding up to 2.8 s; result gate 4.7–5.9 s; volume read 4–5 s.
  - **On our ground the volume lane dominated:** 600-span chords read at 16 pieces a span.
  - **The fix:** `span_pieces` spreads a round's pieces over a carrier's spans. No bound changed. The gate went from about 5 s to about 2 s; volumes are identical to 12 digits.
  - **Still 12–15 s per op**, on other programs' ground. Filed:
    - `pcert/a-chorded-edges-certification-hulls-every-span-of-a-625-span-chord` (P1);
    - `onehome/the-chord-joins-island-winding-crosses-every-span-of-a-chord` (P2);
    - two SPIRICARM P3s.
  - The P1 unit stays open until its remaining cost centres move; it is the PCERT row that holds them.
  - **Review tier: single FULL**, set at dispatch. One cloud reviewer (`spiricarm/review-6805-brief`).
  - The lane reported a red nightly row (`germ_tilted_rod::the_steeper_tilts_union_stops_by_identity`, ONEHOME's `NotFinished` shape). It is already filed as `tint/main-red-steeper-tilts-union-stops-by-identity-reads-the-wrong-refusal-shape`.
- 2026-11-10 — **The horn cusp is up as PR 6806** (head `0c3420d4cb`, CI green).
  - **Phase 0** traced limb 2 before building. No reading built on `|f|` reaches the band beside a tangency, so a part is read at its own height instead: ρ_s(z) = R − √(r² − z²), in a cancellation-free form, giving `Meters::at_height`.
  - **No fork:** no ratified clause governs it.
  - **On a sheet,** `certified` now takes the least of `over`, `at_height` and `apex_root`.
  - **A sheet's `v` is read about zero.** This fixes `a-wide-apples-tube-angle-passes-the-latitude-windows-cut`, whose done-when is now met.
  - **The mesh walk** names a cusp reached from below at −π.
  - **Mutants:** all red except the R > 0 guard, which the lane proved equivalent. The reviewers are asked to run that mutant over every row of the subject.
  - **Dual dispatched** as two cloud sessions (`spiricarm/review-6806-brief`, sha256 `71709f98…`).
- 2026-11-10 — **PR 6805's single FULL review: NOT-MERGEABLE-AS-IS** (1 MAJOR / 3 MINOR / 4 NOTE).
  - **MAJOR (executed):** `span_pieces` reads one piece a span whatever the span's extent. A long or near-pole span refuses its reciprocal, the round's flux goes non-finite, and `accept` ends the call. Faces main measures now refuse: a 17-cut rim with a 5.4 rad cut, and a 16-span disc 1e-3 from a pole. The PR body had said "costs work, not soundness".
  - **Also:** the schedule now depends on how a boundary is cut into edges, against the spirit of [tolerance.measure], DR-400's ruling for the rectangle lanes. The cost and chart-term halves are unwitnessed (three mutants survive); one cost row is circular.
  - **Fix pass sent:** a schedule read from each span's geometry, which answers the MAJOR and the [tolerance.measure] concern together. Plus a decision, argued in the PR body, on whether a non-finite round should refine rather than end.
  - **Class (logged at adjudication):** a speed change swept only for cost misses the refusal class: a coarser piece can refuse where a finer one read. The PCERT cost row's suggested spread meets the same class.

## 2026-11-11 00:58 — PR 6806 dual review adjudicated
Both reports in (R1 `0d673a3182`, R2 `ce84744f1d`, frozen head `0c3420d4cb`), both APPROVE-WITH-FIXES, no MAJOR, no unsound reading (R1 121,508 and R2 60,000 Interval readings against independent 60-digit oracles, 0 misses; MG equivalent over every geom-brep/sweep row in both). Blinding byte 28 (even, R1 = A); dual row dr 461 at merge. Accepted: R1 MINOR 1 (sheet `v` placed in the latitude window by `pcurve_cache` `Along::Latitude`, executed; the PR's sweep missed it); R2 MINOR-1 + R1 NOTE 1 (the limb-2 horn row's off half refused by the floor first; ×16 invisible); R2 MINOR-2 (the fuzz's `f_sup` not an enclosure beside the cusp, slack at the cusp's scale); R2 NOTE-4 (`near` vs `principal_in`, undisclosed); style bilateral: horn-ness spelled twice (one a float coincidence), z straddle ×2–3, the Option-seeded fold, stale `certified`/`apex_root` docs. Residue to file: `net_incidence`'s order (R1 NOTE 2), `implicit.rs` 227, the cusp-`v` Interval guard. Fix pass sent to the horn lane (a4f2bcdc9f9628bf0). Classes: a fix whose sweep keyed on one spelling of a class with two homes; a row whose off half is refused by an earlier gate (second sighting of the wrong-X-witness class); a fuzz whose reference is not an enclosure where the new code works.

## 2026-11-11 04:23 — PR 6806 merged; torus stage 3 opened as PR 6808, sent back
PR 6806 merged (`eb319b9df5`); the horn lane's clone cleaned. The torus lane opened PR 6808 (head `9918a3e0dc`): the torus as the rotational lane's third chart, the spiric wall an arm of the lane, the torus doors, radial hole and spiric round trip at sliced volumes. CI red on two existing 1.0 s timing rows (likely noise; a push re-gates). It filed its own P1 regression (`germ_plane_torus_spiric` pose (2, 0.5) T ∪ P, which builds on main, now escalates `props_chart_area_side`, diverging ±5e-5 → ±1e3 across rounds). A regression a diff introduces is fixed in that diff, so the lane was sent back to find the cause and fix it before the head is frozen for the dual review. Classes: a regression filed as residue instead of fixed in-PR.
## 2026-11-11 03:40 — PR 6806 fix pass read; state sync
The horn lane's fix pass (head `d266661e57`, run 42952045062 green) took every accepted item; the orchestrator read `azimuth.rs`, `chart.rs` and `walk.rs` (one `Window::Sheet`, `Chart::is_horn`, the band and log kept). Dual row written. Closed `a-horns-cusp-revolved-part-way-refuses-at-its-cap-meridians-certificate` and `a-wide-apples-tube-angle-passes-the-latitude-windows-cut`; residue filed by the lane at P4. Merging on green.

## 2026-11-11 04:50 — PR 6805 fix pass read; state sync
The cost lane's fix pass (head `6b75e1d9da`, run 42961306586 green) answers the MAJOR at its root: `span_schedule` gives each span the fewest pieces on which the azimuth turns through at most τ/16, so a span's count reads that span's geometry alone. That also meets [tolerance.measure]: `a_chord_read_as_one_edge_or_two_schedules_each_span_alike` pins it. On the reviewer's full sphere probe, the 56 to-target outcomes are identical to main's, and of the 336 single-round readings, none refuses where main answers. Both reviewer fixtures are adopted as rows. Mutants M1–M7 are red; M8 and M9 survived and their checks were deleted as redundant. A non-finite round still ends the call, argued in the body. The orchestrator read `span_schedule` and `term_schedule`. One out-of-scope move, read and accepted: two `step-export` `m7_swept_elbow` rows went to the slow set after crossing the 1.0 s bar (2.7–3.0 s in debug on main and head alike; the lane does not read spline walls). The P1 row is parked on PCERT's certification row. The volume read fell to 0.4–0.8 s, and the ops are still 11.5–13.5 s on PCERT's and ONEHOME's ground.
- 2026-11-11 — (PCERT orchestrator) PCERT's PR 6827 closed `a-chorded-edges-certification-hulls-every-span-of-a-625-span-chord`, the row you filed. Two things on your ground:
  - Limb 2 now shares your `props::taylor::pieces_where`, and `PIECE_TURN` (τ/16) moved beside it as its own value. It is no longer derived from `quad::EDGE_INIT_PIECES`. Your rotational lane imports it and its rows are unchanged, but a change to it now re-schedules both readers.
  - Your P1 `a-carried-cylinder-pair-marches-for-minutes-before-the-volume-lane-refuses` was parked on that row alone. It is unparked, with a dated re-measurement: ops now 9.9–11.5 s, `certify_edge_spec` 19–31% of each. What is left is check 4's projected hull lane, filed P2 on PCERT.

## 2026-11-11 06:00 — PR 6805 merged; 6808's regression fixed
PR 6805 merged (`76b0ec371c`) after the lane re-ran 79 sweep containment rows (11 modules, release, slow set) on the head against its merge base: identical outcomes, 78 pass and 1 fails on both (`the_steeper_tilts_union_stops_by_identity`, already `tint/main-red-…`). The cost lane's clone is cleaned. The cost row is parked on PCERT's. PR 6808: the regression's cause is a one-loop torus face, which main never asked to decide its whole-torus count, now asked to decide on a wide one-round window. Fixed by reading every count whose shifted area meets the window (sound: the true N is among them). A row is red on the cause, the P1 item deleted, CI green on `a729d5efe8`. Sent back once more to re-run its mutant battery against this head (the battery predates the window change) before the dual review freezes it.

## 2026-11-11 10:55 — PR 6808 frozen; dual review dispatched
The torus lane merged main's per-span schedule (PR 6805) and fixed the one defect the merge exposed: the schedule bounded only the azimuth's turn per piece, so a swapped meridian (which turns its level) took one piece a span; the torus schedule now bounds the tube angle's turn too, witnessed by the sector row. Mutant battery re-run on head `f87c193de8` over 113 rotational, spiric and taylor rows: 22 of 24 red; the `lo`-only `R` guard survives as equivalent; the `y`-spread mutant survives, argued (second order against an `h⁵`-weighted coefficient). All 63 slow sweep rows of `sweep`, `step-import` and `topo` pass at that head at the compiled ε (4034 s). CI run 42987604070 green. Frozen at `f87c193de8`; brief on `spiricarm/review-6808-brief` (sha256 `67f1cc31…`), H dual, two cloud sessions (R1 `session_018u3gVJWH3xZs35uGzi2Pfe`, R2 `session_018u3gVGt3gG8PXJyAvpD6yx`). Blinding byte 51 (odd, R1 = B).

## 2026-11-11 12:25 — PR 6808 dual review adjudicated
Both reports in (R1 `2ebda622c1`, R2 `960da6a79c`, frozen head `f87c193de8`), both APPROVE-WITH-FIXES, no MAJOR. Upheld by execution: the count window (R1 200k cases, R2 end cases), the lift and seam (R1 528+48 renamings, R2 every chain start and branch), the oracles against independent mpmath / closed-form readings (≤ 4e-15). Accepted: R2 MINOR-1 (the level anchor `v(t₀)` unpadded against the `e` contract, misses −4e-7 at δ = 1e-7 on an inner band, executed; in production δ is rounding-scale, but the soundness rests on an unstated precondition, so pad it); R1 M1 (the connector's lift at the edge-before's end, unwitnessed, a mutant certifies a wrong area), R1 M2 (`band_face` unwitnessed, a mutant certifies band + patch silently), R1 M3 (the spiric builder's and ring guard's refusals rowless); R1 N4 (spiric images short of their vertices); bilateral: the `R` guard's "equivalent" holds only on point brackets, the `y`-spread mutant sound by slack (a `by₃ ≡ 0` unit row), the swap oracle's zero slack (fails by 4e-16 on the all-harmonic sector), `edge_entry` reading the whole spiric triple for its turn; style: the whole-turn count read three times, `κτ` twice, `refined_turn` re-spelling `entry_turn`, `adapt`'s silent depth stop, a misnamed square rod, the window argued thrice, gross bounds on build-only germ rows, stale names in six `work/` rows, the f64 count loop past 2^53; R2's sibling sweep (the sphere still decides a one-loop face at a window end) to probe and file. Declined: R2 Q3 (containment-only rows, guarded by their mutant witnesses). Fix pass sent to the torus lane. Classes: a lift term correct at head that no row isolates (third sighting of the unwitnessed-guard class); an anchor whose soundness rests on where its value comes from rather than on the stated contract; an "equivalent" mutant whose equivalence holds only on the scalar the rows run.

## 2026-11-11 16:40 — PR 6808 fix pass read; state sync
The torus lane's fix pass (head `342c98f205`, run 43049038467 green) took every accepted item. The orchestrator read the anchor pad (`torus_edge_terms`: `κ·|Δu|·(e/r + deck)` per projected edge, the deck at the guard's own `1e-12·(1 + k)` turns) and the count handoff (`Junction::turns` read once and handed to `interval_loop_turns`, its only caller, the connectors and the lift; the closure's `periodic` gone). Mutants re-run over 167 rows; one new refusal row survived its first mutant behind a later check and was rebuilt to reach its own gate. The sphere sibling escalates on main as well: filed on QUAD (P2). Dual row written. Closed the torus-chart unit and the three issues it named. The f64 tangency row keeps its defect at a few ulps of tangency, recorded there. Merging on green.

## 2026-11-11 16:55 — PR 6808 merged; the two main reds dispatched
PR 6808 merged (`e916e99ad6`); the torus lane's clone is cleaned. The rotational-chart lane's three stages are done. PCERT's nightly-reds lane attributed two main reds to this program: a copysign census site from PR 6806 and two cylinder × sphere volume pads past a 1e-7 ceiling at ε 1e-6 since PR 6509. Both are P1, so both run before the sitting ends. Dispatched concurrently: the copysign site (`spiricarm/copysign-walk-site`; tier: single STYLE review, since the decision is small and can be read and believed) and the pad ceiling (`spiricarm/sphere-pad-ceiling`; tier: single FULL review, since whether a pad is sound or a ceiling is derived is a correctness claim). The P1 cost row stays parked on PCERT's chord certification row.

## 2026-11-11 17:25 — PR 6838 reviewed; state sync
The copysign lane registered `walk.rs`'s horn-cusp site as `f64` only (no mesh change; the census on the measured documents finds 0 copysign atoms), red on main and green on the head locally (a slow row CI's filter skips). Single STYLE review (APPROVE, no finding above NOTE) confirmed the site `f64` by type and the sweep complete, and bounded the sign read off zero by the π/4 chord step. Accepted: state that bound at the manifest entry (circle meridians only; other carriers are refused upstream by `classify_kind`), rewrap, complete the PR body's sweep list, file the class (the census counts sites `f64` by type, held by hand in growing manifest prose) as P3. The orchestrator set its cost to M (the fix is not obvious). Fix pass head `1c0ad29275`, run 43063990444 green. Row closed. Merging on green.

## 2026-11-11 17:46 — PR 6838 merged
PR 6838 merged (`b679336d03`); the copysign lane's clone is cleaned.

## 2026-11-11 22:00 — PR 6840 reviewed; state sync
The pad lane found the ceiling wrong, not the pad: the honesty pads and the round-0 remainder grow with ε, and the rows held them to a fixed `1e-7`. Single FULL review (APPROVE-WITH-FIXES, no MAJOR) upheld the per-face acceptance bound (`FaceRun::meets` → `fold_runs`) and the areas. Accepted: MINOR-1 (at 1e-6 the resolution ceiling sat 5700× and 16000× above the pads, nearly the kernel's acceptance restated; now per-ε guards at 4× the measurements at 1e-6, 1e-9, 1e-12), MINOR-2 (the ringed guard was 3.88×), NOTE-4 (the doc's linearity claim was false; the ceiling scales with the resolution, not the terms), NOTE-5, S1 (kept `pad_ceiling`, since `judged_at_resolution` marks every `AtTheSphere` body bad; it now reads `Stop`), S4 (areas from the fixtures), S6. Declined: MINOR-3 (a 4× guard can't see a 2× term; the frame's convention, not a regression). The class (four pad-ceiling vocabularies; the pose rows' guard keyed on ε by exact compare) filed P3. Process slip: the lane pushed an empty commit (`7d8a28856e`) to restart a CI run that sat queued past an hour, which the rules forbid; it stays (merge-only), and future briefs say to wait instead. Fix-pass head `7d8a28856e`, run 43102718072 green. Row closed.

New on the board: `main-red-the-endpoint-census-moved-in-four-props-files-since-6808` (P1, E), filed by PCERT's orchestrator: PR 6808 moved `certified_endpoint_census` counts in four props files. It is this program's, so it runs before the sitting ends.

## 2026-11-11 22:05 — PR 6840 merged
PR 6840 merged (`bd66d1d2c7`); the pad lane's clone is cleaned.

## 2026-11-11 23:00 — PR 6846 reviewed; the cost row parked; track handed back
PR 6846 (endpoint census): single FULL review, APPROVE, all 21 dispositions upheld. Accepted: the ring floor bound before its ask (now asked first, so the roster note is literally true), `primitive_each`'s premise overclaimed finiteness (a node overflows to NaN; still harmless, probed), and the bracket-equality class filed P2 (`props-sites-read-equal-certified-brackets-as-one-stored-datum`). Logged only: the sphere and torus count whole coverings two ways, the ring-torus test written twice, and the census's dispositions live in prose. Fix-pass head `9bf463377a`, run 43110086860 green. Row closed.

PCERT reopened the cylinder-pair cost row (P1) after its chord hulls landed: the ops take 9.9–11.5 s, and what remains is PCERT's check-4 projected door and ONEHOME's island winding, both P2. SPIRICARM's own share has been gone since PR 6805, so the row is parked on both, and both are raised to P1 under the blocker rule.

Handing back: no P0 or P1 row is dispatchable on this track. The program goes to `ready`, with P2 rows open: the spindle pcurve lane, the long-plane pad, the germ-union volume truths, the major-1300 tier-3 refusal and the bracket-equality class. This sitting merged 6805, 6806, 6808, 6838, 6840 and 6846.
- 2026-11-14 — **Seam, announced by TESSLANE:** PR 6943 changes two signatures in `crates/geom-brep/src/props/spiric.rs` (`window_rates` and `piece_speed` take a three-radius `Radii` instead of the whole edge; their bodies and their callers' answers are unchanged), adds `image_rates` there, and widens `props/taylor.rs`' `trig_range` to `pub(crate)`. The chord pass's spiric speed bound reads them.
- 2026-11-15 — (BOXFINISH orchestrator) PR 6982 deleted `topo::props::quad_lane::end_slack` (with `rectangle_winding`, `ChartSegment` and `SegmentSlack`): check 7's rectangle certificate now reads the lines its loop holds and pads each joint by `joint_defect`. `f64-spiric-wall-ends-near-tangency-can-read-a-closed-junction-open` and `the-rotational-lane-omits-the-image-chains-junction-gaps-from-its-region-term` both describe what `end_slack` pays; read them against `joint_defect` and the argument on `nurbs_face`'s doc.
- 2026-11-20 — (tracker sweep) **CONEARM merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 11 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From CONEARM` sections of `program.md` and `plan.md` (`docs/doc-ledger/conearm-merges-into-spiricarm.md`). (tracker sweep)
- 2026-12-07 — (TESSLANE unit 6, PR 8613) `crates/mesh/src/walk.rs` is the crate-private `mesh::boundary` (`loop_edges`, `loop_half_edges`, `edge_key`, `sides`, `overused_identified_edge_in`, `edge_curve`); retired outright with the curved lane: `loop_polygon`, `wrap_strip`, `band_columns`, `strip_columns`, `unwrap_tie`, `pinches`, `require_a_meridian`, `require_two_columns`, `splits_a_straight_side`, `iso_side_starts`, `walk_anchor`, `closing_side`, `traversals`, `lifted_rows`, `side_of`, `singular_point_at`, `one_opening_key` and `gap_is_noise`. This program's open rows that cite `walk.rs` or `mesh::walk`: `the-copysign-census-counts-f64-typed-sites-a-sym-scalar-never-reaches`. Not edited by unit 6.
- 2026-12-07 — (TESSLANE unit 6, PR 8613) filed `a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12` here: a bulge-0.02 lemon wedge refuses limb 2's `KernelLimit` on its spindle at ε 1e-12; unit 6's thin-lemon row stands down on it.
- 2026-12-10 — (TESSLIE, `tesslie/horn-cusp-copy`, seam note) Filed `props-names-a-horns-cusp-copy-off-the-arriving-meridian-beside-the-stored-lift` (P3, `design: true`) here: `sheet_apex_jumps` reads which copy of a horn's cusp a loop passes off the arriving meridian's direction, beside the stored lift topo decides it in. It agrees by construction on every valid body (measured; the row says why), and the three ways to make it one reading are a design fork, so no change to `crates/geom-brep/src/props/curved.rs` was made. The mesh half landed on the TESSLIE branch: `topo::chart::Chart::poles` lists a horn's cusp at both copies.
- 2026-12-12 — (TESSLIE, PR 8837 review) `props-names-a-horns-cusp-copy-off-the-arriving-meridian-beside-the-stored-lift` is re-banded P1 with no design question: the same fact read twice, and topo handing props the copy it decided is the answer (the row's dated section says why).
- 2026-12-10 — (EMBEDSMOOTH, lane `embedsmooth/iso-mint`, PR 8898; QUAD's dispatch decision) `crates/topo/src/props/quad_lane.rs`: a NURBS face is dispatched by its loop's SHAPE. `rectangle_patch` and `trim_rectangle` now answer `Ok(None)` for a loop of more than four sides on alternating axes with no step across a collapsed side (an L- or C-shaped all-iso loop), and `nurbs_face` sends it to `trimmed_face`, whose chords are exact on iso images (straight in the chart); `nurbs_face_cells` answers `None` there. Other non-rectangles still refuse "not four sides". The unit notch case now reads the polygon. Witness: the imported C-prism's back measures its analytic volume (`a_foreign_carrier_splits_at_each_c0_knot`), which refused before.
- 2026-12-18 — (GREEN, lane B, PR 9576) `a-long-plane-face-cut-by-a-torus-reads-a-wide-pad-about-a-point-off-its-plane`: its guard, `a_shell_whose_tori_meet_along_circles_keeps_each_torus_a_region`, is re-blessed at PR 7884's whole-surface readings (B5 2.52×, 2.52×, 10.5× apart at 1e-6, 1e-9, 1e-12). The row's table is per-face resolution's and its other bodies are not re-measured.
- 2026-12-22 — This sitting worked `main-red-three-cylinder-pair-volume-pads-pass-the-fixed-budget-at-1e-6` while SPIRICARM is `ready` (branch `spiricarm/cylinder-pair-pad-ceiling`). The budget was the wrong side: the crossed-cylinder bodies' pads are the rotational lane's honesty pads, flat across the resolution and ε-scaled, and the model measures no finer than ε. The four rows read the resolution ceiling plus 4x guards at 1e-6, 1e-9 and 1e-12 (`differential::off_at_resolution`); pins off. Evidence for the class added to `cylinder-sphere-pad-ceilings-speak-four-vocabularies`. (cross-program sitting)
- 2026-12-23 — (tracker sweep) VERDICT closed; `sphere-and-torus-loops-keep-hand-listed-carrier-refusals` (P3, E) moved here by `git mv` (`docs/doc-ledger/verdict-leaves-the-tracker.md`). Reading the sphere's loop through `RoundChart::read` changes which refusal a non-circle edge gets, so the tests that pin `SphereLoop` there move with it.
- 2026-12-23 — This sitting worked `a-full-revolve-football-does-not-finish-at-interval` while SPIRICARM is `ready` (branch `spiricarm/football-apex-turn`). The full revolves already finish at `Interval` (one band since PR 7414); the live witness was the lune revolved by half a turn, whose apex turn sits on `atan2`'s cut. `sheet_apex_jumps` now reads the turn on the branch cut at zero and decides the zero on the unsigned turn; `a_football_finishes_at_both_scalars` pins it. (cross-program sitting)
- 2026-12-23 — This sitting worked `props-names-a-horns-cusp-copy-off-the-arriving-meridian-beside-the-stored-lift` while SPIRICARM is `ready` (branch `spiricarm/horn-cusp-copy-from-lift`). Topo's flattening states the stored lift's `v` on each sheet loop edge (`LoopEdge::lifted`), and props' apex jumps and tip closure read the copy off it through the one rule topo's joint decision uses (`chart_singularity::sheet_apex_copy`). A needle cap's boundary now encodes its side. (cross-program sitting)
- 2026-12-24 — (OVOID, PR 10328 `ovoid/spheroid-kind`) **Notice, no behaviour change for a surface that exists today:** `Surface::Spheroid` is a surface kind that nothing builds outside tests. it takes the spindle sheet's spelling at each refusal, and no spindle arm changed what it reads.
- 2026-12-24 — (LATHE, `lathe/elliptic-cylinder`) **Notice, no behaviour change for a surface that exists today:** `Surface::EllipticCylinder` is a surface kind that STEP import alone builds, from a conic's `SURFACE_OF_LINEAR_EXTRUSION`; the extrusion will. No spindle arm changed what it reads.
