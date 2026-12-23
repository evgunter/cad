# Review of PR 10017 (`oneround/gathered-tie`)

Frozen head `fd55b6dd6796ab4f6f40aaa62a8bb328ce2bd63c`, diffed against its merge base `cb464f3b09`. The branch has since moved to `494bb8506e`, which was not read. The hosted gate on the frozen head was **cancelled**, so it is no evidence. The PR had no comments and no review threads.

## Verdict: APPROVE-WITH-FIXES

For planar corners the charge is right: about 279,000 decided classes in my sweeps and the unit's own, none wrong, no flip. One MAJOR: where the edge or the partner's face is curved, the halved charge makes `cone_classes` decide a false side that main read right or refused. It is demonstrated at `cone_classes`. No whole Boolean I tried reaches it, and main has the same wrong side once the rise is one distance larger, or when the vertices coincide.

## Findings

### MAJOR 1. A curved edge or a curved partner face now decides the wrong side in a window one distance wide. DEMONSTRATED (measured wrong value)

`boolean/vtxfac.rs`, `cone_classes`, through `Cone::given_reading` and `bound_side::read`. Confidence: sure of the values, likely that no whole Boolean reaches them.

A sector's datum takes no curvature charge (`BoolSector::datum`, `NO_CURVATURE`), so a first-order side stands however the edge or face bends. Twice the tie hid part of this. A rise `r` with `K·zero + g ≤ r < K·zero + 2g` was the slack's tie, and descended to second order or refused. It is now a decided first-order side. `K = 10`, ε 1e-9, vertices `g = 0.9·zero` apart, `r = K·zero + g·k/4` for `k = 0..13`:

```
chord 1 m long, 10 zeros under the tangent plane of a convex ball of radius 1 m (truth: Out, by about 0.5 m)
  base  g 0.9z: Out Out Out Out Out Out Out Out In In In In In In
  head  g 0.9z: Out Out Out Out In  In  In  In  In In In In In In     <- k = 4..7 flip, right to wrong
  both  g 0   : In at every step
hollow ball, chord above (truth: In): the mirror image, In -> Out at k = 4..7
arc of radius 1 m on a PLANE face, tangent rising, bending under (truth: In, far end 45 mm inside)
  old   g 0.9z: ref ref ref ref ref ref ref ref Out Out Out Out Out Out
  head  g 0.9z: ref ref ref ref Out Out Out Out Out Out Out Out Out Out     <- k = 4..7 refused, now wrong
```

The ball rows ran on a real build of the base and repeat at ε 1e-6, and at 1 mm size. The arc's "old" is the old charge emulated in the head (twice the tie at `reading` and `given_reading`). On the ball rows that emulation gives the base's output exactly.

This contradicts the body's "No verdict flipped", "What it newly refuses … decided it, rightly" as the whole of what moves, and `Reading::apart`'s "is the sign where both run". The random corners behind those sentences are all planar with straight edges. The sentence holds of a ray, and the class is published for an edge.

**Reach, honestly.** I put a pyramid with such an edge on a quarter cylinder's corner: radius 1 m, 0.1 m, 30 mm, 10 mm and 1 mm, both `g`, all four ops. Every run refuses `CurvedPierceUnsupported`, before the class matters, on the old charge and the new. An arc against a plane meets it again at `2Rr/L ≥ r > K·zero` along, so its edge should be split or refused first (by argument, not run). The underlying defect is main's, on `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`. This unit widens its window by `g`, and nothing in the body or that row says so.

A row for it, for `vtxfac::tests` (its `corner_about` fixture). I ran it as printed on both trees: it fails at the head (`left: Some([(.., In)])`) and passes on the base.

```rust
#[test]
fn an_edge_a_curved_partner_bends_away_from_is_not_read_by_its_tangent() {
    use super::super::sectors::BoundSupport;
    let band = Band::linear_at(Tol::witness(), 1e-9).unwrap();
    let (zero, g) = (band.zero(), 0.9 * band.zero());
    let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
    let o = Point3::new(0.0, 0.0, 0.0);
    let mut corner = corner_about(1.0, 10);
    let n = corner[0].tangent().vec();
    corner[0].bend = crate::bound_side::FaceBend::ball(n, 1.0);
    let mid = corner[0].middle().normalize();
    let d = mid - n * (band.escalate() + 1.5 * g);
    let lever = geom_core::test_support::fixture_lever(1.0);
    let own = [BoolSector {
        carried: None,
        he: HalfEdgeKey::from(key(1)),
        start: Vec3::new(0.0, 0.0, -1.0),
        end: d.normalize(),
        start_reach: BoundSupport::straight_bisector(lever),
        end_reach: BoundSupport::Chord { base: o, far: o + d },
        face: crate::entity::FaceKey::from(key(901)),
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        )),
        arm: lever,
        bend: crate::bound_side::FaceBend::Plane,
    }];
    let partner = Partner { vertex: VertexKey::from(key(2)), at: o + mid * g, sectors: corner };
    let got = cone_classes(o, &own, &[own[0].he], (Operand::B, &[partner]), None, band).unwrap();
    assert_ne!(got.ok(), Some(vec![(own[0].he, In)]), "its far end is half a metre outside: {zero:e}");
}
```

### MINOR 1. The common line's slot is unguarded in two of its three arms

`boolean/recl.rs`, `common_line` and `recl_edges`. Confidence: sure. Two mutants survive all 328 unit rows of `link::`, `vtxfac::`, `recl::`, `offer_rows`, `cone_fuzz`, `bound_side::` and `sectors::`:
- B's edge as the line, given slot 0 instead of 1;
- the fallback's `line_of` flipped in `recl_edges`.

The body lists "common line moved from the wrong vertex" as caught. That holds only of the arm where the line is A's edge. The code reads right in all three. I tried the one row with its operands swapped, and it does not serve: A's membership is read first and refuses `CornerBound` at both lengths. I did not run these mutants on the integration binary.

### MINOR 2. At an enclosure, one point is not charged nothing

`link.rs`, `Cone::given_reading` and `Picture::{side, slack_from}` for `Dir`; `Leaves::same`. Confidence: sure. `Leaves::same` rests on structure, but the plane-side charge is `(apex - p).norm()` by value. With the point known to a box of half-width 1e-6, at `Interval`:

```
a whole plane's given slack, "read over nothing"         up to 3.46e-6
a face's own ray against its own plane                   up to 6.93e-6
rays of two faces of ONE partner vertex, apart           up to 6.93e-6   (a ray against itself: 0)
```

So C3's "charged nothing" and `given_reading`'s "is read over nothing" are true at `f64` only. `Leaves`' index is also a **face corner's** (`gathered` enumerates fans), not a vertex's, so two faces of one vertex are "two points". It only over-charges, and by no more than twice the tie did, so nothing is unsound. The docs state the opposite.

### MINOR 3. The K-REPORT addendum names a K that does not exist and misses two effects

`docs/K-REPORT.md`, LEVER addendum. Confidence: sure. It lists `link_apex`. No such name is in the code: the clearance is `link_arc` and `link_arc_reach`. It omits the common line's shorter reach (`Dir::moved`). It also does not say that an exact extent, once widened, is no longer `Exact`, so `settle_at_sides` samples it twice, even where the two points coincide.

### NOTES

1. `Reading::by_apexes`: in a release build a missed `over` decides over a slack of zero, silently. I found no such path today. Sure.
2. `Dir::moved` at coincident vertices keeps the bounds but turns `Exact` into `Between` and drops `far`. "Bit for bit" is therefore a claim about `gathered` alone, which is what its row tests. Sure.
3. The widening in `Picture::carried` has no production caller that can feel it: `winds` is called only from `rest`, whose rays all leave the cone's point. Its mutant is caught by one row, `cone_fuzz::the_consumers_paths_never_contradict_the_exact_oracle`, so the path is tested and not used. Likely.
4. `ahead` charged nothing and `side_along` charged nothing each survive all 328 rows. The second is read by `closes` alone, a debug assertion here. The first is a live decision with no row. Sure.
5. `recl::charge_clears` takes the same `rd`. By the mechanism of MAJOR 1 it may refuse `CurvedSectorSideUnsupported` in the same window, where the first order used to tie. Read only. Unsure.
6. `offer_rows::every_withdrawn_tolerance_stays_withdrawn` fails at ε 1e-6 and 1e-12 at the head, and at 1e-6 on the base too. It is main's. Sure.

## Claims

| Claim | Reading |
|---|---|
| C1 | **Falsified** for curved edges and faces (MAJOR 1, executed). Stands for planar corners (executed): needle to wide corners, one and two partners, K 1.4 and 10: 207,900 decided, 0 wrong, 0 flips; the unit's own two-partner sweep at 60 times: 70,916 decided, 0 wrong, and 1,074 wrong at half the charge |
| C2 | Stands. Every decision goes through a `Picture` door that adds the distance once (read); no assertion fired in any run (executed). Release has no guard (NOTE 1). A departed sheet's side is still read on the band alone, as before |
| C3 | Stands at `f64`: cone point, datum and probe all stand at `points[1 - slot]` in both orders and with a fallback line (read), and its row passes (executed). `K > 1` keeps a first-order sign even if the vertex is a zero off the face. Not nothing at `Interval` (MINOR 2) |
| C4 | Stands (executed on the needle sweep, spreads down to 1e-4, probes near the arc's ends). The argument is sound: what moves is `q`'s side of each piece, and each is certified over its distance |
| C5 | Stands at `f64`: zero distance, same answers (executed). At `Interval` one vertex has several names and is over-charged (MINOR 2). Duals are projected first (read) |
| C6 | `placed_at` is the same arithmetic in the same order, clamp and `NaN` included (read). `line_of` is right in all arms (read), and unguarded in two (MINOR 1). The readings left are the two on the filed held-face row |
| C7 | No drawable body found that newly refuses. My planar sweep found none newly refused. For one partner it follows: `s(l-g) - g ≥ sl - 2g` |
| C8 | Stands (read only). The body claims no more than it ran. I did not repeat the call-by-call comparison. It says nothing of curved windows, which no suite body reaches |
| C9 | Mostly stands: of 15 mutants 10 are caught, `same` always false (21 rows) and always true (7) among them. The five survivors are in MINOR 1, NOTE 4 and below |
| C10 | See Style 1 |
| C11 | Stale sentences (Style 4). The two filed rows and the dated ones read true and are in the right place, but MAJOR 1's row should be dated too |

The fifth survivor: `cone_classes` handing every sector sector 0's distance survives all 328 rows. It is a real defect that no row can see: no row there ties a cone of two partners at different distances through `cone_classes`, which the body says no suite body does either.

## Spec deviations

- Reported in the body: `widened` rather than `placed_at`; what "at most twice the tie" bounds; the held face; the Zero rules not merged; the row replaced.
- SILENT: the wrong-side window on curved edges and faces (MAJOR 1); the doubled samples (MINOR 3).

## Style

Questions exercised: Q1 to Q8.

1. **`Reading` carries a state it must not be decided in** (Q7; `link.rs`, `Reading::{by_apexes, over}`, `settle_reported`). This matters most. The flag is set by one constructor, cleared by one method and guarded by a `debug_assert!`. A separate type for a cone's reading, which only `over(gap)` turns into a `Reading`, would make deciding on it a compile error. The generic `Picture<T>` signatures take `Reading` for both pictures, which is probably why it was not done. Likely.
2. **One distance has two homes** (Q1; `Leaves::apart` by structure, `s.apex - p` by value in `side`, `slack_from` and `given_reading`). MINOR 2 is what the split costs. `Sector::apex` and its rays' `Leaves` hold the same offset, kept in step only by `gathered`. Sure.
3. **`Cone::reading` ignores `self`** (Q7; `link.rs`). It is now `by_apexes(band)`. The receiver suggests a dependence on the cone that has gone. Sure.
4. **Stale prose** (Q4). `docs/predicate-dimension-audit.md:892` still says the arc is clear "over the band and the tie's slack". `link.rs:1324` and `boolean/mod.rs:918` say "the tie's slack". `boolean/cone_fuzz.rs:3363` says a sheet's side is read "on the cone's reading", which is now `given_reading`. `vtxfac.rs:321` says "on its line cone's reading", also `given_reading` now. Sure.
5. **`Leaves::Corner`'s doc says "the cone's corner of this index"** (Q5), and a reader takes a corner for a vertex. It is one face's corner. Sure.
6. **`Dir::drawn` returns `None` for a crossing's child** (Q2; `Leaves::between`). "No reader draws from a crossing" is held by a comment, and the failure is a refusal with an unrelated reason (`Unplaced`). Likely.
7. **`debug_assert_ne!(self.closes(rd), …)` is written twice**, in `reads_tied` and `reads_tied_departed` (Q1). It was moved here, not made here. Sure.
8. **`impl<T: Real> Dir<T> {}`** is an empty block (`dir.rs:371`), and `Fan` has another (`link.rs:1256`). Both predate the unit. Sure.
9. **Reflowed doc lines run past the file's width** (`bound_side.rs` on `read`, `vtxfac.rs` on `cone_classes`, `link.rs:52`). Sure.
10. **The rows' doubled gaps** (`bound_side.rs`, `tied_reading`): the helper builds a whole cone to reach `Reading::apart(band, gap)`. The slack each row was written for is unchanged, so they still test it. Sure.
11. **The threshold row's doc argues more than it asserts** (Q2; `a_point_between_two_partners_refuses_…`). The formula for the refused window is in no assertion. Unsure.

## Rubric

- Idiom and structure: **4**. One widening shared by both callers, and the distance formed where operands meet; the flag on `Reading` is the weak point.
- Test quality: **4**. Rows run against real points and go red at half the charge; no curved pose, and two unguarded slots.
- Doc and comment honesty: **3**. Careful about its limits, but "no verdict flipped" is claimed from planar draws only, and a K name is invented.

## Executed and read

Executed, each build confirmed by its `Compiling topo` line, base and head in their own worktrees and targets:
- topo's fast set at the default ε: 5,724 run, 5,724 pass, 672 skipped (119 s).
- `link::apart_rows` at ε 1e-9, 1e-6, 1e-12: 11 pass at each. The unit's modules at 1e-6 and 1e-12: 118 pass at each.
- 328 unit rows of the touched modules at the default ε, unmutated: all pass.
- 15 mutants of my own, behind a run-time switch: each over 119 rows, and the six that survived again over the 328, where one more was caught. None was run on the integration binary.
- Four probes: curved partner (head, base and emulation), arc edge, needle corners (400,000 draws a cell, slivers skipped, 4 cells), interval names.
- The pyramid-on-cylinder Boolean: head and emulated old at 5 radii; base at the four smaller. 32 operations a radius, all `CurvedPierceUnsupported`.
- `work.py lint`: clean.

Read only: C6's arithmetic, C8's counts, the release path, the tracker rows, `rest`, the 1e-12 coverage of `sweep` and `editor-core`. Not run: `geom-brep`, `sweep` and `editor-core` suites, the slow set, clippy, rustdoc.
