The delta reviewer's report on PR 11845, whole and unshortened. My own words come in a separate message.

# Delta review of PR 11845 at 386e201b062

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The old M2 poses are cured and nothing that certified refuses at the doors I ran. But one sentence of claim 1 is false. On a wall decided closed, box and member can now record alike with their images a whole lap apart, and with nothing open. The feet chose that lap, not the closure reading.

"Main" below is ec1711d722a, the main parent of the merge.

## The claims
1. **Broken in part.**
   - *Holds:* in all 768 certified `f64` records of the head (436 mine, 332 the old family), both channels are read. The old in-band parted pairs are cured: all 10 certified in-band pairs a lap apart in the seam set now differ and are open.
   - *Broken:* "no pair is alike with its images a lap apart" (M1). "Reads it once" is also not so at one door (N1).
   - *Held against fresh:* by reading only. The closure lies inside `limbs_on`, so inside the replayed run.
2. **Holds**, by reading. Search and certificate call the same `spline_net_closes` on the same net at the same band. A refused search leaves its readings and runs no certificate.
3. **Holds for answers.**
   - 496 new `f64` records and 496 new boxes gave the same answers as main. They cover parted, narrow, pinched and doubly closed walls, and edges cut from longer ones. The old family's 612 `f64` answers also match.
   - *Records do open anew:* 60 certified `f64` records and 128 certified boxes, all with sides in the band's gap and the edge off the seam. The body says this happens.
   - Topo's lift and tier 3 ask both channels of the same wall through `ChartPeriods::of`. I read that and ran nothing in topo.
4. **Holds.** 400 random edges (random sub-spans, gaps of 0, 5e-10, 9e-10 and 3e-9) give bit-identical envelope, residual and hull numbers on both trees. The mutant that charges the gap everywhere turns `a_row_across_a_seam_closed_to_the_band_charges_the_gap` red.
5. **Holds.** See the mutants below. The open foot is really open: the row asserts it on the search itself.
6. **Broken.** Besides the turns there is M1's lap, and the two readers in M2.

**Harness on this head**
- *Seam set:* ran to its end, 108 boxes. What still parts among certified pairs is the in-band gap (20 pairs, all open) and the turns at ±1e-14 (6 pairs).
- *Edges on `v = 1`:* open walls are all alike, in one shard of three of the flat set and in my own draws.
- *Closed set (`box_tube`):* not run. My own closed tubes and tori stand in for it.

## MINOR

**M1. On a closed wall the feet choose which seam line the image lies on, and nothing records it. DEMONSTRATED at the mint's door, sure. No harm shown past it.**
- *Least pose:* the exactly closed tube of `image_record_rows` (gap 0), its edge the ruling along the seam, the top's width 0.6 ± 1e-11, `general_image` at `Interval`. The box and three members certify with equal records (21 verdicts, none open), and the images are 1.0 apart in `u`.
- *Count:* 72 box-member pairs of my draws do this, on tubes and on tori closed both ways. On main none of the 72 is alike.
- *Cause:* `carrier_image.rs`, `one_a_seam` and `entry`. A point on the seam has two feet, one is kept, and rounding decides which.
- *What catches it later, by reading:* `Period::decide` records the sign of `gap ∓ ½` period, which differs for gaps of 0 and 1. So I expect a box to part later and not to pass falsely.
- *Text that is wrong or short:* README.md:210, F100 (`predicate-dimension-audit.md:4072`) and `carrier_image.rs:742` say that the closure decides the lap. It only allows two laps, and the foot picks one.
- *Fix:* either choose the seam line by structure, or have F100 name this and the later guard. The P1 row needs this pose, because its proposed cure (reading the turns by structure) does not touch it.

**M2. The P1 row's list of what is left is short. BY-INSPECTION; the pattern is sure, its reach unsure.**
- `ssi/certify.rs:1699`, `past_the_seams`: the trimmed quadrature, through `props/quad/cover.rs:209`. It still asks closure only where an enclosure leaves the rectangle, which is the shape that this PR removes from `chart_escape`. The chords are intervals, so an edge on `v = 1` may ask over a box and not at a member.
- `chart_cover/laps.rs:180`, `named`: the crossing's feet, through `schedule_feet`. The image is `f64` there, so this is less likely. All my certified at-rest boxes were alike.

**M3. "Of both channels" has no guard. DEMONSTRATED, sure.** A mutant whose `v` reading leaves the record, with its answer kept, passes all of `image_record_rows` and 276 neighbouring tests. Every closure assertion is on `UClosed`.

## NOTE
- **N1.** `pair_limbs` (`edge_nurbs.rs:2432`) reads the closure, and `certify_branch` then reads it again for the tube. A pair with an in-band wall holds two open readings. Box and member stay alike. "Once" is wrong in the brief, the README and F100.
- **N2.** The symbolic row leaves out `v = 1` and gives no reason. I ran that pose and it passes.
- **N3.** The ruling on the symbolic lists was `sym::aside` if the decision stays there. F100 records that it stays and gives a reason. That is a deviation from the ruling, and it should be accepted knowingly.
- **N4.** The body's "no record newly open" is true of the old family only, which had no in-band wall with its edge off the seam. My 60 are such walls.

## Mutants (runtime switches)

| mutant | result |
|---|---|
| closure off the record | red (1 of 7 rows) |
| asked only where left, as before the change | red (2 of 7, the `v = 1` row among them) |
| asked twice | red (1) |
| `edge_nurbs.rs` doors do not settle | red (1) |
| `general_image` does not settle | red (4) |
| a dropped `Proposed` loses its run | red (4) |
| channels swapped; always open; gap charged everywhere | green in the 7 rows, red in the seam rows |
| `v` off the record | **green** |
| `ssi/ends.rs` door | green, as the body says |

## Style
Exercised: Q1 to Q7. The first two matter most.
- **S1 (Q4, sure).** `chart_cover.rs:37` still says "Whether a channel closes is asked only of a coordinate that is not in its domain". The change made that false for the certificates.
- **S2 (Q1, likely).** Closure is now asked in two ways: `NetClosure`, and lazily through `past`, `laps`, `named` and `past_the_seams`. `past_where`, `eval_where`, `eval_closed`, `laps_of_closed` and `schedule_misses` exist to serve both. M2 is what this shape breeds.
- **S3 (Q7, likely).** `certify_branch` keeps closures in an array beside the operands, with three `unreachable!("a chart's closure is read above")` (`certify.rs:4915`, `4960`, `5016`). The type could hold that.
- **S4 (Q2, likely).** The lap argument is told at `Proposed`, in F100, in the README and at a row, and M1 is wrong in the first three alike.
- **S5 (Q5, unsure).** `NetClosure` turns an undecided closure into "open" with no way to tell, as `spline_net_closes` does. The new type was a chance to say it.

## Rubric
Structure 4, tests 4, honesty 4.

## Not looked at
- Topo, sweep, any whole suite, the 52 lofts, and `ssi` traces with an in-band wall.
- Boxes at `Sym<Interval>`, beyond the one row.
- The bent and closed box sets of the old harness, and two thirds of the flat one.
- One red seen in a partial, unfinished run of the module tests: `a_cone_sections_form_stays_within_its_bound`. It has an open row in `work/green`.

My draws are appended to the harness file, uncommitted, in `/home/user/rv-11845/crates/geom-brep/tests/review_11845_family.rs`. That worktree's `src` still holds my mutant switches, so do not build on it. Nothing was pushed.

# Decisions of the orchestrator (2026-12-27 11:45Z)

- **M1**: a certified box beside a member whose image is built a lap away, with equal records, is what must not be, whatever catches it later. **(a) here**: which line of a closed channel the image lies on is one verdict a channel, on the record. Two conditions. What decides that the image "lies on one" is either that same question or stands on the record too: no second reading that is asked and not said. And rows at whole records for the reviewer's pose (box against three members), for a start within ε of the line and not on it, and for the edge on a line of each of the two channels of a torus. **(b), the line chosen by structure, is the P1 row's cure**: it moves stored images at f64, and it needs the rule for a foot a rounding short of the line.
- **M2**: into the P1 row, both readers, with S2 (closure asked in two ways is what breeds it).
- **M3, N1, N2, N4, S1**: taken. **N3** (the deviation from `sym::aside`): accepted, for F100's reason.
- **S3, S5**: not here.
- The reviewer's 72 pairs and the old family are run again on the fixed head by the lane. My own read of the delta is enough after that.
