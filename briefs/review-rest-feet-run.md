**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone. Another reviewer may be reading the same head: read no other branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/rest-feet-run-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10051**, `embed/rest-feet-run`, at the frozen head `09db40675fec0831cbde0b40a21620f3b7a91051`. Read `git diff origin/main...09db40675fec0831cbde0b40a21620f3b7a91051`. The kernel change is `by_feet` and what it calls in `crates/topo/src/clearance/part_distance.rs` (it replaces two readings, by projection and by placement, which the diff deletes), and `near_is_free`, `clears_every_stop` and `side_of_station` in `crates/topo/src/cell_region.rs`, which `near_region_lifted` now reads too.

Read the PR body; every tracker row it carries; `part_distance.rs` from its head to `split`, `read_to_face` above all; `cell_region.rs` down to its tests, `Near`'s premise and `cuts_in_one_piece` first; the point-in-face doors a station is given to; `Keyed::trim_parts` and `parts_beside` (`crates/topo/src/injective/near_run.rs`); the deleted readings, on main; and `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- ε is the tolerance (1e-9 m by default); the band is ε to 10ε.
- A **part** is a stretch of one face's boundary, or a vertex, that does not meet what two faces share. It is asked its distance to the other face *as trimmed*: past the band it clears, within it the body is refused.
- The **trim** is the face's edges and vertices, its **stops**; a **seam** is none. A stop's **certified error** says how far it may lie from the face's carrier.
- The **foot** of a point is its nearest point on the face's carrier.
- A **run** is a stretch of consecutive pieces of the part, each near the carrier; its feet are placed by **one station**.

## What is at stake

**This is live on main**: `Embedded` asks every part today. A part cleared that is within the band of the face, or crosses it, is a silent wrong verdict and a MAJOR; demonstrate it. A part refused that is past the band is a wrong refusal of a valid body: a MAJOR where an ordinary body meets it. A part handed on to the cells costs time.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **One foot speaks for a point.** The carrier points within the band of a point `c` are one connected set holding its foot, and none is a trim point where the trim is past the band from `c`; so a foot off the face puts the whole face past the band from `c`. Press it where the trim lies off the carrier by its own error, where `c` has several nearest points, and where the face is a thin sliver.
2. **A piece's set holds the foot of every one of its points and is connected**, for each of the two sets `feet_of` reads (the near set or the projection; the box of the feet), on every carrier, with the station inside it. The cone's two forms and a point near its axis; a sphere's pole; a ring torus's inner side; a spline part over a crease.
3. **Two consecutive pieces' sets meet**, whichever kind each is, so one station places the run. What of an end whose foot is not unique, or one whose piece is read by the box on one side and by the near set on the other?
4. **A run ends exactly where it must.** A piece past the band hands no side on. Build a part that is low outside the trim, rises over it, and comes down over the face; one that dips to just under the band between two high stretches; one that ends at a cut.
5. **The part's own distance clears a stop for its set** (`apart`, `trim_low`): is what is subtracted right where the set's reach is the piece's greatest distance off the carrier, and right for a stop with an error? Is `trim_low` ever used where the set is not about the part itself?
6. **`Inside` then refuses truly**: the gap `on_the_face` returns is a distance from a point of the part to a point of the face.
7. **A seam is not the trim**, and a face whose loops hold a seam is placed right: across it, on a whole turn, at a period of the chart, on a closed surface with no other edge.
8. **What stands down** (`None`): a window read through a motion, a carrier with no closed form, a run with no station placed, 1,024 pieces read. Does each hand on to the cells, and does any part that main decides now end undecided or refused? Compare the two over the bodies you can.
9. **The first reading before all this**, a part past the band from the face's window, is sound at every scalar and pose.
10. **`near_region_lifted` answers what it did** for its other readers, after the split into two steps.
11. **Cost.** At most tens of pieces a part, by the author. Find the part that is dear: beside a curved trim a band or two off; a long edge along the carrier; a spline. Compare with main.
12. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: a run's side kept past a high piece; one stop left out; the near set read at half its reach; the station taken off the piece; `trim_low` read from above; the box of the feet read on a cone at both forms; `Inside` read as clear.
13. **The docs, the tracker rows and the PR body** say what is true on this head, and the module's first page still describes the reading order.

## Runs

Your probes and mutants, and the author's mutants re-run: unique signal only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time, `CARGO_BUILD_JOBS=3` for sweep. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `REST FEET RUN REVIEW` and nothing else identifying.
