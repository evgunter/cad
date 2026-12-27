# Review of the second fix pass of PR 11774

Read at `092923ff2f`, the first-parent commits over `3bca2575dc`. The merged
main was not read. The first round is `review/report.md`.

## Verdict

**MERGEABLE-AS-IS.** 0 MAJOR, 2 MINOR, 6 NOTE, all new.

Both MAJORs and m1, m3 and m4 are mended on my own populations. No enclosure
misses in 4000 fresh faces. The first MINOR is a sound face that the new
question refuses, loudly and rarely, and the second is a missing row.

## The earlier findings

"Before" is `3bca2575dc`, or `1b2117702b` where the first round used that.

| Finding | State | On what |
|---|---|---|
| M1, a slice of a cap by the pole | **mended** | 216 wedges, whole caps and caps in two arcs: 116 of 116 sent to the closed form read (wedges before: 72), and 100 of 100 by quadrature. None misses |
| M2, a dual at the equator | **mended** | 0 of 15,287 rates wrong (before: 178), and 0 of 12,753 on a `Surface::Sphere` (before: 190). Boxed width at most 3.3e-10 |
| m1, small leaning edges | **mended** | 0 of 168 refused where `f64` sends them. Seven would be refused by the closed form, and all seven go to the quadrature, which reads them |
| m2, bounds with no row | **mended but for one** | table below |
| m3, a crossing told as an escalation | **mended** | 794 of 800 are the hard `EdgesApart`. The six left have a margin at the band's edge. 799 of 800 near misses read, and the other is truly 5 ε apart |
| m4, consecutive edges that cross again | **mended** | my 10 curls and 597 of 600 new ones are the hard refusal. The other three are `LoopTurn`, before as now |
| m5, a meridian's tilt at a dual | **left, filed P0** | the reason holds in part: below |
| n6, the cause that `quad_lane.rs` drops | mended *(read)* | two kinds keep a sentence of their own, and a corrupt body keeps its cause |
| n7, n9, a spheroid kilometres long | left, filed P2 | two more such faces refuse now, truly 12 and 20 ε apart, at sizes of 1000. The margin's own width straddles 10 ε |
| n8, the cost | mended in part | 40 windows take 0.34 s for three readings (before: 1.4 s). The charge is N3 |

n1 to n5 and z2 n8 were not looked at again.

**m2's mutants**, against the 34 spheroid rows of `geom-brep` and the 23
`spheroid` unit rows:

| Mutant | Result |
|---|---|
| great circle's `stray`; the `x·y` term | red, `an_edges_stray_holds_its_farthest_point` |
| `8·steep` | red, `a_strip_is_held_to_its_second_order` |
| the joins' `rate·long` | red, `a_joins_reading_holds_the_form_along_it` |
| `aside` without its turn | red, `a_side_in_two_arcs_a_gap_apart_is_held` |
| the flux's arm halved, and also at a quarter | **green**: N1 |
| a node choosing its own `Side` | green. Harmless: 161 of 1500 readings move, by 1e-12 of themselves at most, and none misses |
| the series' `left` | green. Harmless: 6 of 1500 move, by 6e-14 at most, and none misses |
| the kinked `1 − d` of the solid angle | green, and equivalent. At `d = 0` its slope is −2 and not −1, but `k` is multiplied there by `g`, which is 0, and `f` by `d`, which is 0 |

So the three called equivalent are harmless. "Move no digit" is not literally
true of the first two.

**m5's reason.** It holds against one kind of refusal: whether the tilt has a
rate is a question about a tangent, and a dual decides on its value. It does
not show that nothing can be done. An `f64` dual owes no certificate for the
rate, so a plain fixed rule for `∫G dt` times the tilt would carry it, with no
decision. The row's own "True when done" also offers the refusal that its
reason rules out. As a P0 that is the next unit I do not hold it against this
PR: rectangles have it on main.

## The questions

**1. The raised bound.** The reading is wider for some faces and not in
general. Width at this head over width at `3bca2575dc`, area, 1500 exact faces:

| | median | 90th percentile | most |
|---|---|---|---|
| closed form, κ < 0.1 | 1.00 | 5.2 | 60 |
| closed form, κ 0.1 to 0.8 | 1.00 | 2.7 | 5.9 |
| closed form, κ 0.8 to 1.25 | 1.00 | 1.7 | 3.8 |
| closed form, κ 1.25 to 10 | 1.03 | 2.2 | 4.1 |
| closed form, κ > 10 | 1.06 | 1.7 | 3.1 |
| quadrature, κ < 1.25 | 0.81 to 0.87 | 1.0 | 1.2 |
| quadrature, κ > 1.25 | 0.94 to 0.99 | 1.4 | 3.0 |

The worst went from 5.7e-9 to 3.5e-7 of an area of 140. The quadrature is
narrower than before in the middle.

**A form that keeps both:** read by the image's axis, which decides, and where
the plane's normal also answers, meet the two readings. The normal alone
refuses 139 of the 168 leaning faces, as the PR says, and this form refuses
none. Over 531 faces in the closed form the 90th percentile falls from 2.5 to
1.8 and the most from 60 to 28, and no two readings are disjoint. It should
restore the 4e3 bound, since the normal alone meets it: I did not run the row
in that form. It costs a second reading, so I would not ask for it here. Two
simpler forms do not do: `p × q` alone refuses 139 as well, and the image's
normal without its lean breaks the quadrature.

**2. Consecutive edges.** 1500 faces with joints of ten kinds (thin
tips, fillets, S-bends, splits, sectors at a pole, faces round a pole, seams,
edges that share both vertices). 162 S-bends that come to a cusp and 57 others
are refused by the earlier head as well, for their turn or area. None is refused that read before, but for
four. Three have a far end truly 2.9, 8.7 and 9.6 ε from the other edge, and
are refused rightly. The fourth is R1. Seams could not be compared with the
earlier head, where my harness gave them two tags. All 101 read.

**3. The readings met after widening** is right. With the old order two rows
go red.

**4. The screen by reach** drops no pair that meets. Switched off, no answer
changes over 1600 near misses and crossings, 600 curls and 1500 joints, but
for the work counted. On paper it holds: no point of an arc is farther from
its middle than `2r·sin(half/2)`, and the stretch shortens no chord by more
than `min(1, κ)`.

**5. A fresh draw** against the 33-digit oracle: 1500 faces on the surface,
1500 off it by 3e-10, 1000 with gaps. No miss, in area or flux, by either
method. The largest offset is 0.92 of the half width. One face is read by
neither method, `Escalated` as `ArcSpanForward`.

## New findings

### MINOR

**R1. Two edges that go on nearly straight through their vertex are refused as
within the band of each other, where they are far apart.** DEMONSTRATED, a
regression in this delta. `apart.rs:330-356` (`part_once`).
A sector from the pole whose two meridians are a half turn and `x` apart is a
sound face. All 504 that I drew read before, and 38 `f64` readings refuse now
(`review/halfturn.py`). An input: a = κ = 1, the parallel at sin latitude
−0.99, `x = 1e-8`. It answers `Escalated { EdgesApart }` with a margin of
1.4e-9, and the two far ends are about 0.28 apart.
Cause: past the vertex the two circles next come near each other half a turn
on, by the other pole. The far ends are short of it, one on each side, but both
are within the band of the other's *plane*. The only way out after that is the
one for two arcs along one circle, and these planes are just too far apart for
it. So a distance to a plane is reported as a distance between edges.
It needs an angle within some 1e-9 to 1e-7 of straight. Arcs that join smoothly
on nearly equal circles have it too: 11 of 900 (`review/kin.py`). It is loud,
and exact straight joints read. A last question before the refusal, whether the
two arcs without their ends at the vertex are apart as any pair is asked, would
read these.

**R2. No row holds that one far end is enough.** DEMONSTRATED.
`apart.rs:332`, `by_q.max(by_p)`. With `by_q` alone all 57 rows stay green, and
524 of my 1500 joints that read are refused. It is the rule's main step. One face
where only the second edge's far end is clear would pin it.

### NOTE

- **N1.** The PR body says that each of the review's eight mutants "now fails a
  row but for three". The flux's arm does not, and is not one of the three
  (`carried.rs:259`). Halved, it is sound on my faces. At a quarter, 4 of 1498
  faces off by 3e-10 miss, by up to 1.4 of the half width, and every row is
  green. The comment says that the arm is loose by about two, and no row holds
  the half that is needed. DEMONSTRATED.
- **N2.** Three choices in `apart.rs` have no row, and change none of my
  answers either: the turn left over on one circle (`:350`), `passes` asked the
  second way (`:401`), and the skip of edges that share both vertices
  (`:190`). DEMONSTRATED.
- **N3.** "Is charged to the work bound" is true of the quadrature alone. The
  closed form counts into `&mut 0` (`spheroid.rs:668`) and drops it.
  160 windows take 2.3 s for three readings, so it is not urgent. No row fails
  if the quadrature's charge is dropped either. BY-INSPECTION for the first,
  DEMONSTRATED for the last.
- **N4.** `an_interval_reading_holds_the_closed_form`'s comment gives the
  widening as the rounding of the plane taken tenfold. That is the κ = 0.1 of
  the row. It grows as κ falls: up to 60 times at κ = 0.011.
- **N5.** The tracker row's "True when done" and its reason disagree (m5).
- **N6.** The kinked `1 − d` is harmless only while `segment` keeps its form.
  The new comment does not say so, and nothing would fail if it changed.
  BY-INSPECTION.

## Style

1. **`part_once` does three things**: the side rule, the one-circle rule, and a
   refusal that joins them (`read.and(Err(MEET))`). The last line takes a
   moment: `Ok(Zero)` becomes `MEET`, and an escalation stays. *Q7, likely.*
2. The first round's items 1 to 3 (a false premise in a comment, two
   carry-backs, the odd form's twin) are mended. *Read.*

## What I ran, and what I did not

Ran, from `review/`: the first round's populations again; new ones by
`joints.py`, `halfturn.py`, `kin.py`, `curls2.py`, and `gen.py` at seeds 41 to
43; widths by `widths.py`; 30 mutants behind a switch (`mutants2.py`). The rows
were the two spheroid test files in release, built as a test target of their
own, and the unit rows that match `spheroid`.

Did not run: `sweep`'s and `topo`'s rows (so a mutant called green is green in
`geom-brep` only), the `ci` profile, clippy, the gates, a surface with a width,
and edges that are splines. `scripts/work.py lint` passes with one warning, on
another row.
