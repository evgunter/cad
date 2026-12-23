---
id: the-one-chart-reading-misses-a-shared-pole-whose-joints-round-an-ulp-short-of-the-poles-latitude
kind: issue
title: The one-chart reading misses a pole both faces share where their joints round two ulps short of the pole's latitude: step 2 finds no pole vertex, so the seam siblings spend the pair budget
status: closed
opened: 2026-12-22
priority: P1
cost: E
branch: embedgate/pole-joints
pr: 10055
closed: 2026-12-23
---


## Finding

Filed by EMBEDWALK `seam-trace` (2026-12-22, MEASUREMENT ONLY). Three
gate-landing blockers of `sweep`'s `seam_siblings_flipped_together`
refuse `Budget(Pairs)` on Sphere `4v3` / Sphere `5v3`, at their
"#1 union" of two `two_lunes` balls:

- `a_chain_of_three_siblings_reads_one_side`;
- `a_flip_of_one_seam_sibling_is_named_by_the_regions_side`;
- `seam_siblings_flipped_together_are_refused_by_name`.

They refuse the same way on the live gate, `embedgate/gate`
`9053a00a6d` (run 51150661407). (`embedgate/gate-main` is merged into it
and is stale.) They pass on main `4dee0a21d8`, which has no gate (run
51155126304).

Once the two faces are read as one sphere, the pair reaches
`injective::one_sphere_meets_on_shared`. **It declines at step 2, the
shared pole, before any column or station is read.**

- Both faces hold the north pole's vertex `5v3`. In both, every joint
  there has the latitude `[1.5707963267948961, 1.5707963267948961]`.
- `pole_band` gives `north = 1.5707963267948963` for the cells that reach
  the window's end. That is `π − v_hi`, folded from the window's
  `v_hi = 1.5707963267948968`. The pole itself is at `1.5707963267948966`.
- `meets_on_shared`'s `at_pole` takes a joint as at the north pole only
  where `north <= m.v.0`. The joint is one float short of `north`, so
  neither face has a vertex there, and step 2 returns `None` for every
  pair of cells that both reach the pole.
- The south pole is not affected: its joints round past the pole
  (`−1.570796326794897`), and are found.

A joint's latitude at a pole is its pcurve's value there, "a rounding to
either side of the singular latitude" (`Boundary::extent`'s docs, which
have `face_extent` put the latitude in). Step 2 reads only one of the two
sides. Halving a cell does not move the joint, so the pair of pole cells
is split to depth 60 and takes the pair budget.

**The same rounding stops step 4.** With step 2 alone relaxed, the joint
still lies below `north`, so it is a mark inside the band. A pole joint's
box spans the face's whole `u`, and it is no meridian, so step 4 declines
the same cells. The band has to end at the joint, not only step 2.

## Trace

The probe is the live gate merged with `embedwalk/lune-column` (PR 9479,
`57d6bcaca0`). `clearance::one_sphere` is gated on the two faces'
`SurfaceKey`s being equal, and every decline is logged by step. All runs
are `sweep`, slow set.

| probe | ε | run | result |
|---|---|---|---|
| record key only | default | 51150654197 | the three refuse, `4v3`/`5v3` |
| and step 2 reads a joint within `chart_slack` of the pole as at it | default | 51155016061 | the three refuse, `4v3`/`5v3` |
| and the band ends at the pole joints' own latitudes | default | 51155025770 | the three pass |
| the same | 1e-6 | 51155034900 | the three pass |
| the same | 1e-9 | 51155047010 | the three pass |
| the same | 1e-12 | 51155056948 | the three pass |

Asks of the reading on `4v3`/`5v3` up to the refusal, by answer:

| step | key only | step 2 relaxed |
|---|---:|---:|
| 2, no shared vertex at the pole | 64,661 (to depth 60) | 0 |
| 4, a mark that is no meridian | 147 (to depth 19) | 64,808 (to depth 60) |
| 5, a column neither face is placed off | 6 (to depth 15) | 6 (to depth 15) |
| read | 27,887 | 27,994 |

The third probe lowers `north` to the least latitude of a joint within
`chart_slack` of it, and raises `south` likewise, before step 2. The tests
that pass under it cover all six ball pairs, not only the "#1 union".

**What it is not:**

- **Not PR 9479's chart placement.** The declining asks reach no column.
  Step 2 and `pole_band` came with PR 9355. The six step 5 declines are
  shallow, and the probe that passes leaves that step alone. In the ones
  logged, the station's latitude (`−1.178`) grazes the bottom of `5v3`'s
  cut row, and the chain's sense is not decided there.
- **Not the three shared edges.** `3v5`, `5v3` and `8v3` are read as
  shared meridians.
- **Not the body.** `4v3` and `5v3` lie on either side of one great circle
  through the poles (`u` in `[π, 2π]` and in `[0, π]`), so they meet only
  on it. The gate embeds the body at all four ε under the third probe, and
  on main its volume is the closed form's.

## Owed

`meets_on_shared` reads a joint at a pole as at the pole whichever way
its latitude rounds, both in step 2 and in the band that step 4 reads the
marks against.

- The third probe is one spelling of it. It moves the band's end by at
  most `chart_slack`, the slack step 4 already concedes a cluster, and
  step 2 still asks for a vertex both faces hold. Its argument has to be
  written into the reader's docs, whose "a few ulps" of the polar sliver
  it widens.
- A row: two faces that share a pole vertex, their joints an ulp or two
  short of the pole, read at each pole. The six ball pairs are the
  end-to-end witness.
- `pole_band`'s other callers, `sphere_pole_slivers` and
  `sphere_chain` (PR 9479), read the same latitudes. A joint short of the
  pole lies in their band too. In `sphere_pole_slivers` that would leave a
  pole cell read whole. This was read off the code, not measured.

The three tests also need the sphere read by its record, which
`embedwalk/lune-column`'s row
`the-one-chart-reading-is-never-asked-of-the-lune-witnesses-whose-sphere-axis-is-no-point`
owns, and which its design fork settled. Whether they need PR 9479 as well was not
measured: every probe here holds it.

`crates/topo/src/injective.rs` is EMBED's ground, so the fix announces the
seam.

## Closed

2026-12-23 by PR 10055. `injective::pole_band` ends the band at every
boundary box within the canonical sheet's slack of a pole, on either side
of it, so steps 2 and 4 both read a joint there as at the pole. The
one-chart reading does so only where what it then concedes is within ε in
metres. The function serves all three readers. Run on the lune fixture,
`sphere_pole_slivers` had the same fault, in cells a few floats tall, and
`sphere_chain` read the same with the change as without it. What the
reading still concedes by an angle alone, a cluster's width, is EMBED's
`the-sphere-readers-concede-a-fixed-angle-so-on-a-large-sphere-the-concession-passes-epsilon`.
