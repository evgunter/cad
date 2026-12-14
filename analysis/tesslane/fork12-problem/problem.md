You are a designer lane for the TESSLANE program of evgunter/cad (a B-rep CAD kernel in Rust). Read `CLAUDE.md`, then `docs/prompts/designer.md` IN FULL before anything else: it binds this work. You design; you change no file, push nothing and comment nowhere. Report to the orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p) with the `send_message` tool. Another designer is weighing the same statement; you will not see its report until both are in.

Your checkout is the implementer's branch `tesslane/lattice-node-out` (it holds the README text Ev signed and the rule as the lane has built it so far; the lane is still working, so `git fetch` and read `origin/tesslane/lattice-node-out` if you want its latest).

## The problem

On 2026-12-14 Ev signed two additions to `crates/mesh/README.md`, `[mesh.sizing]` (`[ev]` PR 8761, design fork 11, `docs/DESIGN-FORK-LOG.md` row 8761). One of them, in the bullet "The lattice keeps clear of the boundary", is the cure for the tracker row `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md`: a lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again.

The implementer built that sentence and measured it before going further. **As signed it meshes two of the eight cells the row lists as refusing.** Its report is below, whole. In short, by its measurement:
- r 0.1 at c 0.8 and 0.85 mesh (and c 0.95, which the row had not traced);
- r 0.1 at c 0.54, 0.55, 0.56, 0.58 still refuse: after the first removal the remaining folds are one rim point and two lattice nodes, the signed sentence does not name them, they take the centre cure, and the cure's points walk onto the rim as before;
- r 0.05 at c 0.85 and 0.58 still refuse, and the lane computes that no removal of lattice nodes can mesh them: the rim chord's middle lies nearer the axis than any point of the face;
- nothing that meshes today changes under the signed rule, on `mesh`'s ci set or on the pole map.

So the signed sentence is sound as far as it goes and does not cure the row. **What needs deciding: what should hold for the faces that still refuse, and what, if anything, should the README say differently.** There appear to be two different things in the residue (the c 0.54 to 0.58 cells and the r 0.05 cells); whether they are one question or two, and whether either is a question at all, is yours to say.

The lane's report includes a wider spelling it tried while measuring. That is data about what the code does under it, not a proposal you are asked to grade: the options are yours to find.

## Where to look
- `crates/mesh/README.md`, `[mesh.sizing]`: the bullets "Rim chords use the face's grid step" and "The lattice keeps clear of the boundary" (both carry Ev's signed additions), and the angular cap (`sizing::PIECES_PER_TURN`).
- `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md`: the body, the cells, the geometry of the fold ("Why"), and the "Weighed" section, which says how fork 11 reached the signed sentence and why it names only lattice nodes.
- `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, "Traces" 6, 7b, 7e, both 7h entries, and both 7i entries (7i counts fork 11's other rule, the chord's cut, on torus faces: it fires on right meshes there, which is why that rule names plane, cylinder and cone only).
- `docs/DESIGN-FORK-LOG.md`, row 8761, and PR 8761's body, for what the two designers of fork 11 agreed and what they left open.
- The code: `crates/mesh/src/trimmed.rs` (`TrimmedFace::attempt`, `emit`, the fold rounds), `chords.rs` (`tighten`), `sizing.rs`, `correction.rs`, `validate.rs` (`folded`).
- A sibling lane is building fork 11's other rule (the chord's cut) on `tesslane/chord-lens-cut`; it is not in your checkout and has reported nothing yet.

If a measurement would settle something, say exactly what to run and on which cells: the implementer's probe is alive and I can have it run. Do not build or run long jobs yourself beyond what you need to check a claim.

## Your report
By `send_message`, in the form `docs/prompts/designer.md` asks for, with its `## For Ev` and `## For the orchestrator` sections. Mark what you read, what you computed and what you assume. Do not name the model you run on anywhere in the report.

## The implementer's report (2026-12-14T20:18Z, branch head `cb13b8ce26`), verbatim

TESSLANE lattice-node-out — first report (measurements), head cb13b8ce26 pushed. Measured = run here (debug, N=8, default ε, a scratch probe not committed); inferred = marked.

BUILT (pushed): in `TrimmedFace::emit`, a folded CDT triangle whose corners are one lattice node (a laid node, `Candidates::is_node`) and two `Slot::Boundary` points puts that node in `out`; every other fold queues its centre as before. `attempt`: if `out` is non-empty the nodes are taken out for good (`Candidates::take_out`, place barred), a removal round is spent (own budget `MAX_REMOVAL_ROUNDS` = 16, typed refusal `FoldedTriangle` when spent, `curing_a_fold` set so debris renames as today), and the attempt's other folds wait for the rebuild. `correction::point` skips a free side whose middle is a barred place and takes the next farthest (None if none). Docs: module "Taking a lattice node out", FoldedTriangle doc + Display cure clause.

THE BLOCKER — the rule as signed does NOT mesh most of the row's refusing cells (no regression anywhere, see below):
| cell (δ 1e9 and 1 alike) | main | rule as signed | wider variant W (below) |
| r0.1 c0.8 | Folded | meshes, 2 removal rounds, 16 nodes, 0 fold rounds | same |
| r0.1 c0.85 | Folded (18 rnds) | meshes, 2 rounds, 16 nodes | same |
| r0.1 c0.54, 0.55, 0.56, 0.58 | Folded | Folded: 1 removal round (6 nodes), then 19 fold rounds | meshes, 2 rounds, 14 nodes |
| r0.05 c0.85, 0.58 | Folded | Folded (2 rounds, 20/24 nodes, then 19 fold rounds) | Folded |
| r0.1 c0.95 face 1v7 (not mine) | Folded | meshes, 2 rounds, 18 nodes | meshes |
Trace at r0.1 c0.56: round 1 takes the 6 nodes beside the rim chords; the next attempt's 4 folds are each ONE rim point + TWO lattice nodes, e.g. B10(−155.2°,270°) N5(−137.2°,180°) N8(−94.3°,225°). They take the centre cure; each centre then folds as (added point, rim chord) — not a lattice node, so not taken out — and walks onto the rim (−130.38°, 90.002° by round 12): 7e's Variant A cycle again.
W = "a fold with ≥1 lattice node and ≥1 boundary point takes out all its lattice nodes" (also tried "any fold with a lattice node": identical results). W meshes all four r0.1 cells.
r0.05 is out of reach of any node removal (measured + computed): every lattice node goes (3 rounds, all 15), and the boundary-only triangulation left folds (B9 v270, B6 v90, B10 v270: across the tube). Computed: the rim chord at w≈50.2° has its middle at R·cos(w/2)=0.906 from the axis, inside the tube's inner equator 1−r=0.95, so any face point within ≈17.5° azimuth of a chord's middle is past that chord's line; no third corner on the face clears it. That needs finer rim chords (N or the chord pass), not this rule.
Ordering: doing removals and centres in one round ("simultaneous") changes nothing on these cells (measured).

MEASUREMENTS ASKED FOR:
- mesh ci set (`cargo nextest run --profile ci -p mesh`, 423 run): rule off / as signed / W: per-face outcome and rounds identical in all three; no face takes a removal round. The 12 face meshings with fold rounds (2× funnel cone 6v3 5 rnds, 4× route_rows sphere 4v1 2 rnds, 6 trimmed::tests sphere faces 1–2 rnds) unchanged: their single-non-boundary folds are on cure points (7h). No face whose mesh changes (no removal ⇒ no barred place ⇒ correction unchanged; the reordered side choice keeps max_by's tie order).
- pole map (48 meshed cells, recording copy of the sweep row): off 39 mesh+geometry / 9 Folded; as signed 39 / 9, same cells; W 39 / 9. Removal runs on 30 of 96 sphere-face meshings, 408 nodes. Rounds e.g. fold 12→10 + 1 removal, 3→0 + 1 removal, 6→7 + 2 removals (63 nodes); each removal there is followed by one correction round and the cell passes assert_meshed_geometry. The 9 refusals: fold 28/31/32 on main → fold 32 + 2 removals (budget end, same type).
- corrections refused by a barred node: 0 on ci set, 0 on the map, 0 on the row's δ 1e9/1 cells; 2 on r0.1 c0.85 at δ 0.3 (one face). Fold centres at a barred place: 0 everywhere. I chose "take the next farthest free side" (barred middle = the node coming back = the cycle). Both choices give the same outcome on that cell.
- off-row δ (r0.1, δ 0.5/0.3/0.2, c 0.8/0.85/0.56/0.95): no cell that meshes on main stops meshing. δ 0.3 refuses on main and under the rule (2 removals, then a correction point near the rim folds and walks).
- removal rounds: most taken anywhere measured = 2 (3 under W); budget 16.

QUESTION: the signed sentence meshes 2 of the 8 cells the unit targets; W meshes 6, and 2 are unreachable by removal. Do you want (a) the signed rule shipped as is, rows pinning c0.8/0.85 meshing and c0.54–0.58, r0.05 refusing, or (b) W brought to the designers/Ev as a README revision (it changes "joins to two boundary points")? W measured no change on ci or the map either. I'm proceeding meanwhile with (a)-independent work: rows, budget row, δ row, mutation table. Not yet done: c=0.9 (boolean panics before meshing in the scratch's unwrap; not read), corner-brick row body.
