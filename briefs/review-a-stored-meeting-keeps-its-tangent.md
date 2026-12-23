# Review brief: PR 10129, every stored meeting keeps its tangent

- **The PR:** 10129, branch `scalar/a-stored-meeting-keeps-its-tangent`, FROZEN HEAD `9f2217b60cecea9e2c202e811bd4d5e2f2aad4b1`. Diff: `git diff a128cda869a00f00f1d6b35cba218630cd0ca48c...9f2217b60cecea9e2c202e811bd4d5e2f2aad4b1`; compare with main at `a128cda869a00f00f1d6b35cba218630cd0ca48c`. The PR body is the author's account, and what it says ran is a claim.
- **Unit rows:** `work/scalar/stored-beside-reads-a-huge-tangent-off-a-touch-at-a-dual-over-f64.md` and `work/scalar/other-arms-split-at-a-boundary-meeting-with-a-zero-tangent-at-a-dual-over-interval.md`.
- **Implementer brief**, on `scalar/briefs`: `a-stored-meeting-keeps-its-tangent.md`.
- **Tier:** SINGLE, letter M, FULL. A wrong tangent is a wrong gradient with nothing that says so.
- **Ratified text:** `docs/ERROR-DESIGN.md` E4 and E9; `docs/DUAL-DESIGN.md` DL6; `crates/geom-core/README.md` DL5.2.
- **Your rows** go on `scalar/review-meeting-tangents`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

## What it does

`curve_pair::meet` hands out each meeting with its tangent, read after the search from the equations that the meeting solves (`curve_pair/tangent.rs`). Which equations is said for each candidate by the reading that found it (`pose::Root`): a crossing's, a contact's, its own, or unread. The door that three arms of the Boolean asked goes.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **No value moves at `f64`, `Probe`, `Interval` or `Sym`.** `carried` gives its input back there. Does the decision log move, at any scalar? The angle that an unread candidate is selected on is said not to be logged. `reduce::spline_face` stores `curve.carrier().eval(t)` as the pierce's point, as before.
2. **One full Newton step of the closest pair's equations is the implicit derivative**, for a pair that stands a gap apart too. The first form was the Gauss-Newton step, which the author measured to be up to 5% off there, and the terms in `w·a″` and `w·b″` went in. The body says that finite differences could be read at 152 of 229 poses, and that at the rest the check is against the same second-order formula, which proves nothing. Look at those: the shallowest poses that `meet` answers, at a gap up to the band's zero, by a means that is not that formula (a finer difference on the closest pair solved by hand in higher precision will do). Is the divisor held off zero at every path that gives a `Root::Crossing`, and not only for a polished pair?
3. **The contact's equations are the right ones, and their divisor is held off zero** by what the module doc names, for each of: line and circle, line and ellipse, two circles (outside and inside each other, radii close to equal), two ellipses, and a touch found beside a crossing. Check signs with each curve reversed, and with the two swapped.
4. **`Root` is said right at each of its sites.** `Crossing` is claimed for: a polish's candidate, two lines, a harmonic's roots with nothing found beside them, a subdivision's certified roots, and a double root of a height over the other's *plane*. Look for one that can be a touch of the two curves within the band. For a harmonic's two roots about a near touch, "its extremes were read either side of zero" may leave a sine as small as the band's.
5. **An unread candidate is selected well.** `angle_past_turning` uses the curvature near the pair and the band's escalation. Try a spline whose curvature jumps just outside the window, and a pair right at the threshold at `Dual<Interval>`, where the selection straddles.
6. **A meeting that is an end of one span** takes the foot's tangent on the other. When that end is itself a *touch*, or stands off the other curve within the band, is it still right? And a meeting that `ring` drops: the one that is kept is whichever was offered first, so can a candidate with a poorer `Root`, or an `Own` whose places were read inside both spans, stand for a better one?
7. **A touch gives the tangent of the held touch** on every path, and never a parting rate, a huge number or a refusal: the poses of the first row's tables, at `Dual<f64>` and at `Dual<Interval>`.
8. **Where there is no tangent it is not real, and it stays so.** Follow one through `T::carried`, `Hit::On`, the split and the body's stored parameter: nothing turns it into a zero, and no decision, minimum or sort reads it. At `Dual<Interval>`, "the whole line" as well.
9. **Every arm that stores a parameter from `meet` is served**, and the PR body lists them all. Search for readers of `Meeting` and of `BoundaryCrossing`; the rows run the three arms that the unit names, and read the parameter off the body.
10. **`stored_at` and `stored_beside` still have a reader**, and what they do for it is not done twice now. If they agree with `meet`'s tangent on that arm, the PR should say why both stay.
11. **The rows can go red**, each under the mutant that it names. Swap the contact for the crossing, drop the selection, take the tangent from the wrong curve.
12. **Docs say what the code does**: `tangent.rs`, `Meeting`, `Root`, `polish.rs`, the two rows. In the module doc, each decision that is said to hold a divisor off zero exists under that name and is asked on that path.
13. **What the author's runs say.** Sample them: `geom`, `geom-brep` and `topo` fast sets, `sweep`'s new file, and the parity rows with a Boolean in them (`the_lanes_record_alike_at_the_nominal_interval`: `boss_union`, `crossing_slots`, `die_pips`, `plate_param`, `kiss_carry`, with `RUST_MIN_STACK=8388608`, never `cut_cylinder`).

## Out of scope

Whether DL5.2's door should refuse a tangent with no bound (`work/scalar/a-crossings-door-refuses-an-unbounded-tangent-and-a-derivative-is-said-never-to-refuse.md`), and the tangents that come from elsewhere than `meet`. Report a defect there as a NOTE.

## Running things

- Do not wait for hosted jobs. The PR's own runs are on earlier heads for `sweep` and the topo mutants, by its body: claim 13 matters.
- The slow sets hold long tests: the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests take 28 to 53 minutes each, and `every_poked_crowns_crossing_faces_are_never_read_embedded` over an hour. Leave them out.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
