**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/refusal-text-is-not-cause.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/section-run-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**`embed/section-run-through-junction`** at the frozen head `d95f16bf8d0cc86eda2cd7b170427166f170979c`. Read `git diff origin/main...d95f16bf8d0cc86eda2cd7b170427166f170979c`. The kernel change is `crates/topo/src/injective.rs` alone: `shared_run` and `reaches_under_a_turn` replace `ruled_run`, in `reading_in`'s both-shared arm and `graph_read`'s `runs_on`, and the run's rectangle is now asked `chart_regular`. The rows are `injective/presentation_rows/sphere_run_rows.rs` (new), the cylinder's, cone's and torus's turn rows, and one slow sweep row.

Read the unit's row whole, "Built" section included: `work/embed/two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens.md`. Read `docs/DESIGN.md` `[topology.tiers]`, above all "A side". In the kernel: `curve_onward`, `runs`, `apart`, `graph_read` and its `clear`, `chart_regular`, `whole_turn`, `walls_run`, `beside_curve`, `certify_pair`.

**Terms.**
- ε is the tolerance (1e-9 m by default); *the band* is ε to 10ε, where nothing is decided.
- The *embedding question* asks whether a body's faces meet only on what they share. It walks pairs of cells of two faces' charts.
- A face is *presented* in a cell when its part of the cell is written as one side of a curve in the chart. Two presented faces that share the curve are then parted by a derivative across it.
- A *run* is two edges of a face read as one curve through the vertex they share, a graph over one chart axis. *Both shared* means the two faces asked about share both edges.
- *R* is the rectangle the reading covers. *Columns* are the axis the run is a graph over.

**Why it exists.** Where a section curve crosses a face's own seam it is cut at a vertex into two edges, at a straight angle. A plane, a cylinder and a cone read such a corner as one run; a sphere and a torus did not, so valid unions refused. The orchestrator chose to read the run there (choice A in the row).

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

**What is at stake.** A presentation that puts the face on the wrong side, or that leaves out a piece of the face inside `R`, certifies a body whose faces cross. That is a silent wrong verdict and a MAJOR: demonstrate it with a body or a fixture. A wrong refusal costs completeness only, unless main certified the body.

1. **"Under a turn, edge by edge" is the whole premise.** Every fact `curve_onward`, `runs` and `apart` take from an edge's *kind* (a conic, a wall image) follows from each edge reaching under a turn on each periodic axis. List what each of them assumes and check each. In particular: how many copies does `apart` read, on one axis and on a torus's two together, the diagonal copies included; is that enough wherever `R` stands in the chart and whichever lift the row carries; and does the other edge, lifted to meet the vertex, still fall under it?
2. **The two together may pass a turn and nothing is lost.** The argument in `shared_run`'s doc: `clear` bars an `R` a turn wide across the columns; along them, columns a turn wide hold a copy of the run's own entry point, which `apart` refuses. Is there always an entry point, also where the run starts inside `R`'s columns, or `R` is grown to the other edge's reach? Attack with two edges that close on each other, with `R` just under and just over a turn, and with the vertex near `R`'s side.
3. **`reaches_under_a_turn` bounds the edge's reach from above.** The hull of `PIECES` boxes over `(t0.lo(), t1.hi())`. Is each box an enclosure on every carrier and row this now admits (a spline's projected row on a sphere, a torus, a cylinder, a cone; a circle on a sphere)? Can consecutive boxes sit on different branches of a periodic angle, so that the hull is wrong in either direction? What does a non-finite or empty box give?
4. **A cusp is not read as a straight angle.** The lean is undecided for both; the advance along the columns is said to tell them apart. Attack with a cusp whose arms are both shared, at the vertex and near it, on the sphere and the torus, where the graph axis is the one the cusp is nearly square to.
5. **The side is right.** The face is on the side the read edge's loop names, all along the run and past the vertex, on both the sphere and the torus, for a hole's loop as for an outer one. The sampled check in the row covers one pair of vertices and leaves out 16v1. Repeat it by your own means on a body of yours, with an oracle that shares no code with the reading.
6. **Poles and the apex.** `R` is asked `chart_regular` *as grown*. Is it asked on every path that uses the run, and are the pieces of the run outside `R` irrelevant? A section edge that ends at a pole, passes within the band of one, or whose seam is the pole's own meridian.
7. **What dropping the conic asks opened.** A cylinder and a cone now read two shared section splines, and two conics of different carriers, as one run. No row in the lane's report names a real body for it. Build one or show the fixtures reach it. Is anything `ruled_run` refused, beyond the turn, now read?
8. **Nothing main certifies is refused.** An edge `ruled_run` or `walls_run` took by kind may now fail `reaches_under_a_turn`, whose boxes are wider than the edge. An arc of nearly a whole turn is the case to try, on a cylinder, a cone and a torus, at both scalars.
9. **The slow row proves what it says.** `a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded`: one pair, picked by `rfind` as "the cheaper". Does it stay red where either chart reads no run? The whole solids were certified only with a second scope lifted in a scratch build. Is every sentence that says a whole solid moved true of this head?
10. **The pins can go red.** Re-run the author's ten mutants by their definitions in the row. Add your own: `apart` reading one copy fewer on one axis of a torus; the pole check asked of `R` before it grows; `reaches_under_a_turn` over the edge's middle half; the other edge's lift off by a turn; the lean's decided arm admitted. Report which rows go red by name.
11. **"No row crosses near the junction, since none can be built."** Is that true? Try faces that are nearly tangent at the vertex, and a third face or a second shared run that comes back into `R`.
12. **The docs and the rows filed.** Each sentence true on the head, on every path; each of the four rows filed says what was measured and no more.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole; the whole solids take eleven minutes each, a pair three to five. Launch a run longer than ten minutes detached and poll it. Hosted CI is read by the orchestrator. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `SECTION RUN REVIEW` and nothing else identifying.
