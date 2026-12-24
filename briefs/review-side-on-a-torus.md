# Review: a parallel beside a donut's top circle (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10580**, `embed/a-torus-faces-side-is-read-in-milliseconds`, at the frozen head `73950af665c`, stacked on evgunter/cad#10484 (`7c7df848727`): review only `git diff 7c7df848727 73950af665c`.

Read the PR body; its two tracker rows; `crates/topo/src/region.rs` whole from `walk` and `read_path` down to the legs (`Course`, `Round`, `one_side_along`, `meetings`, `clear_of`); `crates/topo/src/torus_region.rs`, and what its siblings for ruled faces and spheres hand the same walk; and `RegionMemo` in `clearance.rs`.

**Terms.** A point's side of a face is read by a **walk**: paths of one or two **legs** (parallels, meridians, rulings, great circles) from the point to one known to be outside, each crossing of the face's edges counted. A leg that runs along an edge, or meets one in the band, **grazes**, and its path says nothing. `Course::clear_of` lets a leg say that it does not meet an edge at all, before the crossings are looked for. **An edge that a leg does cross and that is called clear is a wrong parity, and a wrong side, silently, in every boolean.**

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **`circles_apart` is never more than the distance between the two circles**, at `f64` and at `Interval`: radii and centres from 20 microns to 100 m, axes turned by nothing, by rounding, by a right angle and by nearly half a turn, frames that are not quite unit, off the origin. Check the argument for the turn and the slide, and brute force.
2. **An edge that a round leg crosses is never called clear**, on each surface that hands `Round` legs (torus ring and spindle, cone, cylinder, sphere). The edge is stored off the surface by as much as the band, and the leg lies on the surface: what crosses in the chart may stand apart in space by how much? Is `past the band` enough for that, with two such errors, and at the bands this walk is asked at, which may be far tighter than ε?
3. **What counts as no meeting is right for the leg's end as well**: a leg whose target lies on, or in the band of, an edge that is called clear.
4. **No side that was answered differs**, against the old reading and against a truth of your own, on faces with circle, ellipse, line, spiric and **open** spline edges, and with seams. The lane's 62,880 stations had no open spline.
5. **What is newly answered is right.**
6. **The memo's answer is the asked one**: its key names everything that the answer hangs on.
7. **The replaced row did hold the defect** and nothing that should be kept: `a_plane_tangent_along_an_edge_escalates_in_band`. And `KEPT_TORUS`'s two new refusals are the band's edge and no loss.
8. **The rows can go red**: mutate the bound (drop the turn, drop the slide, halve either) and the decision.
9. **The docs, the rows and the PR body** say what is true on this head.
10. **Would you have built it so?** `one_side_along` by a plane's height still reads every other pair of a leg and an edge: does the same second order hide in one of them (a circle edge beside a meridian, a leg along a sphere's equator, an ellipse by its own top)?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-torus-faces-side-is-read-in-milliseconds-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `SIDE ON A TORUS REVIEW` and nothing else identifying.
