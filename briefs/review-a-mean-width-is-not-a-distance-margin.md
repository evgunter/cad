# Review brief: PR 10043, a profile runs the way its area says, and two arcs within ε of each other are an overlap

- **The PR:** 10043, branch `scalar/a-mean-width-is-not-a-distance-margin`, FROZEN HEAD `ca9bd9c3755dcdd737ad4e5f2e5ec58edc959cbd`. Main is merged in at `35139514a20`. Diff: `git diff 35139514a20...ca9bd9c3755`. The PR body is the author's account.
- **Unit row:** `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md` (P1). The row covers many sites. This PR is only the profile's: `profile`'s `loop_orientation` and the guard it needed. Every other site waits for a design question that is with Ev, so a site elsewhere that still reads a mean width is not a finding.
- **Implementer brief**, on `scalar/briefs`: `a-mean-width-is-not-a-distance-margin.md`. It was cut down after its census, as the row records. Its letter H was for all the sites; the profile's part is M.
- **Tier:** SINGLE, letter M, FULL.
- **Ratified text:** `docs/DESIGN.md` `[tolerance.margins]`, `[intrinsic.epsilon]`, and `[topology.census]` on what is a joint's own neighbourhood. `crates/geom-core/README.md`, "Float rounding".
- **Your rows** go on `scalar/review-profile-width`, pushed. Commits there carry no trailers. Your report names no model.

## Claims to falsify

Each is my belief about the head, not a finding.

1. **The rule behind `seg::run_together` is true.** On circles internally tangent to within ε, the gap grows only away from the nearest point, so between two places within ε on that side it stays within ε. Check the algebra, the quarter-turn claim (it leans on the identity margin being past Kε), and that the point "midway" is on the right side when the two places are far apart round the circle, or nearly coincide.
2. **"Why the ends are enough" misses no stretch.** Look for a pair of arcs that lie within ε of each other over a length well past Kε, that is no cusp at one shared corner, and that the pass still accepts.
3. **Nothing real is newly refused.** No pair of arcs that main validates, and that is really more than Kε apart wherever it does not share a corner, now refuses as `Overlap` or escalates. Try near-concentric arcs of very different radii, arcs of nearly a full turn, and a disc cut into two arcs.
4. **The climb keeps its evidence.** `Answering::Any` answers past an end in band. No pose exists where that hides an in-band reading that should have refused. The three arms (`Passes`, `Answers`, a refusal) are each right for `Boundary`, `None` and a poisoned reading.
5. **The sign may stand alone.** Every loop that reaches `loop_orientation` is one whose area's sign is certain at `f64`, up to the session box of 10³ m, at ε = 1e-9, 1e-12 and 1e-6. The author's own fuzz says so up to 10⁴ m. Attack the sum, and not the fuzz: a long thin loop of many corners, a loop with a full-turn arc, a very large radius with a tiny sweep (`θ − sin θ`), and a loop whose first vertex is the worst choice.
6. **`Interval` and a dual read the same rule.** At `Interval` an enclosure holding zero refuses as undecided. Say whether loops that main validates at `Interval` now refuse there, and how thin they are.
7. **What validates now is taken downstream.** Loops 10 to 15ε thin used to stop at validation. Take several through extrude, revolve and a Boolean. Each should build, or refuse with a typed limit that names something the author can act on. A panic, an invalid body or an `Ending::Defect` that main did not give is a finding, and so is a refusal that is much worse to read than the old one.
8. **Line and arc has no hole.** The body says so from a reading of when an arc's bow is decided, and from a search. Look for a line and an arc, or a chain of three segments, that stay within ε of each other and validate.
9. **`SliverLoop`'s new doc and message are true,** and its advice helps: draw it nearer the origin or smaller, or loosen the tolerance. The decision to keep it as a typed error and not `unreachable!` is right.
10. **What moved is what the body lists.** Name any answer that moved and is not listed. The three `Touch` to `Overlap` rows and the cusp row in `rejections.rs` are the behaviour we want, and no other row was loosened to pass.
11. **The rows can go red.** Seven mutants are listed. Find a change to `run_together`, `on_both`, `midway` or `loop_orientation` that stays green and should not.
12. **The README's two bullets** (`crates/profile/README.md`) say what the code does and change no ratified decision.

## Out of scope

The other sites of the row; the false refusals at ε = 1e-12, which are on main too (`work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`); how long a cusp may run within ε past its joint, which Ev ruled on #5354. Report a defect there as a NOTE.

## Running things

- Do not wait for hosted CI: the PR is a draft and its jobs are skipped.
- Two reds are main's own, and the body names them: `raw_door_census`, and the doc gate on `topo`'s `ray_walk.rs`.
- Build with `CARGO_INCREMENTAL=0`, one target directory, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
