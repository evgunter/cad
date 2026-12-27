# Review of PR 11845 at 4b4bbe78879

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The feet are a route, and no reader rests on one. But the search also reads whether the wall closes on itself, and those readings leave too. F100, the README and the body say only feet do. At one door, that lets a box record exactly as a member whose image lies on the other side of the seam.

Probes are on `review/a-wall-images-feet` (32f45575c45): the drawn family in `crates/geom-brep/tests/review_11845_family.rs`, the rest in `probe/review-11845/`.

## MINOR

**M1. What F100 drops is not only feet. DEMONSTRATED, sure.**
- The search also decides `ChartClosure::UClosed` / `VClosed` (`carrier_image.rs`: `across_seam` and `laps`, through `spline_net_closes`). `settle` drops those readings, open ones included.
- Over the 332 certified `f64` records of my family, main holds these readings and the head does not:
  - 92,894 `WallFoot::Image` Zero, 2,040 Negative and 868 Positive;
  - 624 `UClosed` Zero, 236 `VClosed` Positive, 4 `UClosed` Positive;
  - 8 open `UClosed`.
- The closed tracker row had already measured 14 `VClosed` beside the feet.
- F100 argues "no reader takes a foot's reading for anything else". Nobody argues it for a closure, and the README's next bullet but one says that a gap in the band "is to escalate".
- Fix: either F100 names the closure readings and argues them, or they stay on the record.

**M2. A box and a member record alike with their images a whole lap apart (claim 3). DEMONSTRATED at the door, sure. Harm past the door not shown.**
- Pose: a closed quadratic tube whose two sides part at the top by `g`, and its edge the ruling along the seam. Door: `FittedLane::general_image` at `Interval`.
- `g = 1.2e-9 ± 9e-10` and `1.8e-9 ± 3e-10` are two of the boxes. Box and member both certify, their records are equal, and the images are 1.0 apart in `u` (one on `u = 0`, one on `u = 1`). 10 box-member pairs do this.
- On main none of the 10 is alike, and each box holds an open reading (1, or 57 at `g = 3e-9 ± 9e-10`).
- What I think catches it later, by reading only: topo's lift and tier 3 both ask `ChartPeriods::of`, which reads the closure again, and `Period::decide` records other signs for a gap of a whole lap. I ran nothing in topo.
- So this door no longer guards it, and F100 should say who does.

**M3. The tube-only pass is settled in two opposite ways. BY-INSPECTION, sure.**
- `Ends::finish` (`ssi/ends.rs`) calls `images.settle(.. branch_limbs(.., limbs))` for `Limbs::Tube` too. There `branch_limbs` answers `Ok(None)`, "which certifies nothing" by its own doc, so the feet are dropped on limb 3 alone.
- `trace_plane_nurbs_within` calls `uncertified()` for the same pass. The body's table and F100's last sentence promise that.
- It is `f64` only, and limbs 1 and 2 have just refused that carrier. No unit test in `ssi::` reaches it: I logged every settle over its 388 tests.
- Fix: `uncertified()` there when `limbs` is `Tube`.

**M4. "No real pose has both" is false (claim 4). DEMONSTRATED, sure.**
- An open foot beside a certificate that holds: the same tube with `g = 0`, its top turned by `0.3 ± 1e-5`, the edge over arcs 2 and 3 at the wall's foot, 9.9e-10 off. Main holds one open `WallFoot::Image`, and both doors certify.
- All three members certify, with images within 2.2e-16 of the box's. So dropping it is right there.
- The 8 open closures of M1 are at single `f64` walls, also beside certificates that hold.
- Fix the body. The row `an_open_foot_goes_with_its_images_certificate` could use this pose in place of its made-up certificate.

**M5. The rows guard one door of five (claim 8). DEMONSTRATED for `image_record_rows`, sure.**

| mutant | red of 5 |
|---|---|
| `feet-kept-on-a-certificate` | 3 |
| `feet-dropped-on-a-refusal` | 2 |
| mine: a refusal's feet behind its certificate | 1 |
| mine: `general_image` calls `uncertified` | 2 |
| mine: both doors of `edge_nurbs.rs` do | **0** |
| mine: `ssi/ends.rs` does | **0** |
| mine: `ssi.rs` does | **0** |

The `edge_nurbs.rs` mutant also passes all 96 tests of `edge_nurbs::`, `locus_certificate::` and `carrier_image_rows`. One box row through `plane_nurbs_incidence` and one through `spline_door` would close the two that run over a box.

## NOTE

**N1. A decision still hangs on the image's net (claim 2). DEMONSTRATED, sure. Main does the same.**
- `chart_escape` (`ssi/certify.rs`) asks whether a channel closes only where an enclosure of the image leaves the rectangle. For an edge on the wall's `v = 1` side, the box asks and the member does not.
- So the mint still parts at `±1e-14`: `VClosed` Positive is on the box's record alone, 2 or 3 times. This is on flat, bent and closed walls, with the top's width moving. Two closed-seam boxes part the same way on `UClosed` and `ChartPlacement`.
- The body's "each is a decision of its own, on the record in both lanes" does not hold here. It errs on the safe side. It wants a tracker row, since the row's "Done when" is not met for these edges.

**N2.** `spline_trim::bezier_pieces` cuts at the image's own knots, so a box's image may give another number of pieces. By inspection, unsure whether that reaches a record.

**N3.** The out-of-memory row reaches further than it says. At `Sym<Interval>`, a quadratic wall at `±1e-13` with the edge 1.01e-9 off passes 5 GB, on main as on the head. The row's table shows no trouble up to `±1e-12`.

**N4.** `Sealed` drops the `k_stats` channels, and not the symbolic per-decision logs. `projected.rs` wraps one such run in `sym::aside`, and F100 does not say. Unsure that it matters.

## The claims

1. **Holds** for every door with `Limbs::All`, for incidence and for the mint: each bounds `|S(P(t)) - C(t)|` over the whole span, whatever placed the image. The exception is M3.
2. **Fails** in the safe direction: N1.
3. **Fails at the door**: M2. I did not draw folded walls. By reading, two images that both certify are within twice the zero of each other in space.
4. **Fails as stated**: M4. In the poses found, dropping is sound for the image.
5. **Holds** by reading: a refused try's feet stand as on main, it is `f64` only, and `Proposed`'s sentence is true of it. M3 is the exception.
6. **Holds, demonstrated.** All 280 refused `f64` records equal main's, in order. All 612 answers are the same. In the 624 boxes compared, no answer moved and every refused record is main's.
7. **Holds**: the two `unsearched` sites are a wall that is no spline, and a known row's own line.
8. **Partly**: M5.

What the PR buys in my family: of 836 pairs of a certified box and a certified member, 280 are newly alike, 39 still part (N1's kind where I looked), and the rest were alike on main.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 only in passing. The first two matter most.

- **S1 (Q4, sure).** `OpenRuns`' doc in `k_stats.rs` says "Two holders are not this one, and each says why". `Proposed` is now a third holder of a run until an outcome settles it, and neither text names the other.
- **S2 (Q1, Q7, likely).** The two have opposite defaults. An `OpenRuns` dropped unsettled puts its runs back on the record. A `Proposed` dropped by an early `?` loses its feet and any open one in silence. No caller does that today.
- **S3 (Q5, sure).** The body's "a caller that does neither … does not compile" is too strong. Dropping it compiles, with a lint at most, and `settle` lends the image to a closure that can clone it out, as the trace does for `refused`.
- **S4 (Q2, likely).** The rule is told at `Proposed`, in the README, in F100 and in the body, and M1 is wrong in all of them. F100 is the home of the argument and `Proposed` of the mechanism. The README bullet could be one sentence and a link.
- **S5 (Q1, likely).** `unsearched` seals an empty run so that `certified_with` can take one type, and one of its two uses holds no image at all. `map` and `uncertified` earn their place.
- **S6 (Q7, likely).** `settle` hands back `(I, R)`, and two of its callers throw the image away. `general_image` also clones it, because `admit_fit` takes it by value.
- **S7 (Q3, sure).** `image_record_rows` says it compares a run's record whole, but its `Record` leaves out the marks.

## What I ran, and what I only read

- **Ran:** `image_record_rows` on the head (5 pass); `ssi::` unit tests with the settle log (388 pass); the seven mutants, by a runtime switch in one build; the family at `f64` on both trees (306 poses, two doors, 612 records).
- **Boxes at `Interval`**, three members each, both trees: 249 flat, 138 bent, 108 seam, 129 closed. Only the seam set ran to its end. The others hit my time limit, and the closed set is 2 shards of 16.
- **Boxes at `Sym<Interval>`**, head only: 26 flat and 6 bent, all alike where both certify, then out of memory (N3).
- **Read only:** topo's readers, `trace_plane_nurbs_within`, `ends.rs`, `spline_door` (no box run through it), the ledger and the tracker. `work.py lint` passes.
- **Not run:** topo, sweep, any whole suite, or the three known reds.

# Decisions of the orchestrator (2026-12-27)

**The verdict is taken: approve with fixes.** M1 and M2 are one fault and change the code, so after the fix pass I read the delta and this reviewer runs its family again on the new head (the seam set, the closed set, the edges on `v = 1`).

| Finding | Decision |
|---|---|
| M1, M2 | TAKEN in the code. Whether the wall closes decides on which lap the image lies, so it chooses a construction, and it stands on the record: F100 drops feet and nothing else. **Form that I expect**: the wall's periods are read once, by the one reader that there is (`ChartPeriods::of`), before the search, at every member, and the search (`across_seam`, `laps`) and `chart_escape` take that answer and ask nothing of their own. Then a box and a member ask alike whatever feet they went by, and N1 goes with it. Its price is a wall whose gap is in the band and whose closure nobody asks today: count first, over the 52 lofts and the corpus, what newly refuses at `f64` and over boxes (topo's lift and tier 3 ask the same of every such wall later, so I expect nothing). If something is lost, or the periods can't reach one of the two, stop and write to me with the least document |
| M3 | TAKEN: `uncertified()` for a tube-only pass |
| M4 | TAKEN: the reviewer's pose takes the place of the made-up certificate in `an_open_foot_goes_with_its_images_certificate`; the body corrected |
| M5 | TAKEN for the two doors that run over a box: one row through `plane_nurbs_incidence`, one through `spline_door`, box against three members, whole records, each seen red under the reviewer's mutant. The two `ssi` doors run at `f64` only: no row, said in the body |
| N1 | Goes with M1's form. If any of it stays: a P1 row (an edge on the wall's far side is every loft's), with the reviewer's pose |
| N2 | One look: does the piece count reach a verdict or a choice? A line in the answer; a row only if so |
| N3 | The pose goes into the P2 row on memory, with its 5 GB |
| N4 | One look: a decision that the sealed run made and that leaves the record must not stay in the symbolic log. If it does, `sym::aside` as `projected.rs` has it |
| S1 | TAKEN: `OpenRuns`' doc names `Proposed` as the holder with another rule, and the reverse |
| S2 | TAKEN: the two have one default. A `Proposed` that is dropped unsettled puts its run back on the record |
| S3 | TAKEN: the body says what is true |
| S4 | TAKEN: the argument at F100, the mechanism at `Proposed`, one sentence and a link in the README |
| S5, S6 | Only as far as M1's form touches them |
| S7 | TAKEN: compare the marks too, or say in the row why they may differ |
