# Review of PR 11890, frozen at eef190b5e38

No wrong proof and no wrong refutation was found, and nothing that main decides
is decided otherwise. What the boxes cost, and what they do not read, is not
what the PR says.

All times are at opt-level 1 on a machine of four cores that was busy, main's
answer and the PR's in turn in one process. Main's answer is the same build with
`reach_by_sides` switched off, which is all of the code that the PR adds to an
answer.

## The probes

- `crates/topo/src/review/shadow_review.rs`, run by
  `cargo test -p topo --test review_shadow`: the reading in the plane, held to
  sampled points (each that is in both has to be in a box) and to the widest
  disc. `RV_SEED`, `RV_N`.
- `crates/sweep/review/probe.rs`, `cargo test -p sweep --test review_probe`:
  bodies, held to the exact heights at which a line crosses the prisms that
  they are made of. `probe_bodies` (`RV_SEED`, `RV_N`, `RV_ONLY`, `RV_NEAR`,
  `RV_LANE=interval`), `probe_times` (`RV_T` of `b p o l m`, `RV_MAX`),
  `probe_round_off`.
- `RV_MUT=n` turns a mutant on. 0 is the PR's code and 1000 is main's answer.
- `--test review_release` and `--test review_draft` are the PR's own rows alone.

## 1. An outline with arcs that is off by a hundredth of the tolerance is not read

`crates/topo/src/shadow.rs:173` (`Side::away`), `:546` (`Reading::box_in`).
Of an arc about another centre `away` knows a ring as wide as twice the way
between the centres, or a ball about the stretch. So a stretch has to be about
as short as the box is wide before it is read, and the pieces run out.

`probe_round_off` at 1e-9 on `f64`, an L 1.2 m across with corners of 0.1 m:

| off by, of the tolerance | sharp L | L with rounded corners |
|---|---|---|
| 0 | proven, 0.003 s | proven, 0.09 s |
| 0.003 | proven, 0.004 s | proven, 1.9 s |
| 0.01, a post over its hole | proven, 0.003 s | undecided, 6.6 s |
| 0.03 | proven, 0.003 s | undecided, 6.5 s |
| 0.3 | proven, 0.004 s | undecided, 6.3 s |

The rows of `shadow.rs` do not see it: they are asked at a tolerance of 0.1 and
a box that reaches out by 1e-4, beside arcs of 0.3 to 1.5, where a shape with
arcs is read at every distance that they move it by (`review_arcs_off`, 100 of
100 for each). It is lost in between, at about the reach of a box, and at a real
tolerance that is all of it. No body in `hollow_steps` with an arc is off.

Main answers undecided in 0.02 to 0.06 s. In the plane every one of the eight
readings (four widths, both ways round) ends at `READ`, 500 pieces a side
(`review_cost`).

## 2. An ordinary part is slow

| part | main | this PR |
|---|---|---|
| 64 L bosses through a plate | 0.06 s | 17 s |
| 144 L bosses through a plate | 0.12 s | 212 s |
| comb of 52, 204, 804 sides, both sides of a plate | 0.01, 0.02, 0.10 s | 0.09, 1.9, 37 s |
| gear of 48, 200, 800 sides | 0.004, 0.02, 0.11 s | 0.06, 2.2, 42 s |
| the comb of 804 off its hole by 0.05 of the tolerance (undecided) | 7.8 s | 105 s |
| the comb of 804 leaned by 0.05 of the tolerance (undecided) | 0.25 s | 95 s |
| a rounded T of 16 sides over its hole, intervals at 1e-6 (undecided) | 0.8 s | 147 s |

`keep_out` asks every box of every piece before it narrows anything
(`shadow.rs:608`), and each side starts from all the sides (`:511`, `:515`).

## 3. The plane reading

24000 cases on two seeds (`review_fuzz`; one in eight on intervals too): 393658
sampled points were in both outlines, and each was in a box. The widest disc was
0.78 of what is said. Fourteen kinds of outline: slots, fins, notches and spikes
as narrow as 0.3 of the tolerance, sides cut in pieces, arcs nearly closed, small
steps, holes, islands.

## 4. Bodies

Proven, refuted, undecided, and those not built:

| lane | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| f64, 750 each | 188, 180, 297, 20 | 188, 177, 300, 20 | 185, 178, 300, 22 |
| interval, 180 each | 32, 40, 89, 4 | 33, 38, 85, 9 | 15, 37, 104, 9 |

On `f64`, 1800 more with every step off by 0 to 1.5 of the tolerance: 516, 234,
856, 50. (Cases whose inner outline did not fit are in none of the columns.)
No wrong verdict, and none that main gives was changed. All but three of the 1157
proofs are by the sides. The widest disc of doubled lines found under one was
0.497 of the tolerance. The oracle only finds discs from below.

## 5. Mutants

| `RV_MUT` | what | unit rows | rows on bodies (`f64` and drawn) | `review_fuzz`, 700 cases |
|---|---|---|---|---|
| 1 | a straight side's depth has the other sign | 3 fail | 2 fail | fails |
| 2 | a box is as deep as you like | `what_is_wholly_covered` | 7 fail | fails |
| 3 | the boxes on the second half of the sides are not looked at | none | none | fails |
| 4 | in a box by nothing in place of the eighth | none | none | passes |
| 5 | in a box from an eighth outside it | `what_is_wholly_covered` | none | passes |
| 6 | an arc weighs what a straight side does | none | `nearly_upright` | passes |
| 7 | not of planes alone | not in them | none | not in it |
| 8 | the most of the pairs in place of their sum | not in them | `nearly_upright` | not in it |
| 9 | any answer of `a` will do | `what_is_wholly_covered` | 7 fail | fails |
| 20 | any answer of `b` will do | `what_is_wholly_covered` | 7 fail | fails |
| 10 | the last side of `a` is not read | none | none | passes |
| 11 | loops need not close | none | none | passes |
| 12 | boxes are not run on by what is read past an end | none | none | passes |
| 13 | a hollow arc winds as the others do | 3 fail | `hollow_steps` | passes |
| 14 | `s` is not charged | none | none | passes |
| 16 | a box may reach the arc's centre | none | none | passes |
| 17 | an arc's pieces are deepened apart, and the first one charged | none | none | passes |
| 18 | what is deeper than any box is let be | `what_is_wholly_covered` | 3 fail | fails |
| 19 | the outline is taken the other way round | not in them | 2 fail | not in it |

3, 7, 14 and 17 say less than is so or look at less, and no row fails. 10, 11, 12
and 16 can only lose a proof as far as was seen.
17 did show one red, `drawn_round_parts`, which is main's (6).

## 6. Seen on main too

- Of topo's fast sets five unit rows and seven of `tests/all.rs` fail at this
  head, and the same twelve fail at the merge base (7f582c3cf49). 6788 and 1450
  pass. Three long rows were stopped before they ended (two of `tongue_rows`,
  which pass at the merge base after 678 s, and one of
  `the_fin_crown_winds_as_a_solid`).
- `drawn_round_parts_answer_as_their_lines_count` fails with
  `CAD_FUZZ_SEED=0x4201d005399c27fd` with the boxes off as well: the reach that
  an undercut names is not borne out by the row's own lines.

The rows of `a_body_releases_along_a_pull.rs` pass at the default, 1e-6 and
1.37e-12, thirty each, and the six of `faces_have_a_least_draft.rs` at the default.
Not run: the rest of sweep's fast set, and any other crate's.

# Second reading, at d57144bc5c4

**The search can prove a release that is false** on `f64`. `Side::turn`
(`crates/topo/src/shadow.rs`) takes a place that is on an arc's chord to
rounding by two readings of one sign, `within` and `chord`, that can disagree.
The place is then a whole turn off, and `Region::holds` says "outside" of a
place well inside. A side of the other outline whose middle is there, and that
is far from the edge, is dropped by `Pair::new`. A triangle with three such
middles is dropped whole, and the pair costs 0.

- `crates/sweep/review/triangle.rs`: two parts by the public doors, `Proven` on
  the PR's own sources, `Refuted` with the reading by sides off.
- `review_grid`: 1,878 such triangles with corners of two decimals, in discs of
  two decimals (in the plane alone).
- Mutant switch 50 is a fix that was tried: `within` is used only where the
  sign of `chord` agrees, else the arc is halved. No misreading in 74 million
  places on chords, no triangle, both parts refuted, all rows green.

Switches 20 to 40 are the planted errors (`mu(..)` in `shadow.rs`). 26, 28, 33,
37 and 38 leave the 11 rows of `shadow.rs` and the 30 release rows green.

# Third reading, at 9ba681c5b5b

The blocker is mended, and no false proof was found. Places on chords: none of
72 million misread, no triangle. Switch 55 is `Side::turn` as it was at
d57144bc5c4: `a_place_on_a_chord_is_read_as_any_other` and
`hollow_steps_on_both_sides_f64` go red by it, and
`a_triangle_with_its_middles_on_chords_is_covered` does not. Switches 33, 37
and 38 each fail one new row of `shadow.rs`, 52 and 53 (either guard off) too.
On arcs of up to 1e6 m `holds` is wrong only within rounding of the edge
(2.1e-10 m), and a wide overlap there is never said to be parted.
