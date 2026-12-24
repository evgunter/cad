# Review: an edge that lies on a face's surface is read there whole (FULL)

Read `CLAUDE.md` first, and `docs/prompts/reviewer-style-lane.md` in full: that page is the second half of this review, beside the claims below.

**PR evgunter/cad#10569**, `embed/a-piece-on-its-own-carrier-is-read-in-closed-form`, at the frozen head `6b52cba86b2`, on main.

Read the PR body; the row it closes; in `crates/topo/src/clearance/part_distance.rs` the feet's reading whole (`by_feet` down to `on_the_face`, `feet_of`, `FeetSet`, `on_the_carrier`); in `crates/topo/src/cell_region.rs` `Near`, `near_is_free`, `cuts_in_one_piece`, `clears_every_stop`, `reads_within`; and in `geom_brep` `edge_operand` and `distance_within` **with every closed form behind them**.

**Terms.** A **part** is a stretch of an edge of one face, read against another face. Its **feet** are its points' nearest on that face's carrier (the untrimmed surface). A piece clears where a connected set of the carrier that holds its feet meets no **stop** (an edge or a vertex of the trim) and one point of the set is placed outside the face. The set reaches `within` from the piece, and `within` has to be at least as far as any point of the piece lies from the carrier: were it less, the set might be empty or in two parts, and one placed point would not speak for the rest.

## Claims to falsify

Hypotheses about the tree, not findings. A correction to one is a finding.

1. **`off` is a bound on the distance** from every point of the part to the carrier. `edge_operand`'s `Within` was written for an edge's certificate: say for each closed form, and for the sampled or fitted ones, what it promises over the whole span (a distance, a displacement, a residual of an implicit form; at stations or everywhere), and whether `distance_within` turns just that into a distance. Every pair of kinds: line, circle, ellipse, spline against plane, cylinder, cone, sphere, torus (ring, spindle), spline. Against dense samples at higher precision, at sizes from 20 microns to 100 m, near a cone's apex and a spindle's axis, and off the origin.
2. **The band it is asked at may be tiny** (half of what the trim stands past the band, down to rounding), and its two ends are scaled together. No form says `Within` there for a part that is not.
3. **What `off` is used for needs no more than the distance.** The reach about the feet's set and about the box of feet is not lowered by it (`FeetSet::own`): is that flag right for each of the three sets, and does `one_side_at_the_band` still hold what it held when a piece was short? A long part on a carrier that comes near itself: a spindle, a thin torus, a cone's two nappes, a cylinder a few bands across.
4. **No part reads clear that is within the band of the face**, against brute force: parts on the carrier that cross the trim, that touch it, that run along it a band and a half off, and that go round a closed carrier more than half a turn.
5. **Nothing that main clears is lost**, and what is newly cleared is right.
6. **It costs nothing where it does not serve**: parts off the carrier, and trims of many stops. Time them before and after.
7. **The rows can go red**: mutate `off` (half of it, and zero), the flag, the band it is asked at, and the place it is asked.
8. **The docs, the row and the PR body** say what is true on this head.
9. **Would you have built it so?** Is an edge's own certificate, which already holds that the edge lies on its faces, asked again here when the carrier is one of them? Is `Near::off` beside `Reach::within` one length held twice?

## Runs

Your probes and mutants only. One `CARGO_TARGET_DIR` outside the checkout; one build at a time; no slow set, no hosted run. Push probes to a branch of your own, `embed/a-piece-on-its-own-carrier-is-read-in-closed-form-review-<random>`, and nothing else anywhere.

## The report

Send it to the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`), at most 180 lines, then end your turn. **Never name your model**, in the report or a commit, and put no `Co-Authored-By` trailer on a commit. It carries:
- a **verdict**: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT;
- **MAJOR / MINOR / NOTE** findings: each claim answered (held, falsified, could not tell); each MAJOR marked DEMONSTRATED or BY-INSPECTION; each finding's class (code, test gap, contract or API, doc or claim only);
- a **`## Style`** section in the form the style lane sets, naming which of its questions you exercised;
- **spec deviations**, reported and not;
- a **rubric**: idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence;
- **what you executed** as against only read, and the wall-clock time taken.

Begin the first line with `ON ITS CARRIER REVIEW` and nothing else identifying.
