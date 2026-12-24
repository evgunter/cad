# Review: how far a region runs from a point (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10538**, `embed/a-covers-range-is-read-from-a-point`, at the frozen head `3b4de863304`, on main.

Read the PR body; the row it closes; `crates/geom/src/cover.rs` whole where it reads along a direction; `extent/near_run.rs`'s `Chord`; and every caller that the diff touches, each beside its old form.

**Terms.** A **cover** is a region known to hold a piece of an edge or a face. `range_along(p, dir)` is the least and the greatest of `(x - p) . dir` over it, rounded outward. A **support** is one end of that. At `Interval` both are certified; at `f64` they are plain.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **It is still a bound.** For every kind of cover, every node (piece, meet, hull, convex) and `Pieced`, the range from `p` holds every point of the region: at `Interval`, at the origin and far out, with `p` in the region, beside it and a long way off, `dir` not unit and near zero, a frame that is not orthonormal, a negative radius. Against brute force.
2. **It is never looser than the old one by more than rounding**, `p` near the region and far from it. Where `p` is farther from the region than the world's origin is, it can only be looser: which callers name such a point, and does it cost any of them?
3. **Every caller's algebra is right**: the sign, which end is which, the point's own height, a factor that is no longer divided out. Rewrite each from its old form. `step_import::one_record::gap`, `solid_contain::ray_passes_beside`, `splitting::classify`, `FaceRun::of_support`, `cover::support_slab`, `offset_axial` and `boolean::witness_span` most of all.
4. **Two regions that are compared are read from one point.** No pair is left of which one is read from its own.
5. **`Chord::curved` with the range alone** holds the piece as well as the two bounds that it replaces did: no piece is held by a shorter segment than its points need, and no gap between two edges reads less than it did by more than rounding, near the origin and far out, on splines of one span to 400, conics and lines.
6. **No hand-written subtraction is left**, in any crate and in any other spelling (a `dot` of `p - origin` beside a support; `vec_of(p).dot`; a `SplitPlane` offset), except where the PR body says why.
7. **No verdict gets worse.** Say what you ran.
8. **The rows can go red**: mutate each kind's reading yourself.
9. **The docs, the row and the PR body** say what is true on this head.
10. **Would you have built it so?** Is `support_from` beside `support` one door too many? Does a caller that means the world's origin say so?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-covers-range-is-read-from-a-point-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `RANGE FROM A POINT REVIEW` and nothing else identifying.
