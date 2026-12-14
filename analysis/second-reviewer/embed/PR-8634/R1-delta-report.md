# Delta review: PR 8634 `embed/contact-depth`, the fix pass at `1a793f283f` (fix diff `39f4dd1b99..1a793f283f`)

**Verdict: NOT-MERGEABLE-AS-IS**, on one demonstrated MAJOR the fix pass introduced (D1), small to fix. Everything else I checked holds: with D1 fixed this is APPROVE-WITH-FIXES.

Probe branch: a new `embed/contact-depth-review-a95759-delta` @ `1cdf…` (tip of that branch; no PR), beside the first one. Mutants are run-time switches (`CD_MUTANT`; unset, the readings are the head's); probes are in `crates/topo/src/injective/review_probe_delta.rs` and one print in the crescent rows' union reader. Line numbers are the head's.

## MAJOR

**D1 — DEMONSTRATED, code (new in the fix pass). A spline corner on the chart's own boundary refuses at once, radius unbounded, on a valid exactly tangent contact.**
- Cause: `corner_depth` builds a point `Presented` with `x: (x, x)`, `y: (y, y)` (`injective.rs:1920-1928`) and reads `cornered` and `corner_within` on it. Both go through `jet()` → `jet_on` → `hair(t, within)` (`:1351-1365`, `:3376-3384`), and `within` is then the point's own range, with no extent, so `hair` widens both ways, `(a − w, a + w)`. Where the corner sits on the knot domain's edge that box leaves the domain, `NurbsSurface::rect_jet` returns `None` ("one past the knot domain"), `rect_jet` substitutes the whole space, `cornered` at the point holds zero, and the point read fails: `Depth::Refuse(∞)`.
- Probe `review_a_spline_corner_at_the_charts_own_corner` (red on the head): the bowl `z = (Δu² + Δv²)/2` against `z = 0`, tangent at its corner, curvature ½ at the point, rate 0, read through `end_parted` at h = 2e-1, 2e-2, 2e-3, 2e-4:

  | the corner at | point κ read | point jet | head |
  |---|---|---|---|
  | chart interior (½, ½) | [0.5, 0.5] | exact | `Split`, then `Within` ×3 |
  | the chart's corner (0, 0) | [0, 0.5] | (−∞, ∞) | `Refuse(inf)` ×4 |
  | the chart's corner (1, 1) | [0, 0.5] | (−∞, ∞) | `Refuse(inf)` ×4 |

  The cell's own κ is one sign from h = 2e-2 down in all three (e.g. [0.47, 0.52] at 2e-3), so the frozen head read these `Within` and the base's sagitta criterion certifies them. By reading, one coordinate on the boundary is enough (either flat axis leaves the domain).
- A face's corner on its patch's boundary is the ordinary case for a spline face. As with the first round's M1, I have no built body that reaches it: no population body has an `End` vertex presented as a corner on a spline chart, and all 40 body rows I ran are green.
- The side's point read is not affected: there `within` is the cell's range, `hair` goes inward, and a `None` splits.

## MINOR

- **d1 — DEMONSTRATED, test gap.** Mutant `k3` (the corner's at-once refusal read off the cell's `L` and `S`, not the point's) survives all 721 topo rows. It refuses a valid corner whose point passes but whose cell is still wide. The row that should catch it is a corner with a small non-zero rate whose point is within and whose first cell is not: `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth` has only β = 0 and β = 1e-2.
- **d2 — DEMONSTRATED, doc/claim.** `CONTACT_PIECES`'s doc (`:1730-1739`) and the body say that at 1 "one row moves". Three move (`p1`): the posed torus, and `tied_rows::a_plane_leaving_a_seam_ruling_is_parted_by_the_cylinders_carrier` and `tied_rows::a_side_along_a_seam_and_a_crease_is_not_read_at_second_order` (each at its control, `Within → Split`). The same three moved on the frozen head; my first report said three, and the body's "on the frozen head no row moved, which both reviews measured" misquotes it. All three are narrowings, so the count still decides no verdict.
- **d3 — BY-INSPECTION, fixed in part (item 11).** `injective::Facts`'s run fields are gone, but tier 3 still computes and keeps every face's edge runs and fan vertex runs for every validated body (`rest_facts.rs:170-171`, `:253`, `:590-593`; `validate.rs:8649`, `:8720`). Their only readers on the head are two test meters (`edge_runs_beside_their_reference`, `…_stations`). `keep_fan_runs`'s doc still says a vertex without a run "reads no extent and is not certified" (`rest_facts.rs:250-252`), which is no longer true of anything.

## NOTE

- **e1.** The held refusal (item 5) cannot hold anything: `tied_apart` reads a tie only under `vertex_alone` (no shared edge near, `:2036`), and the notch, the cusp, the seam and the vertex-alone planes each need a shared edge near. I could not break it, and I agree `e1` is equivalent. The corollary is that `notch_apart` can never return `Refuse` (it runs only with one edge near), so its `held` arm (`:17762`) and `first_order`'s `held.or` (`:17596`) are unreachable.
- **e2.** The finite-radius sentence ("could cross beside it deeper than ε") is also printed when a tie's bend is decided against tier 3's parting, where the depth was never the failing reading (the `s1` case prints radius 1.0 so).
- **e3.** My base count is 721 topo rows green for the same five module filters under `--profile ci`; the body says 754. I did not chase the difference.
- **e4.** The census moved 374/149 → 368/143 and is green, but by the fix diff most of the reads that left were folded into helpers (`least_curvature` 4 → 2, three speed guards → `positive`, the tie's and lens's `.lo()` into `least_curvature`); only `Psi::lipschitz`'s two left with a reader. The body's sentence credits "the removed readers".

## Claim 1: first report and fix items

| finding | state | basis |
|---|---|---|
| M1 spline point read (item 1) | fixed on a side; **new defect at a corner (D1)** | ran: `on_a_spline_chart_…` green, `j1` red on 3 rows, `h1` (mine: hair's box misses the point) red on it |
| m3 corner point first (item 2) | fixed, with D1 and d1 | ran: the corner row green, `k2` red on it, `k3` survives |
| m1 `opening`'s guard (item 6) | fixed | ran: `o1` 13 red, `o2` (mine: the fold dropped) 7 red, both on the bridged row |
| m2 slope's enclosure (item 7) | fixed | ran: `q1` red on 2 rows |
| m4 cusp's two points (item 8) | doc fixed; no curved row: not taken, reason holds | read |
| m5 sign change along a contact | fixed (row added; its control now splits, filed P3) | ran |
| n1 a `None` at the point | fixed (splits) | read |
| n2 half-width rounding | fixed (`iv(t) − [m, m]`) | read |
| n3 curve zero splits | stated as a deviation | read |
| n4 radius from the largest | not taken, reason holds | — |
| n5 `say()` and shell | fixed, e2 aside | read |
| style: sign, radius, speed spellings | fixed in part (below) | read |
| style: test-only lever readings | fixed; d3 one layer up | read, grepped base and main |
| style: `Cell` out-parameter, dead `_arm`, `EndRead::Deep` arm | fixed | read, grepped |
| style: `CONTACT_PIECES` unmeasured | doc added, wrong count (d2) | ran |
| brick row by `Debug` strings (item 10) | fixed | ran, and red under `s1` as stated |
| held refusal (item 5) | built, inert (e1) | read |

## The other claims

2. **(a) Held except D1.** `hair`'s box holds the point and has extent at 0, ±1, ±1e-300, 1e300 and at a range's ends (`review_hair_holds_the_point`); with a `within` that has extent it stays inside, and the enclosure narrows with the piece (`j1`, the author's width row). It leaves `within` only where `within` has no extent or is narrower than `few_ulps`. **(b) Held; no crossing built.** I read the bridge line by line: slice shift ≤ η·L and depth ≥ σ·L per line, the bridge point `s*` in both ranges, the place difference ≥ excess·|z| − depth. Nothing in it needs a length, and the guard only narrowed. The witness row is red under `o1` and under `o2`. I ran no random search of my own.
3. **(a)** `G` is read on the cell's presentation, so its hair box goes inward and holds the corner; the point's `L` and `S` are where D1 lives. Otherwise the lower-bound argument holds, and the separator swap still runs after a corner's refusal. **(b)** Not breakable (e1). **(c)** Not on anything I ran: the twisted loft, the kiss, all of `wedge_end_doors`, the tie rows, the lens, the brick and `two_cones…` are green (40/40).
4. **Held.** Anchor at the point, slope over the piece, offset outward-rounded, speed through `positive`; every term is interval arithmetic. The count is a cost only (d2 on its doc).
5. **Held.** `spanned`/`RimPieces` fed only `injective::Facts::of`'s run fields on the base and on main, which no production reading took after no-run-gate; the removed rows pinned only that machinery. See d3 and e4.
6. **Reproduced.** With one print in `united_at_the_run`, the filing's command passes both rows and reads 24 unions built: 16 `Crosses` (distance 0 on (3v1, 13v1) and (8v1, 9v3)), 8 `Budget(Pairs)`. The rows and `topo::union` are untouched by this unit and pin `Built` on the base, so the answer is main's; I did not build main. A `SOUND` body from `topo::union` whose boundary meets itself is a live wrong answer by `work/README.md`: P0 is right.
7. **True of the head**, d2 and e2 aside: the three twins, the brick row (and `s1`), the must-refuse filing's tie bound (its cited lines `tied_vertex.rs:106-114`, `:350-355` say what it says), the cusp's "Two points, not one", the closed no-depth row, and both new P3 filings' bands.
8. Table below.
9. **Green here**: `cargo fmt --all --check`; `work.py lint`; `GATE_BASE=72682e4ba2 scripts/run-gates.sh`; clippy as specified; the doc gate; the census 5/5 at 368/143. `payload-rung-sweep --check`: red on `StrangerPart` alone. **Not run**: the fast-set bars and `check-slow-set-names` (each needs the whole four-crate test build), 1e-6 and 1e-12, the tour, hosted CI.

## Mutants (721 topo rows, base green)

| id | definition | red |
|---|---|---|
| m1 | depth dropped in `within_beside` | 14 |
| j1 | a flat box on a spline reads the rectangle's jet | 3 (the author's three) |
| k2 | corner's point read removed | 1 |
| q1 | slope at the piece's middle | 2 |
| m6 | point not read first, end and tie | 8 |
| o1 | same-side opening always true | 13, with the bridged row |
| p1 | `CONTACT_PIECES` = 1 | 3 (d2) |
| s1 | tie's bend against the parting | brick row red (only that row run) |
| h1 (mine, claim 2) | `hair`'s box beside the point, not on it | 1: `on_a_spline_chart_the_contacts_point_is_read_at_the_point` |
| o2 (mine, claim 2) | the bridge's fold dropped from the excess | 7, with the bridged row |
| k3 (mine, claim 3) | corner refusal from the cell's `L`, `S` | **survives** (d1) |

## Style

Exercised: Q1, Q2, Q4, Q5, Q7 on the fix diff and the four emphasis points. Q8 not done; I read every function the fix pass rewrote and the rows named above, not the removed 2,000 lines of rows one by one.

- `injective.rs:2288-2293, 14037` — `one_sign` is not every site: `opening` and `lens_parts` still spell `definite_as(site, Margin::sign_of(x), Band::enclosure_sign())` in full, two of the readings beside a tangent contact. `sure`.
- `injective.rs:1973-1979` — `within_beside` calls `curves_off(kappa)` and then `least_curvature(kappa)`, which decides the same sign again through the funnel; the tie and the lens decide it a third time before calling it. One reading, logged up to three times. `sure`.
- `injective.rs:1920-1928` — A degenerate `Presented` built to reuse `cornered` is the shape that produced D1: a helper written for rectangles handed a point. I would have expected `cornered` to take the box, as `curving_on` does. `likely`.
- `injective.rs:17490-17610, 17729-17800` — The held refusal is legible at `first_order`, but it is plumbing for a case the code cannot reach (e1), justified at length in the body. `Depth` now travels through `pairs_read`, `pieces_parted` and `notch_apart` to carry it. `sure`.
- `injective.rs:1351, 2694` — `hair` beside `few_ulps`: one home for the width, yes; but `few_ulps`'s doc calls every grant of it "an ε concession" listed in the module docs, and `hair` is an enclosure widening, not a concession. Two meanings on one helper. `unsure`.
- `injective.rs:1591-1622` — Still three enums for one ladder (`EndRead`, `EndExit`, `Depth`), now with `EndExit::Tangent(f64)` mirroring `EndRead::Deep(f64)`. `likely`.
- Rows asserting less than their names: `…_long_reach_is_read_by_its_bridge` now asserts both faces read, the opposite of the row it replaced, on the same fixture; that is the intended change, but its neighbour that must not read is the bridged row, in another module. `unsure`.
- Fix-mints-its-own-defect: item 1 closed "the point read is the rectangle's" and item 2 opened "the point read is the whole space" (D1); item 11 closed dead production data in one struct and left it in the one above (d3). `sure`.

## Rubric

- **Idiom and structure: 3.** Four helpers did replace the spellings; the held-refusal plumbing and the degenerate `Presented` cut the other way.
- **Test quality: 4.** Every listed mutant reproduces and my two aimed at claim 2 are caught; the corner's point read has one survivor and no boundary fixture.
- **Doc and comment honesty: 4.** The deviations are stated plainly now; d2 and e4 are small and checkable.

## Executed, and read only

- **Executed**: topo rows, base and ten mutants; three probe rows; 40 sweep body rows and `two_cones…`; the brick row under `s1`; the crescent rows with the re-read; fmt, lint, run-gates, payload sweep, clippy, the doc gate, the census.
- **Read only**: the PR body, the fix diff's code, the filings, `tied_vertex.rs`'s cited lines. Not run: main, the base, the fast-set and slow-set scripts, the other ε rows, the tour.
- **Wall-clock**: about 45 min. Tokens: not reported by my harness.
