# Review: a near run's start is kept beside its edge (STYLE)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: this is a style review, and that page is its instrument. The claims below are few, and you falsify them by reading and by small probes.

**PR 10105**, `embed/a-stops-start-is-kept`, at the frozen head `15c2ed428ca28c547fdabf38beed4d946fd33be3`. It is stacked on PR 10051, which is reviewed apart: read `git diff 09db40675f...15c2ed428ca28c547fdabf38beed4d946fd33be3`. It conflicts with main until PR 10051 lands, which is known.

Read the PR body; both tracker rows; `crates/geom-brep/src/extent/near_run.rs`; and `clears_every_stop`, `LiftedArc`, `NearPiece` and `BoundaryStop` with their users (`crates/topo/src/cell_region.rs`, `crates/topo/src/clearance/part_distance.rs`).

**Terms.** A **near run** brackets how near two edges come, by cutting them in pieces. Its **start** is what it reads of an edge before it compares it with anything. A **stop** is an edge or a vertex of a face's boundary, and a **set** is a piece of an edge that is being placed on the face.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **The kept start is the start**: for every carrier, and at `f64` and `Interval`, a run from it or to it is the run that the edge itself starts.
2. **It cannot go stale**: nothing can change an edge under its start, or give one edge's start to another.
3. **It has the right home**, and there is one way to say it: `RunFrom::Span` beside `RunFrom::Kept`, `RunPart::Edge` beside `RunPart::Kept`, `LiftedArc` for a stop and for a set alike. Would you have built it so?
4. **The new order in `clears_every_stop` decides what the old one did**: the caller's distance is asked first, then the run.
5. **It costs nothing where no run follows**, and a start handed on is cheap: what is copied, how often, and how much is held for how long?
6. **Every place that makes a start again for the same edge** is changed, or named. The author names one that is not (`read_to_face`). Look for others.
7. **The rows can go red**: mutate each.
8. **The docs, the rows and the PR body** say what is true on this head.

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-stops-start-is-kept-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `STOPS KEPT REVIEW` and nothing else identifying.
