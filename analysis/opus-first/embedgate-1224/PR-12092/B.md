
**Verdict: APPROVE-WITH-FIXES.** I could not falsify the soundness claim, and nothing main certified is lost. The fixes are test gaps and doc points; none blocks.

Everything "run" below was at ε 1e-9, 1e-6 and 1.37e-12 unless stated. Main's behaviour was run as a runtime switch on the one changed closure (the only non-test difference from the merge base), not as a separate build of the base.

## Findings

**NOTE 1. No overlap past ε was certified** (sure, run). `crates/topo/src/injective.rs:31198-31206`, read through `sign_on` at `27108`, `27154`, `27225`.
- `sign_on` is the only reader of a plane's `On`. `curving`, `tied_parted`, `lens_parts`, `plane_side` and the sphere through a circle never receive a banded list, so claim 5 is empty.
- A banded edge or vertex only ever passes through `side_on` over the whole side, or the corner's value. `Zero::Past`, `Zero::Curve` and `Zero::Through` ask `holds`, which is exact only, so a far or square conic reads a refusal or is never asked.
- Reader level: 3,000 random cases through `walls_parted`/`read_apart` (2 to 4 arcs, heights, tilts and side slips from {0, ±0.3, ±0.6, ±0.95, ±1.2} ε, boxes 0, 0.2, 0.6 ε, four azimuths), against my own oracle in space. 0 certified past ε; the largest certified overlap was 0.987 ε.
- Through `certify_pair`: 500 configurations × 3 cells of the turned sphere, each arc and each face's side on each arc moved independently. The cells were one across the vertex, one along a single arc (the "different planes for different cells" case), and one straddling the latitude. 0 violations; largest certified overlap 0.95 ε.
- Both probes are sensitive: with `one_spread` switched off they show 241 and 183 violations.

**NOTE 2. Nothing main certified is lost** (sure, run and by inspection). Main's `On` is a subset of the PR's, and every caller takes `any(parts)`; a new `Past` only enables leaning planes, which exist only for a line edge. In both probes there were 0 cases certified by main and not by the PR, against 874 and 325 gained.

**NOTE 3. Bodies** (sure, run; `f64` and `Interval`, both orders).
- Embedded under the PR at all three ε: bushings spun 0.3, 1.0 and 2.5; two sleeves; a sleeve in a bushing's socket.
- Main's behaviour refuses all five at `Interval`, spun first, at 1e-9 (`Uncertified`, `Departure`, 430 to 739 splits).
- The PR's bushing row is green at the three ε and red under main's behaviour at each.
- A cone frustum on its twin, solid and bored, does not build: `CurvedPierceUnsupported` at both scalars. No invalid body was made (see "not checked").

**MINOR 4. The band reading of each side is not what refuses overlaps; `one_spread` is** (sure, run). `31202-31206`, `29120`. Two mutants produced 0 violations in both probes: every conic listed by membership, and a conic listed by membership when its arc alone is within ε. They only certify more gaping pairs. So the PR's rows that go red under "listed by membership" pin refusals of pairs that gape past ε, not overlaps. The docs present the value reading as the guard. It becomes the only guard where `one_spread` answers `Unread` (next finding).

**MINOR 5. "Held to one ε past each other" has an unstated exception the PR widens** (likely, inspection). `29120-29133`; module docs `396-402`. A face whose zero is a `Form::Row` curve on the plane's own arc, against a face whose side is on a banded arc, now reads `Unread` and parts with ε conceded to each. On main that plane did not list the second arc. The concession is filed (`work/embedgate/a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face.md`, P1), but neither the PR body nor the new doc paragraph says it now applies on a conic's plane. I built no fixture for it.

**MINOR 6. No row pins a banded conic's ends** (sure, run). `banded_on`, `31455-31462`. With the banded arcs' ends moved to the membership list, all five reader rows pass at the three ε, both probes are unchanged, and all 777 `presentation_rows` pass at 1e-9. A collapsed side at such an end would then be zero with no value read. I found no body that reaches it.

**MINOR 7. Membership is no longer pinned through `certify_pair`** (sure, run). `62042-62050`. The rebuilt sphere row dropped "red if each lists every arc" and passes under that mutant; only the `read_apart` rows catch it.

**NOTE 8. The PR's mutants reproduce** (sure, run). Main's behaviour: five of five reader rows red. Every arc by membership: three (chain, side's own distance, tilted). Spread off: two (chain, side's own distance). My "only conics within 4 ε held" mutant is equivalent everywhere, as expected: a far conic was never read zero.

**NOTE 9. Over a box** (sure, run). Only refusals are added: 0 violations among 566 cases at 0.6 ε wide and the 0.2 ε ones. The valid family lost at 0.6 ε is pinned as a refusal at `62341` and has no tracker row (Style S3).

**NOTE 10. Tracker.** `work.py lint` passes. Both rows read true against the code.

## Ratings

- **Idiom and structure: 4.** A nine-line change, with one more reader of an existing mechanism; the shadowed names and second partition idiom are below.
- **Test quality: 4.** Every row goes red for what it says, at three ε, and the body row reproduces. Lower for findings 6 and 7 and a row that pins a false refusal.
- **Honesty of docs and comments: 4.** The PR body's table matches what I ran. Lower for finding 5 and "alike" (S1).

## Style

Most important first.

- **S1 (likely). `injective.rs:416-418`.** "Lines and conics are held to the band alike … a tighter rule for either is owed by the other" is a comment keeping two code sites in step by hand. They are not alike: a second line is offered only behind `line_alike` or `one_line` (`31313`, `31354`), a conic "whichever conic it is". Probably one of several such sentences in the module docs.
- **S2 (sure). `31202-31206` beside `31320-31322`.** A second copy of "partition into exact and other, `On::through`, `banded_on`", one over indices and one over references. The class has no single home; the parallel-lines arm at `31357-31361` is a third spelling.
- **S3 (likely).** Two disclosed narrowings with no `work/` file: the box of arcs moved together refused past about ε/2 (`62341`), and one bushing moved against the other over a box, uncovered because of `CurvedPierceUnsupported` (PR body).
- **S4 (likely). `31070-31073`.** The spline sibling was not swept: "two coplanar spline edges each get their own plane, a cell holding both read by neither" still stands, and a conic's plane does not band a spline in the same cell. I found no `work/` row for it.
- **S5 (sure). `31193`, `31202`.** `held` the closure is defined inside the initializer of `held` the vector, and `on` is shadowed likewise.
- **S6 (sure). `62175-62177`.** `tilted_wall`'s doc describes a circle at height `h` and an arc; the function has neither, and `wide` is undocumented there. It reads like `tilted_frame`'s or the rims' doc.
- **S7 (unsure). `62063`.** `lat` special-cases `off == 0.0` to return `LAT` exactly, so the unmoved case skips the code path the moved cases use.
- **S8 (unsure). `31455`.** `banded_on` overwrites `on.banded` instead of adding to it; a second call would silently drop the first.
- **S9 (unsure). `62376`.** The chain row's "red if a plane lists what is near an arc that it lists" (a transitive listing) is a mutant I did not run.
- **S10 (sure). `.config/nextest.toml:2585`.** Says 1.4 s; the PR body says 1.2 s. I measured 6.2 to 7.8 s at opt 0 on this box.

Questions exercised: Q1 (prose and data sweeps over the touched area), Q2, Q3 (per assertion, with seven mutants), Q4 (prose citing "a plane of its own" and "as one value" in topo, sweep tests, `work/`, README), Q5, Q6, Q7, Q8.

## Not checked

- Invalid bodies made from valid ones. Every slip was planted at fixture level, not in a finished body.
- A shaft in a bore with split rims, a sphere cut by two planes, and ellipses from a cylinder cut aslant.
- Three or four arcs through `certify_pair` (run only through `read_apart`).
- Ellipse edges at any level.
- The `Row`-curve concession of finding 5, and a collapsed side at a banded end, by fixture.
- The merge base as its own build.
- The fast and slow suites as wholes, clippy, and the doc gate.
- The mutants on the bodies at 1e-6 and 1.37e-12, beyond main's behaviour on the PR's own row.

