**You are a reviewer lane of the EMBED program** in `evgunter/cad` (a B-rep CAD kernel in Rust). You are not the orchestrator, so `memories/orchestration-model.md` is not about you. The orchestrator is the cloud session `session_018u3gVFQSECnnYvnvggrF2a`.

**Read first, in full:** `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: the standing second half of this review); `memories/review-and-dependency-policy.md`; `memories/output-stability-as-justification.md`.

**This is a FULL review: claims to falsify, plus the style lane.** Work alone: read no other reviewer's branch, report or probe of this unit, and message no session but the orchestrator. Your probe branch is `embed/rest-on-the-axis-review-` followed by six random hex characters you generate now. Open no PR, comment on none.

## What you are reviewing

**PR 10102**, `embed/rest-on-the-axis`, at the frozen head `c903b6d59a8d1d78207df8fb7e5edcc81c5d98f2`. It is stacked on PR 10051, which is reviewed apart. This unit is three commits: `git show 0b03bd8f24 175e741916 c903b6d59a`; its parent is `09db40675f`. The kernel change is one more floor of a piece's distance to a face's carrier (`piece_of`, `crates/topo/src/clearance/part_distance.rs`): the distance to a surface of revolution read in its meridian half-plane.

Read the PR body; every tracker row it carries; `part_distance.rs` from its head to the cells' search, `piece_of` and every reader of its floor above all; `carrier_distance` in `crates/geom-brep/src/curve_face/`; `[topology.tiers]` in `docs/DESIGN.md`.

**Terms.**
- eps is the tolerance (1e-9 m by default); the **band** is eps to 10 eps.
- A **part**, or the **rest** of an edge, is asked that it stand more than the band from another face. The reading is **from below**: too great a distance is a wrong verdict, too small a one costs time or refuses a valid body.
- **rho** is a point's distance off the surface's axis, **h** its height along it. The distance to a surface of revolution is a function of the two alone.

## What is at stake

**A floor greater than the true distance** clears a part that is within the band, or that crosses: a silent wrong verdict, on main as soon as it lands, since every part is asked it. A MAJOR; demonstrate it. A body that gets dearer is a finding.

## Claims to falsify

The dispatcher's statement of what the unit asserts: hypotheses about the tree, not findings. A correction to one is a finding.

1. **The half-plane formula is the distance, or less**, on each carrier: plane if it has one, cylinder, cone and both its nappes, sphere, ring torus, horn, both spindle sheets (which circle each is in rho >= 0, and what of its arc is on the sheet), a radius or an offset near zero. Sample it against the surface itself and not against the formula.
2. **rho and h are enclosed over the whole stretch**, by the mean value of what is affine in the point: a line, a circle, an ellipse, a spiric, a spline; a long stretch; a frame whose axis is a unit only to rounding; far from the origin. At `Interval` and at `f64`: whose rounding is in the bound?
3. **An enclosure of rho that straddles the axis**, or a stretch that starts at, touches or crosses the apex or a pole, is read as it must be.
4. **Every reader of the floor** still means what it says with a greater one: the feet's `within`, a refusal's stated bracket, the stall count, the cut taken.
5. **It never refuses**: it only fails to clear, and the later readings get their turn.
6. **One home**: the formula stood in the arcs' reading before, for a cone and a ring torus. Is it written once now, and do the arcs that gained carriers read them right?
7. **Nothing moves but from undecided to decided**: compare the doors over every body you can, with the parent commit `09db40675f`.
8. **Cost** on bodies with no edge near an axis.
9. **The rows can go red.** Re-run the author's mutants by their definitions. Your own: rho read without the axis's straddle; the other sheet's circle; one nappe's line for both; the product with the parameter's range left out; the floor read from above.
10. **The docs, the tracker rows and the PR body** say what is true on this head.

## Runs

Reviewer runs are unique signal only: your probes and mutants, and the author's mutants re-run. One `CARGO_TARGET_DIR` outside the checkout; `CARGO_BUILD_JOBS=3` for sweep; one build at a time. Do not run the slow sets whole, and dispatch no hosted run. Launch a run longer than ten minutes detached and poll it. Push probes to your own branch only.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `AXIS REST REVIEW` and nothing else identifying.
