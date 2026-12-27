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

## 3. Bodies

Proven, refuted, undecided, and those not built:

| lane | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| f64, 750 each | 188, 180, 297, 20 | 188, 177, 300, 20 | 185, 178, 300, 22 |
| interval, 180 each | 32, 40, 89, 4 | 33, 38, 85, 9 | 15, 37, 104, 9 |

(`RV_NEAR` runs on `f64` are counted in the final message.) The widest disc of
doubled lines found under a proof was 0.497 of the tolerance.

## 4. Seen on main too

- Five rows of topo's fast set fail at the merge base with the same names.
- `drawn_round_parts_answer_as_their_lines_count` fails with
  `CAD_FUZZ_SEED=0x4201d005399c27fd` with the boxes off as well: the reach that
  an undercut names is not borne out by the row's own lines.
