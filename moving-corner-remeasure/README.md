# The moving V-notch and the round hole, re-measured on main

Measurement only, never for main. `origin/main` @ `633d28b700` (part 2 of the
moving corner, PR 9706, is in it). No test-only switch anywhere below.

Setting: the gate's `test` environment (opt 1, LTO off, test crates at opt 0),
ε 1e-9, depth 40, 65,536 pairs, `Sym<Interval>`, 4 cores.

Two trees, both main plus a patch:
- **clean** (`clean.patch`): the two test files and, for the round hole, a logger
  at `AtRestBody::validate`. Nothing in the certificate is touched. Every verdict,
  split count and time below is this tree's unless marked *probe*.
- **probe** (`probe.patch`): records in the certificate, for the split kinds and
  the traces. It gives the clean tree's verdict, pair and split count on every
  notch ask that both answer.

## 1. The V-notch family

A plate `[0, 3] × [0, 2]`, 1 deep, notched from its top edge between `(1, 2)` and
`(2, 2)` to a tip at `Down (1.5, t)`, `Corner (3 − t, t)` or `Right (3 − t, 1)`.
The notch's edges are 1.1 to 2.2 long. `1v1`/`2v1` are the caps, `6v1`/`7v1` the
notch's walls.

**17 of 18 asks do not embed.** 12 refuse, 5 are killed for memory (over 8 GB, in
the crossing search, filed as
`the-crossing-proofs-search-runs-away-in-memory-over-a-family`).

| ask | verdict | splits | time | with the search capped | departure splits, the three largest kinds |
|---|---|---|---|---|---|
| Down `[0.45, 0.55]` | Pairs `1v1`/`6v1` | 65,504 | 5.2 s |  | cone:x-short-of-far-end 49,529; along:span 13,939; corner:convex 5,893 |
| Down `[0.4, 0.6]` | BandGap `1v1`/`7v1` | 65,504 | 11.2 s |  | fourplus:default 49,539; cone:x-short-of-far-end 7,481; pieces:ray 3,128 |
| Down `[0.45, 0.5]` | Pairs `2v1`/`7v1` | 65,506 | 9.3 s |  | B sides 65,325; cone:x-short-of-far-end 74; fourplus:default 68 |
| Down `[0.5, 0.55]` | Embedded | 198 | 228.8 ms |  | cone:x-short-of-far-end 82; fourplus:default 68; three:no-middle 40 |
| Down `[0.4, 0.5]` | **killed** (memory) |  | after 43 s | Pairs `1v1`/`7v1` | cone:x-short-of-far-end 52,901; along:span 8,146; fourplus:default 4,352 |
| Down `[0.5, 0.6]` | Pairs `1v1`/`6v1` | 65,504 | 4.3 s |  | cone:x-short-of-far-end 52,371; along:span 12,913; corner:convex 2,537 |
| Corner `[0.45, 0.55]` | Pairs `1v1`/`7v1` | 65,502 | 4.2 s |  | cone:x-short-of-far-end 23,165; pieces:ray 20,271; structural at the vertex 17,933 |
| Corner `[0.4, 0.6]` | BandGap `1v1`/`6v1` | 65,500 | 6.4 s |  | fourplus:default 48,262; pieces:ray 3,396; three:no-middle 2,079 |
| Corner `[0.45, 0.5]` | Pairs `1v1`/`7v1` | 65,505 | 4.1 s |  | cone:coords-certified 62,315; fourplus:default 2,133; along:span 1,611 |
| Corner `[0.5, 0.55]` | Pairs `2v1`/`6v1` | 65,505 | 4.1 s |  | cone:coords-certified 60,432; fourplus:default 3,680; B value 3,002 |
| Corner `[0.4, 0.5]` | Pairs `1v1`/`6v1` | 65,502 | 4.0 s |  | cone:x-short-of-far-end 25,897; pieces:ray 21,372; structural at the vertex 14,121 |
| Corner `[0.5, 0.6]` | Pairs `1v1`/`6v1` | 65,502 | 5.7 s |  | cone:x-short-of-far-end 28,507; structural at the vertex 18,214; pieces:ray 15,541 |
| Right `[0.45, 0.55]` | **killed** (memory) |  | after 35 s | Pairs `2v1`/`7v1` | structural at the vertex 34,294; pieces:ray 25,015; B value 4,674 |
| Right `[0.4, 0.6]` | BandGap `2v1`/`7v1` | 65,501 | 6.5 s |  | cone:x-short-of-far-end 42,822; structural at the vertex 11,836; pieces:ray 6,002 |
| Right `[0.45, 0.5]` | **killed** (memory) |  | after 37 s | Pairs `2v1`/`7v1` | cone:x-short-of-far-end 59,776; fourplus:default 3,720; B value 3,643 |
| Right `[0.5, 0.55]` | Pairs `2v1`/`7v1` | 65,505 | 6.1 s |  | cone:x-short-of-far-end 53,843; fourplus:default 6,049; B value 5,951 |
| Right `[0.4, 0.5]` | **killed** (memory) |  | after 41 s | Pairs `2v1`/`7v1` | structural at the vertex 33,678; pieces:ray 27,659; along:span 3,493 |
| Right `[0.5, 0.6]` | **killed** (memory) |  | after 38 s | Pairs `2v1`/`6v1` | cone:coords-certified 57,892; along:span 6,222; fourplus:default 5,454 |

For a killed ask, the "with the search capped" column is the probe's verdict with
`CAD_WIM_CAP` (a test-only cap on that search). The pair named by a budget refusal
is the one the walk stood at when the budget ended: the walk is level by level, so
it is not the first pair to go undecided.

Split kinds (probe). `A` is a departure split where a face is not presented, named
by the reading of `present_plane` that returned; `B` one where both faces are
presented and no separator signs them.
- `cone:x-short-of-far-end`: the reflex corner's cone, `(1 − x)·l` not decided;
- `cone:coords-certified`: that cone's coordinates do not certify;
- `pieces:ray`: the ray into the face not decided on each edge's face side;
- `structural at the vertex`: the same reading in a cell holding the vertex;
- `along:span`: one edge's reach not decided inside its ends;
- `corner:convex`: a strip's end, its corner not convex (it is reflex at every
  member too);
- `fourplus:default`: four or more edges in the cell;
- `B sides`: a plane through the shared cell signs the corner's two axes to
  opposite sides.

### The width at which it turns

Each family's middle, bisected (4 to 9 steps) between a half-width that embeds
and one that does not:

| tip | middle | embeds at | does not at | width against the notch edge |
|---|---|---|---|---|
| Down | 0.45 | ± 0.0136 | ± 0.0142 | motion 0.0273 over 1.63: 1.7% |
| Down | 0.475 | ± 0.0071 | ± 0.0074 | motion 0.0142 over 1.60: 0.9% |
| Down | 0.5 | ± 0.0297 | ± 0.0324 | motion 0.0595 over 1.58: 3.8% |
| Down | 0.55 | ± 0.0092 | ± 0.0096 | motion 0.0185 over 1.53: 1.2% |
| Corner | 0.45 | ± 0.0050 | ± 0.0053 | motion 0.0142 over 1.64: 0.9% |
| Corner | 0.475 | ± 0.0078 | ± 0.0081 | motion 0.0220 over 1.61: 1.4% |
| Corner | 0.5 | ± 0.0057 | ± 0.0060 | motion 0.0162 over 1.58: 1.0% |
| Corner | 0.525 | ± 0.0046 | ± 0.0048 | motion 0.0131 over 1.55: 0.8% |
| Corner | 0.55 | ± 0.0048 | ± 0.0050 | motion 0.0136 over 1.52: 0.9% |
| Right | 0.45 | ± 0.0101 | ± 0.0105 | motion 0.0201 over 1.14: 1.8% |
| Right | 0.475 | ± 0.0142 | ± 0.0149 | motion 0.0285 over 1.13: 2.5% |
| Right | 0.5 | ± 0.0105 | ± 0.0110 | motion 0.0210 over 1.12: 1.9% |
| Right | 0.525 | ± 0.0060 | ± 0.0063 | motion 0.0120 over 1.11: 1.1% |
| Right | 0.55 | ± 0.0021 | ± 0.0022 | motion 0.0042 over 1.10: 0.4% |

**There is no one width.** The verdict is not monotone in the family: a family can
embed while a family inside it refuses.
- `Down [0.4688, 0.53]` embeds (237 splits); `Down [0.4688, 0.4999]`, inside it,
  refuses.
- `Down [0.501, 0.505]` embeds; `Down [0.501, 0.502]`, inside it, refuses.

Both at the full budget. By middle and half-width (`E` embedded, `.` refused, `k`
killed for memory at 3 GB or past 60 s, so no verdict). An embedding here takes under
1,000 splits as a rule, and 18,621 at most (Corner `[0.4943, 0.5057]`):

```
Down  middle .41 .42 .43 .44 .45 .46 .47 .48 .49 .50 .51 .52 .53 .54 .55 .56 .57 .58 .59
  ±0.0025    E   E   E   E   E   E   E   E   E   E   k   E   E   E   E   E   E   E   E
  ±0.005     E   E   E   E   E   E   E   E   k   E   k   k   E   E   E   E   E   E   E
  ±0.0075    E   E   E   E   E   E   E   k   .   E   E   k   k   k   E   E   E   E   E
  ±0.01      E   E   E   E   E   E   k   .   .   E   E   k   .   k   k   E   E   E   E
  ±0.015     E   E   E   E   .   .   .   .   .   E   E   E   k   k   .   .   k   k   E
  ±0.02      E   E   k   .   .   .   .   .   .   E   E   E   E   k   .   .   .   .   k
  ±0.03      .   .   .   .   .   .   .   .   .   E   E   E   E   E   E   k   k   k   k
Corner  middle .41 .42 .43 .44 .45 .46 .47 .48 .49 .50 .51 .52 .53 .54 .55 .56 .57 .58 .59
  ±0.0025    E   E   E   E   E   E   E   E   E   E   E   E   E   E   E   E   E   E   E
  ±0.005     E   .   .   E   E   E   E   E   E   E   E   .   E   k   k   E   E   E   E
  ±0.0075    k   k   .   .   .   E   E   E   E   .   .   .   E   E   k   k   E   E   E
  ±0.01      k   k   .   .   .   .   .   .   .   .   .   k   .   .   .   k   k   .   .
  ±0.015     .   k   k   k   .   k   k   k   k   .   .   .   .   k   .   .   .   k   k
  ±0.02      .   .   .   .   .   .   .   k   .   .   .   .   .   .   .   .   .   .   .
  ±0.03      .   .   .   .   .   .   .   .   .   .   .   .   .   .   .   .   .   .   .
Right  middle .41 .42 .43 .44 .45 .46 .47 .48 .49 .50 .51 .52 .53 .54 .55 .56 .57 .58 .59
  ±0.0025    E   E   E   E   E   E   E   E   E   E   E   E   E   E   k   k   E   E   E
  ±0.005     E   E   E   E   E   E   E   E   E   E   E   E   E   k   .   E   k   E   E
  ±0.0075    E   E   E   E   E   E   E   E   E   E   E   E   .   .   .   E   k   k   E
  ±0.01      k   k   E   .   E   E   E   E   .   E   .   .   .   .   .   E   .   k   .
  ±0.015     k   k   k   .   .   .   .   .   .   .   .   .   .   .   .   .   E   .   .
  ±0.02      .   k   k   k   k   k   k   k   k   .   .   k   k   k   k   .   .   .   .
  ±0.03      .   .   .   .   .   k   k   k   k   .   .   .   .   .   k   k   .   .   .
```

**Near one position the refusals go down with the width, to 1e-6.** `gap` is the
family's nearer end to the position named, `width` the family's own:

| tip, position | gap 1e-3: width 0.25e-3 / 1e-3 / 4e-3 | gap 1e-6: width 0.25e-6 / 1e-6 / 4e-6 |
|---|---|---|
| Down, below `t = 0.5` | Embedded / refused / refused | Embedded / refused / refused |
| Down, above `t = 0.5` | Embedded / refused / Embedded | Embedded / refused / Embedded |
| Right, below `t = 0.5625` | Embedded / refused / refused | refused / refused / refused |
| Corner, below `t = 0.5` | Embedded / Embedded / Embedded | Embedded / Embedded / Embedded |

(8,192 pairs; at a gap of 1e-6 the refusals are `Uncertified`, at the depth floor
and under 1,500 splits, so no budget is in play.) In the trace of
`Down [0.5025, 0.505]` most refused cap cells have a side at `v = 0.4992` or
`0.5012`: the walk's cuts nearest the tip. Tiling `t ∈ [0.4, 0.6]` with families
0.0025 wide, 4 of 80 do not embed for `Down` (all within 0.0075 of 0.5), 4 of 80
for `Right` (0.555 to 0.565), none for `Corner`.

## 2. The round hole

`editor-core`'s `a_flip_on_a_body_with_a_round_hole_is_refused_named`, the 20 gate
asks. **All 20 are `Embedded`.** Asks are numbered from 0, as on the row.

| asks | scalar | verdict | splits | time | cap corner's chart spread |
|---|---|---|---|---|---|
| 0 to 4 | `f64` | Embedded ×5 | 40, 12, 40, 12, 451 | up to 0.13 s | none |
| 5, 6, 7 | `Sym<Interval>` | Embedded ×3 | 54, 12, 464 | 0.19 s, 0.00 s, 0.23 s | 0.098; the tab's (ask 6) none |
| 8, 9, 10 | `Sym<Interval>` | Embedded ×3 | 60, 12, 472 | 0.18 s, 0.00 s, 0.24 s | 0.047; the tab's (ask 9) none |
| 11, 12, 13 | `Sym<Interval>` | Embedded ×3 | 56, 12, 468 | 0.15 s, 0.00 s, 0.28 s | 0.023; the tab's (ask 12) none |
| 14, 15, 16 | `Sym<Interval>` | Embedded ×3 | 60, 12, 472 | 0.17 s, 0.00 s, 0.25 s | 0.012; the tab's (ask 15) none |
| 17, 18, 19 | `Sym<Interval>` | Embedded ×3 | 60, 12, 472 | 0.15 s, 0.00 s, 0.25 s | 0.0059; the tab's (ask 18) none |

Of the ten the row had refusing: 5, 7, 8, 10, 11, 13, 14, 16, 17 and 19, all embed.

The widest of the 20 leaves moves the notch vertex 0.094 along an edge 0.52 long.
Other leaves of the same body (the notched block's `Sym<Interval>` ask, full budget):

| vertex height over | verdict | splits |
|---|---|---|
| `[-0.12, -0.07]`, `[-0.1, -0.02]`, `[-0.07, -0.02]`, `[-0.125, -0.01]` | Embedded | 52, 52, 52, 94 |
| `[-0.125, -0.001]` | Pairs `2v1`/`4v1` | 65,507 |
| `[0.01, 0.06]`, `[0.05, 0.1]`, `[0.1, 0.15]`, `[0.12, 0.13]` | Embedded | 60, 60, 61, 60 |
| `[0.05, 0.15]` | Pairs `1v1`/`4v1` | 65,507 |
| `[0.15, 0.2]`, `[0.24, 0.26]` | Pairs `1v1`/`4v1` | 65,507 |
| `[0.2, 0.25]`, `[0.25, 0.35]` | Pairs `2v1`/`3v3` | 65,507, 65,505 |
| `[0.2, 0.3]` | Pairs `2v1`/`4v1` | 65,507 |
| `[0.248, 0.249]` | Pairs `1v1`/`3v3` | 65,507 |
| `[0.251, 0.252]`, `[0.3, 0.35]` | Embedded | 76, 74 |

So this body's leaves behave as the V-notch's do, down to a refusal 0.001 wide
beside one position (0.25). None of those is among the 20 asks.

## 3. What stops a refusal

**What certifies the members.** Of the refused cells replayed at members (ten
families, 5 members each), every certificate is one of two: one face's own plane is
the separator, with the other face presented (2,080 of 2,238), or the cell holds
none of a face (158). None is a plane through the shared cell
(`member_arms.py`). That arm needs one face presented, not both. Over the family
it fails too, and the pair is then left to readings that need both faces presented
and a plane through the shared cell. So a refusal is two failures at once.

(a) **One face's side is not read on the other's plane.** The shared edge lies in
both planes at every member. The value of the one plane over the other face's side
(the cap's plane over the wall's side; in the third row, over the family, the wall's
plane over the cap's):

| family | refused cells near the shared cell at every member | family's width (median) | one member's | members' hull |
|---|---|---|---|---|
| Down `[0.45, 0.55]`, `cone:x-short-of-far-end` | 18 | 0.135 | 4e-15 | 4e-15 |
| Corner `[0.45, 0.5]`, `cone:coords-certified` | 32 | 0.084 | 7e-15 | 8e-15 |
| round hole `[-0.125, -0.001]`, `cone:x-short-of-far-end` | 5 | 0.38 | 1e-12 | 1e-12 |
| round hole `[0.05, 0.15]`, `corner:convex` | 49 | 0.20 | 1e-12 | 1e-12 |

The members' spread is zero to rounding: the whole width is lost correlation.

(b) **The face that holds the moving corner is not presented** (section 1's `A`
kinds), or both are and no plane through the shared cell parts them (`B`).

How often, over cells sampled evenly through each walk (`arms.py`):

| family | cells | neither presented | one presented, the other's plane does not sign it | both presented, neither plane signs |
|---|---|---|---|---|
| Down `[0.45, 0.55]` | 367 | 27 | 340 | 0 |
| Down `[0.45, 0.5]` | 402 | 1 | 1 | 400 |
| Down `[0.4, 0.6]` | 402 | 62 | 340 | 0 |
| Corner `[0.45, 0.5]` | 390 | 10 | 380 | 0 |
| Corner `[0.45, 0.55]` | 354 | 125 | 229 | 0 |
| Right `[0.45, 0.55]` | 373 | 30 | 343 | 0 |
| round hole `[-0.125, -0.001]` | 301 | 1 | 298 | 2 |
| round hole `[0.05, 0.15]` | 119 | 1 | 118 | 0 |

**The same readings stop the V-notch and the round hole.** In the round hole's
convex range (height below 0) it is the wall that is not presented and the cap
that is; the arm that fails is the wall's plane against the cap's side.

**Most refused pairs are not near the shared cell at any member.** Of the same
samples, replayed at 5 members (the ends, middle and quarters):

| family | refused cells | near at none | at some | at all | still split at a member |
|---|---|---|---|---|---|
| Down `[0.45, 0.55]` | 367 | 304 | 15 | 48 | 2 |
| Down `[0.45, 0.5]` | 402 | 395 | 5 | 2 | 1 |
| Down `[0.4, 0.6]` | 402 | 360 | 20 | 22 | 1 |
| Corner `[0.45, 0.5]` | 390 | 322 | 18 | 50 | 9 |
| Corner `[0.45, 0.55]` | 354 | 262 | 6 | 86 | 43 |
| Right `[0.45, 0.55]` | 373 | 273 | 41 | 59 | 1 |
| round hole `[-0.125, -0.001]` | 301 | 285 | 6 | 10 | 1 |
| round hole `[0.05, 0.15]` | 119 | 68 | 0 | 51 | 1 |

A pair near at no member is one whose two cells hold nothing the faces share at
any of the 5; it reaches the certificate because the edge or vertex, enclosed over
the family, meets both cells. With 41 members in place of 5, `Corner [0.45, 0.5]`
gives the same counts.

A pair still split at a member is one whose cells each hold four or more edges: no
reading presents either face at that size, at any member.

### One cell of each cause

Family, then the members at its ends and middle. "Exact" is computed outside the
kernel by `decompose.py`: *members* the hull of the reading over 2,001 members,
each at its own corner; *separate* the kernel's formula on the tightest separate
enclosure of each input. The gap from *members* to *separate* is what the formula
loses by reading its inputs apart; from *separate* to *kernel*, what the inputs
are wider than the motion.

**`cone:x-short-of-far-end`**: Down `[0.45, 0.55]`, `1v1`/`6v1`, cap cell
`[1.5, 1.594] × [0.549, 0.618]`, on the notch's tip `12v1`.

| | kernel | separate | members |
|---|---|---|---|
| corner `o.x` | `[1.496, 1.503]` | `1.5` | `1.5` |
| corner `o.y` | `[0.442, 0.557]` | `[0.45, 0.55]` | `[0.45, 0.55]` |
| ray's `x` (0 by symmetry) | `[-0.387, 0.385]` | | 0 at every member |
| frame's determinant | `[-1.50, -0.077]` | `[-1.36, -0.216]` | `[-0.814, -0.767]` |
| cone's `x` | `[-0.95, 3.11]` | `[-0.25, 1.00]` | `[0, 0.188]` |
| `(1 − x)·l`, wanted positive | `[-3.45, 3.20]` | `[0.0015, 2.03]` | `[1.246, 1.629]` |
| cap's plane over the wall's side | `[-0.063, 0.072]` | | within 2e-15 |

At `t = 0.45` and `0.5` the cap cell holds one edge and not the tip; at `0.55` it
holds the tip. All three are certified on the cap's plane.

**`cone:coords-certified`**: Corner `[0.45, 0.5]`, `1v1`/`6v1`, cap cell
`[2.0625, 2.25] × [1.051, 1.314]`.

| | kernel | separate | members |
|---|---|---|---|
| corner `o` | `[2.498, 2.551] × [0.445, 0.505]` | `[2.5, 2.55] × [0.45, 0.5]` | the same |
| frame's determinant | `[-1.59, 0.275]` | `[-1.46, 0.182]` | `[-0.596, -0.574]` |
| cone's `x` | unbounded | unbounded | `[-0.252, 0.592]` |
| cap's plane over the wall's side | `[-0.044, 0.048]` | | within 5e-15 |

At all three members the cap cell holds one edge and not the tip. The tip is about
0.55 from the cell; the cell is 0.19 × 0.26, the tip's motion 0.05 on each axis.

**`pieces:ray`**: Corner `[0.45, 0.55]`, `1v1`/`6v1`, cap cell
`[2.25, 2.625] × [0.828, 1.103]`. The corner reads
`[2.445, 2.557] × [0.431, 0.569]`. The ray's lean off each edge, wanted positive:
members `[0.220, 0.240]`, separate `[-0.197, 0.878]` and `[-0.227, 0.867]`; the
kernel refuses it. Certified at each of the three members, one edge in the cell.

**`along:span`**: Down `[0.45, 0.55]`, `1v1`/`6v1`, cap cell
`[1.5, 1.594] × [0.618, 0.686]`. The reach inside the edge's ends, wanted
positive: family `[-0.053, 0.355]`; members `[0.159, 0.254]` at 0.45,
`[0.112, 0.206]` at 0.5, `[0.064, 0.159]` at 0.55. The members' hull is
`[0.064, 0.254]`: 0.19 of the family's 0.41 is spread, over a cell whose own
reading at one member is 0.095 wide.

**`corner:convex`**: Down `[0.45, 0.55]`, `1v1`/`7v1`, cap cell
`[0.997, 1.594] × [0.274, 2.011]`, holding three edges. The lean is decided
negative over the family (`[-1.03, -0.87]`) and at each member (about −0.95):
refused everywhere, with no width at issue. At the members the pair is certified
on the cap's plane. Over the family that arm has no wall to read: the wall's cell
holds four edges (`fourplus:default`), and three at each member.

**`B sides`**: Down `[0.45, 0.5]`, `1v1`/`6v1`, cap cell
`[1.406, 1.5] × [0.524, 0.590]`. Both faces are presented. On the plane through
the shared edge the cap's two axes at the tip read `[0.396, 0.445]` and
`[-0.337, -0.118]`: signed, to opposite sides. No width is at issue there; the arm
that certifies the members' pairs, the cap's plane, does not sign the wall.

**Round hole**, leaf `[-0.125, -0.001]`, `2v1`/`3v3`, wall cell
`[-0.213, -0.135] × [-0.481, -0.441]`: the wall's corner reads
`[-0.273, -0.235] × [-0.525, -0.475]` (the members' `−0.258, −0.252, −0.250` by
`−0.5`). Its frame's determinant is `[0.058, 0.400]` and `(1 − x)·l`
`[-0.352, 1.033]`. At the members the wall cell holds one edge, inside its ends by
`[0.045, 0.122]`, `[0.039, 0.117]`, `[0.037, 0.115]`. The wall's plane over the
cap's side or the reverse reads `[-0.114, 0.117]` over the family, within 5e-13 at
each member.

## 4. Members alone

Every tip at `t` = 0.4, 0.45, 0.475, 0.5, 0.525, 0.55, 0.6 (the ends and middle of
all 18 leaves), and the ends and middles of the narrow refusals near `t = 0.5` and
`0.5625`: 36 point bodies, **all `Embedded`**. 

## 5. Who asks

**Read from the code.** The embedding question (`Sweep::run`, one body, strictly
positive) has two callers outside tests:
- `topo::shell`'s `cavity_embedded`: a shell's cavity, at the scalar the shell is
  evaluated at. So a shell in a document evaluated at a leaf asks it at
  `Sym<Interval>` over the leaf;
- `editor_core::clearance::self_intersection`, over one leaf. Its callers are all
  tests. `pncad`, `pncad-py`, the viewer and the demos do not call it.

A document's clearance assertion never asks it: `ClearanceBounds::sweep_bound` has
no strictly-positive case.

**The at-rest gate does not ask it on main.** `docs/DESIGN.md` `[topology.tiers]`
has it asked there of every finished body, and
`work/embedgate/the-at-rest-gate-certifies-embedding.md` (dispatched) is that
unit. When it lands, every body a drive's leaf finishes asks it over the leaf.

**Measured.** One run logging every ask, and the gate's ask as it would be (at
each finished body with no records, stopped at one pair: the box is what is read).
A moving two-line corner is a plane face's vertex on two line edges whose chart
point is wider than 1e-9; `w` its widest coordinate, `l` the shorter edge.

| run | tests (timed out at 60 s) | shell | `self_intersection` door | the gate, if it asked | moving two-line corner |
|---|---|---|---|---|---|
| `editor-core`, files that drive a box or ask the door | 486 (18; one fails, below) | 1, `Interval` | 11, `Sym<Interval>` | 606 `Sym<Interval>`, 22 `Interval`, 9,215 `f64` | 339 of the gate's 606; none of the shell's or the door's |
| `sweep`, files that build over a parameter's range | 34 (0) | 0 | 0 | 7 `Sym<Interval>`, 6 `Interval`, 53 `f64` | 1 of the gate's 7, and 6 of 6 direct asks (tests of this question) |
| `demos/tour`, files that drive or ask | 55 (14; one fails, below) | 0 | `f64` only, from its tests | 7 `Sym<Interval>`, 254 `Sym<f64>`, 14,226 `f64` | none |

A timed-out test's asks up to then are counted. The rest of the suites was not run.
Two tests fail, and not by the harness: `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure`
(a `pcurve_iso_boundary` flip where it wants a certified leaf) fails alike on the
clean tree; the tour's `tolerance::tests::the_cut_plate_evaluates_over_its_study_box_with_no_node_refusing`
(a `Boolean` escalates) fails on the probe tree with no logging and no cap, and was
not run on the clean one.
`demos/wild` and `benches` drive no box.

**So nothing outside a test asks this question over a moving two-line corner in that
run today**: the two callers' 12 asks at an enclosure hold none. The 339 are what
the gate will ask.

How wide those 339 are, `w / l`: median 4.8%, 90th percentile 21%, largest 2.1;
284 are over 1% and 146 over 5%. By test, the widest:

| document | asks | widest `w` | shorter edge `l` |
|---|---|---|---|
| the tilted cut (`a_tilted_cut_*`, 7 tests) | 305 | 0.98 | 2.1 |
| the slab under a taker over wider boxes | 8 | 0.10 | 1 |
| the round hole (section 2) | 10 | 0.098 | 0.53 |
| a boxed loft and its union | 4 | 0.02 | 0.51 |
| the rest | 12 | 1e-6 or less | |

Section 6 runs them to a verdict.

## 6. The gate's asks, run to a verdict

The clean tree, with the at-rest gate's ask wired where `validate` finishes a body
(`gate_hook.rs` in `clean.patch`), asked of every body of a drive's leaf that holds a
moving two-line corner: `Sym<Interval>`, depth 40, 65,536 pairs, each in its own
process under 4 GB and 600 s. None reached either cap. The ask is taken outside the
decision log and refuses nothing, so the drives are main's; the tests pass with it.
The 14 `editor-core` tests of section 5, run to their end (section 5 stopped them at
60 s, so it counted fewer).

**Do these documents need it? Almost never, and never past three halvings of the leaf.
With the read door open, as the shipped drive runs, 551 of 564 asks embed, at spreads
up to 22% of the shorter edge, in at most 472 splits. The 13 that refuse are at 19% to
46%. No leaf the drive certifies is refused. For 10 of the 13 both halves of the leaf
embed; for the other three, all in the pocketed cut, every piece does within three
halvings.**

| test | document | leaves | asks | embedded | `w/l`, median / largest | widest embedded | most splits of one |
|---|---|---|---|---|---|---|---|
| `a_boxed_lofts_placements_finish_at_the_walks_take` | a boxed loft | 1 | 2 | 2 | 3.9% / 3.9% | 3.9% | 0 |
| `a_flip_on_a_body_with_a_round_hole_is_refused_named` | the round hole | 5 | 10 | 10 | 4.7% / 19% | 19% | 472 |
| `a_slab_placed_then_unioned_certifies_in_one_leaf` | a slab, placed and unioned | 2 | 8 | 8 | 0.0001% / 0.0001% | 0.0001% | 20 |
| `a_slab_under_a_taker_over_wider_boxes_is_never_refused_as_a_flip` | the slab under a taker, wider boxes | 8 | 8 | 8 | 1% / 10% | 10% | 36 |
| `a_slab_under_a_union_certifies_in_one_leaf` | a slab under a union | 2 | 2 | 2 | 0.0001% / 0.0001% | 0.0001% | 20 |
| `a_tilted_cut_at_narrow_widths_certifies_or_parts_at_the_pair_walk` | the tilted cut | 2 | 4 | 4 | 5.3% / 11% | 11% | 20 |
| `a_tilted_cut_read_on_a_later_aim_certifies_shut_and_parts_with_the_door_open` | the tilted cut | 9 | 17 | 16 | 6.1% / 24% | 19% | 36 |
| `a_union_of_a_block_and_a_boxed_loft_evaluates` | a boxed loft, and its union | 1 | 2 | 2 | 3.9% / 3.9% | 3.9% | 0 |
| `review_probe_6371_union_after_a_box_extrude` | a union after a boxed extrude | 2 | 2 | 2 | 0.0001% / 0.0001% | 0.0001% | 20 |
| `review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided` | the tilted cut | 2 | 4 | 4 | 11% / 11% | 11% | 20 |
| `the_leaves_that_differ_are_parted_and_none_is_a_flip` | the tilted cut with a pocket | 93 | 228 | 220 | 0.0081% / 46% | 18% | 82 |
| `the_tilted_cut_certifies_whole_through_the_door` | the tilted cut | 1 | 2 | 2 | 5.3% / 5.3% | 5.3% | 18 |
| `the_tilted_cuts_certified_set_ends_short_of_its_real_change` | the tilted cut | 153 | 252 | 249 | 0.0012% / 38% | 19% | 59 |
| `where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there` | the tilted cut | 12 | 23 | 22 | 6.5% / 24% | 22% | 43 |

The 13 that do not embed (the first three rows below are one leaf in three tests):

| document | leaf | body | `w/l` | verdict | splits | s | cause | halves | the drive there today |
|---|---|---|---|---|---|---|---|---|---|
| tilted cut, ×3 | `[-0.2, 0]` | 6 faces | 24% | BandGap `3v1`/`12v3` | 43 | 0.1 to 0.3 | part ask | both embed | splits |
| tilted cut | `[-0.4, 0.4]` | 6 | 38% | Pairs `1v1`/`3v1` | 65,518 | 5.6 | **this one** | both embed | splits |
| tilted cut | `[-0.4, -0.2]` | 6 | 32% | BandGap `3v1`/`6v1` | 76 | 0.8 | part ask | both embed | splits |
| pocket | `[-0.2, 0.2]` | 6 | 19% | Pairs `1v1`/`3v1` | 65,518 | 5.9 | **this one** | `[-0.2, 0]` embeds, `[0, 0.2]` is the next row; eighths embed | splits |
| pocket | `[0, 0.2]` | 6 | 46% | BandGap `3v1`/`6v1` | 65,517 | 5.4 | **this one**, then the part ask | `[0, 0.1]` refuses (part ask), `[0.1, 0.2]` embeds; quarters embed | refuses the leaf, another cause |
| pocket | `[0, 0.2]` | 10 | 46% | BandGap `1v9`/`4v3` | 65,497 | 5.3 | **this one**, then the part ask | both refuse (part ask; **this one**); quarters embed | the same |
| pocket | `[-0.1, 0]` | 6 | 33% | BandGap `3v1`/`6v1` | 18 | 0.9 | part ask | both embed | splits |
| pocket | `[-0.2, -0.15]` | 6 | 27% | BandGap `3v1`/`6v1` | 18 | 0.8 | part ask | both embed | refuses the leaf, another cause |
| pocket | `[-0.2, -0.15]` | 10 | 27% | BandGap `2v3`/`4v3` | 65,499 | 18.7 | departure, on cells of three edges (`three:no-middle`), then the part ask | both embed | the same |
| pocket | `[-0.15, -0.1]` | 6 | 22% | BandGap `3v1`/`6v1` | 18 | 0.5 | part ask | both embed | the same |
| pocket | `[-0.15, -0.1]` | 10 | 22% | BandGap `2v3`/`12v3` | 123 | 0.8 | part ask | both embed | the same |

**The cause.** "This one" is section 3's two failures together, by the probe's split
log (`gate_classes.py`): at each of the walk's departure splits neither face's plane
signs the other face, and the kinds are the cone short of its far end (56,090 of
65,519 on `[-0.4, 0.4]`, 50,549 and 47,010 on `[0, 0.2]`) or an edge's span (65,408 on
`[-0.2, 0.2]`). So **4 of the 13 are this cause**, 8 are the part ask alone, and one is
another departure reading. The part ask is filed as
`the-part-ask-over-a-family-refuses-a-leaf-whose-halves-embed`.

**Would the drive get through?** Read from the code (`crates/editor-core/src/drive.rs`,
`classify_replay`): a node that fails for a reason the leaf does not otherwise settle
makes the leaf `Bisect`, and `bisect` halves it on a variable that node reads, within
`max_depth` and `max_leaves`. A gate refusal would be such a failure. It was not run:
here the gate refuses nothing. On 7 of the 13 asks' leaves the drive splits already,
for its own reasons. On the pocket's other three leaves (6 asks) it refuses the leaf as
it stands, so no split follows today.

**With the read door shut** (a setting two of these documents' tests also drive, not the
shipped one) 548 of 575 embed. All 27 that do not are Pairs or BandGap after 65,502
splits or more, at spreads of 14% to 212%, and an edge's span is the largest kind on 25 of
the 26 traced. One is a leaf that drive certifies: the pocket's
`[0.06875, 0.075]`, 10 faces, 14%; its halves embed.

What was not run: the one such ask in `sweep`
(`an_aimed_ray_keeps_its_line_over_a_box`, a slab, 2.5%), and any document outside
these tests.

## Harness

- `notch.py`, `turn.py`, `map.py`, `fine.py`: the V-notch asks, bisection, map and
  tiles. `rh.py`: the round hole's leaves.
- `splits.py`, `classes.py`: a trace log's splits. `members.py`, `rh_members.py`:
  a family's refused cells replayed at members through the kernel's own
  `certify_pair_in`. `show.py`, `arms.py`: one cell's readings, and the arms.
  `member_arms.py`: what certifies the members. `decompose.py`: the exact columns.
- `survey.sh`, `callers.py`: section 5. `gate_asks.sh`, `gate_table.py`,
  `gate_classes.py`: section 6; `gate-asks.tsv`, every ask of it.
- `results.tsv`: every notch ask, one line each, by run.

Build either patch in its own worktree and target directory with the settings above
(`CARGO_PROFILE_{DEV,TEST}_{OPT_LEVEL=1,LTO=off}`,
`RUSTC_WORKSPACE_WRAPPER=scripts/rustc-test-crates-opt0.sh`), and take the binary's
name from cargo's `Executable` line.
