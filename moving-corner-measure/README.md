# Moving-corner scope measure (measurement only, never for main)

Branch `embed/moving-corner-scope-measure`, cut from `embed/round-hole-notch-measure`
@ `f280c02111`. `instrument5.patch` is the whole probe against that commit:
`round-hole-measure/instrument4.patch` (with its `CAD_ORDER_ZERO` switch), plus
- counts at `needs_smaller` (`NS <face> local|straddle-shared`) and at the part
  reading's undecided stop (`RUNSTOP`), and the counts printed whole;
- the cone frame's far-end read bucketed (`L8532 xw= xlo= cellw= l=`), and the
  last cells of each `depA` split;
- `CAD_WIM_CAP`: a test-only cap on `where_it_meets` at 100k calls per search,
  counted (`WIM cap`). It is a measuring device, not a cure (below);
- `scratch_notch_family` (sweep, `NOTCH_TIP/LO/HI`) and `scratch_slot_family`
  (topo, the PR 9639 reviewer's `slotted`, `SLOT_POSE/LO/HI`), each printing
  verdict, receipt and counts; `topo::scratch_take_counts`.

Gate `test` env (opt 1, LTO off, integration binaries at opt 0), ε 1e-9, budgets
40 / 65,536, `Sym<Interval>`. Each ask ran alone under a 10 GB address cap
(`one.sh`, peak RSS in `peak-rss.log`). `results.tsv` is the run of record (every
ask with `CAD_WIM_CAP`); `results-run1-uncapped.tsv` the first run, where five asks
were killed for memory. `table.md` is `classify.py results.tsv`.

## Classes (counts are attempts; the split outcome is the stop)

A pair splits at the departure either as `depA` (a face is not presented: class
(i)) or as `depB` (both presented, no separator signs: classes ii, iv, v). Within
`depB` the attempt counts name the reads: (ii) `departs`/`rates do not part`,
(iii) `RUNSTOP`, (iv) `signSide … zero_on`, (v) `signPt … held=true cv=nonzero`
(the order-zero corner value; gone with the switch), `held=false` (a graph
separator not through the vertex), `signNone … centred`, `WIM cap`.
| ask | verdict | splits | time | (i) local/straddle | (ii) rates/departs | (iii) RunCuts | (iv) Zero::Side | (v) other | top split pairs |
|---|---|---|---|---|---|---|---|---|---|
| i2-notch-Down-off | Pairs 1v1/7v1 | 65506 | 28.0s | 2671 | 0 | 0 | 64007 | centred 1640, notheld 98193, order0 373565 | 1v1/7v1 27815, 2v1/7v1 16947 |
| i2-notch-Down-on | EMBEDDED | 108 | 144.6ms | 205 | 16 | 0 | 93 | notheld 20 | 1v1/6v1 18, 1v1/7v1 18 |
| i2-notch-Corner-off | Pairs 2v1/7v1 | 65505 | 25.5s | 683 | 0 | 0 | 82427 | centred 408, notheld 83316, order0 254160, wimcap 5 | 1v1/7v1 20336, 2v1/6v1 15532 |
| i2-notch-Corner-on | EMBEDDED | 212 | 167.5ms | 251 | 88 | 0 | 283 | notheld 95 | 1v1/6v1 47, 2v1/6v1 47 |
| i2-notch-Right-off | Pairs 1v1/7v1 | 65505 | 26.9s | 6211 | 0 | 0 | 69443 | centred 11216, notheld 78409, order0 197299 | 1v1/7v1 36016, 2v1/7v1 21205 |
| i2-notch-Right-on | EMBEDDED | 176 | 143.4ms | 271 | 46 | 0 | 206 | notheld 51 | 1v1/6v1 35, 2v1/6v1 35 |
| i2-slot-p0-off | Pairs 2v1/7v1 | 65502 | 25.7s | 599 | 19397 | 0 | 59201 | centred 6, notheld 97360, order0 291965 | 2v1/6v1 32511, 2v1/8v1 11596 |
| i2-slot-p0-on | EMBEDDED | 141 | 144.3ms | 301 | 18 | 0 | 95 | notheld 17 | 1v1/7v1 22, 2v1/7v1 22 |
| i2-slot-p1-off | Pairs 2v1/7v1 | 65502 | 23.4s | 599 | 19397 | 0 | 59201 | centred 6, notheld 97360, order0 291965 | 2v1/6v1 32511, 2v1/8v1 11596 |
| i2-slot-p1-on | EMBEDDED | 141 | 211.7ms | 301 | 18 | 0 | 95 | notheld 17 | 1v1/7v1 22, 2v1/7v1 22 |
| i1-Down-0.45-0.55 | Pairs 1v1/7v1 | 65504 | 4.4s | 156900 | 0 | 0 | 35794 | centred 3808, notheld 844 | 1v1/7v1 22390, 2v1/7v1 21236 |
| i1-Down-0.4-0.6 | RunCuts 1v1/7v1 | 65504 | 30.5s | 91283 | 0 | 3 | 53300 | centred 28 | 7v1/8v1 28127, 6v1/7v1 14465 |
| i1-Down-0.45-0.5 | Pairs 2v1/7v1 | 65506 | 7.1s | 345 | 65333 | 0 | 20467 | notheld 110347 | 1v1/7v1 25298, 2v1/7v1 16466 |
| i1-Down-0.5-0.55 | EMBEDDED | 196 | 154.9ms | 361 | 25 | 0 | 169 | notheld 34 | 2v1/7v1 46, 1v1/7v1 42 |
| i1-Down-0.4-0.5 | Pairs 1v1/7v1 | 65504 | 4.9s | 132965 | 0 | 0 | 34313 | centred 9646, notheld 3799, wimcap 11 | 1v1/7v1 23723, 2v1/7v1 20907 |
| i1-Down-0.5-0.6 | Pairs 1v1/6v1 | 65504 | 3.8s | 145765 | 0 | 0 | 35729 | centred 793, notheld 3 | 1v1/7v1 20438, 2v1/7v1 20287 |
| i1-Corner-0.45-0.55 | Pairs 1v1/7v1 | 65502 | 4.3s | 109056 | 0 | 0 | 33431 | centred 9797, notheld 1110 | 1v1/6v1 26708, 2v1/6v1 22482 |
| i1-Corner-0.4-0.6 | RunCuts 1v1/6v1 | 65500 | 19.8s | 89722 | 0 | 4 | 23338 | centred 4311 | 7v1/8v1 19559, 6v1/7v1 13591 |
| i1-Corner-0.45-0.5 | Pairs 2v1/6v1 | 65505 | 3.7s | 134749 | 0 | 0 | 55356 | centred 3378, notheld 773 | 1v1/7v1 24003, 1v1/6v1 18171 |
| i1-Corner-0.5-0.55 | Pairs 2v1/6v1 | 65505 | 3.9s | 135089 | 0 | 0 | 55935 | centred 6012, notheld 1568 | 1v1/7v1 21637, 1v1/6v1 17528 |
| i1-Corner-0.4-0.5 | Pairs 1v1/6v1 | 65502 | 3.8s | 100980 | 2569 | 0 | 39860 | centred 599, notheld 213 | 1v1/6v1 20036, 2v1/6v1 15343 |
| i1-Corner-0.5-0.6 | Pairs 1v1/6v1 | 65502 | 4.2s | 126346 | 0 | 0 | 26752 | centred 14341, notheld 638 | 2v1/6v1 32270, 1v1/6v1 28491 |
| i1-Right-0.45-0.55 | Pairs 2v1/7v1 | 65504 | 15.7s | 40323 | 0 | 0 | 44135 | centred 9671, notheld 2735, wimcap 148 | 1v1/7v1 29717, 2v1/7v1 20320 |
| i1-Right-0.4-0.6 | RunCuts 2v1/7v1 | 65501 | 19.5s | 133553 | 15951 | 1 | 25421 | centred 3358, notheld 5638 | 1v1/6v1 15044, 6v1/7v1 13901 |
| i1-Right-0.45-0.5 | Pairs 2v1/7v1 | 65505 | 4.2s | 133635 | 0 | 0 | 52361 | centred 7286, notheld 1665, wimcap 4 | 1v1/7v1 33355, 2v1/7v1 19830 |
| i1-Right-0.5-0.55 | Pairs 2v1/7v1 | 65505 | 4.6s | 125541 | 5909 | 0 | 56250 | centred 11902, notheld 7392 | 1v1/7v1 32823, 2v1/7v1 25147 |
| i1-Right-0.4-0.5 | Pairs 2v1/7v1 | 65504 | 45.8s | 41729 | 0 | 0 | 46269 | centred 1843, notheld 1, wimcap 509 | 1v1/7v1 26448, 2v1/7v1 19421 |
| i1-Right-0.5-0.6 | Pairs 2v1/6v1 | 65504 | 4.3s | 142471 | 0 | 0 | 48059 | centred 2253, notheld 387, wimcap 4 | 1v1/7v1 32505, 2v1/7v1 18492 |
| d-Down-0.45-0.55 | Pairs 1v1/7v1 | 65504 | 4.4s | 156900 | 0 | 0 | 35794 | L8532 xw=1e-1 xlo=0.07 cellw=1 2, L8532 xw=1e-1 xlo=0.08 cellw=1 3, L8532 xw=1e-1 xlo=0.13 cellw=1 10, L8532 xw=1e-1 xlo=0.15 cellw=1 7, L8532 xw=1e-1 xlo=0.16 cellw=1 4, L8532 xw=1e-1 xlo=0.17 cellw=1 2, L8532 xw=1e-1 xlo=0.18 cellw=1 8, L8532 xw=1e-1 xlo=0.20 cellw=1 5, L8532 xw=1e-1 xlo=0.21 cellw=1 3, L8532 xw=1e-1 xlo=0.24 cellw=1 2, L8532 xw=1e-1 xlo=0.25 cellw=1 4, L8532 xw=1e-1 xlo=0.27 cellw=1 6, L8532 xw=1e-1 xlo=0.28 cellw=1 6, L8532 xw=1e-1 xlo=0.29 cellw=1 18, L8532 xw=1e-1 xlo=0.30 cellw=1 136, L8532 xw=1e-1 xlo=0.31 cellw=1 2, L8532 xw=1e0 xlo=-0.02 cellw=1 4, L8532 xw=1e0 xlo=-0.07 cellw=1 7, L8532 xw=1e0 xlo=-0.14 cellw=1 2, L8532 xw=1e0 xlo=-0.20 cellw=1 3, L8532 xw=1e0 xlo=-0.26 cellw=1 8, L8532 xw=1e0 xlo=-0.28 cellw=1 2, L8532 xw=1e0 xlo=-0.35 cellw=1 2, L8532 xw=1e0 xlo=-0.39 cellw=1 2, L8532 xw=1e0 xlo=-0.61 cellw=1 3875, L8532 xw=1e0 xlo=-0.64 cellw=1 6, L8532 xw=1e0 xlo=-0.77 cellw=1 2495, L8532 xw=1e0 xlo=-0.78 cellw=1 4, L8532 xw=1e0 xlo=-0.80 cellw=1 5905, L8532 xw=1e0 xlo=-0.92 cellw=1 4, L8532 xw=1e0 xlo=-0.95 cellw=1 4833, L8532 xw=1e0 xlo=-1.01 cellw=1 8876, L8532 xw=1e0 xlo=-1.20 cellw=1 2537, L8532 xw=1e0 xlo=-1.30 cellw=1 3022, L8532 xw=1e0 xlo=-1.48 cellw=1 33, L8532 xw=1e0 xlo=-1.98 cellw=1 32, L8532 xw=1e0 xlo=-3.45 cellw=1 8711, L8532 xw=1e0 xlo=-3.80 cellw=1 476, L8532 xw=1e0 xlo=-4.14 cellw=1 5678, L8532 xw=1e0 xlo=-4.48 cellw=1 476, L8532 xw=1e0 xlo=-4.83 cellw=1 2905, L8532 xw=1e0 xlo=-5.17 cellw=1 245, L8532 xw=1e0 xlo=-5.51 cellw=1 181, L8532 xw=1e0 xlo=-5.61 cellw=1 80, L8532 xw=1e0 xlo=-5.80 cellw=1 26, L8532 xw=1e0 xlo=-6.30 cellw=1 89, L8532 xw=1e0 xlo=-6.99 cellw=1 38, L8532 xw=1e0 xlo=0.02 cellw=1e 4, L8532 xw=1e0 xlo=0.05 cellw=1e 2, L8532 xw=1e0 xlo=0.06 cellw=1e 11, L8532 xw=1e0 xlo=0.07 cellw=1e 4, L8532 xw=1e0 xlo=0.08 cellw=1e 7, L8532 xw=1e0 xlo=0.09 cellw=1e 2, L8532 xw=1e0 xlo=0.10 cellw=1e 6, L8532 xw=1e0 xlo=0.12 cellw=1e 3, L8532 xw=1e0 xlo=0.15 cellw=1e 3, L8532 xw=1e0 xlo=0.16 cellw=1e 1, L8532 xw=1e0 xlo=0.18 cellw=1e 5, L8532 xw=1e0 xlo=0.20 cellw=1e 3, L8532 xw=1e0 xlo=0.21 cellw=1e 1, L8532 xw=1e1 xlo=-1.48 cellw=1 27, L8532 xw=1e1 xlo=-1.98 cellw=1 23, L8532 xw=1e1 xlo=-10.12 cellw= 27, L8532 xw=1e1 xlo=-10.62 cellw= 20, L8532 xw=1e1 xlo=-11.99 cellw= 48, L8532 xw=1e1 xlo=-14.73 cellw= 1, L8532 xw=1e1 xlo=-20.62 cellw= 13, L8532 xw=1e1 xlo=-3.35 cellw=1 25, L8532 xw=1e1 xlo=-7.67 cellw=1 58, centred 3808, notheld 844 | 1v1/7v1 22390, 2v1/7v1 21236 |
| d-Corner-0.45-0.5 | Pairs 2v1/6v1 | 65505 | 3.7s | 134749 | 0 | 0 | 55356 | L8532 xw=1e0 xlo=-0.18 cellw=1 5, L8532 xw=1e0 xlo=-0.27 cellw=1 5, L8532 xw=1e0 xlo=-0.45 cellw=1 3, L8532 xw=1e0 xlo=-0.52 cellw=1 1, L8532 xw=1e0 xlo=-0.55 cellw=1 3, L8532 xw=1e0 xlo=-0.63 cellw=1 1, L8532 xw=1e0 xlo=-0.66 cellw=1 6, L8532 xw=1e0 xlo=-0.74 cellw=1 6, centred 3378, notheld 773 | 1v1/7v1 24003, 1v1/6v1 18171 |
| d-Right-0.5-0.6 | Pairs 2v1/6v1 | 65504 | 4.3s | 142471 | 0 | 0 | 48059 | L8532 xw=1e-1 xlo=0.08 cellw=1 1, L8532 xw=1e-1 xlo=0.09 cellw=1 3, L8532 xw=1e-1 xlo=0.11 cellw=1 5, L8532 xw=1e-1 xlo=0.21 cellw=1 5, L8532 xw=1e0 xlo=-0.01 cellw=1 3, L8532 xw=1e0 xlo=-0.04 cellw=1 1, L8532 xw=1e0 xlo=-0.07 cellw=1 3, L8532 xw=1e0 xlo=-0.09 cellw=1 7, L8532 xw=1e0 xlo=-0.11 cellw=1 3, L8532 xw=1e0 xlo=-0.16 cellw=1 3, L8532 xw=1e0 xlo=-0.21 cellw=1 7, L8532 xw=1e0 xlo=-0.25 cellw=1 4, L8532 xw=1e0 xlo=-0.28 cellw=1 3, L8532 xw=1e0 xlo=-0.32 cellw=1 6, L8532 xw=1e0 xlo=-0.34 cellw=1 3, L8532 xw=1e0 xlo=-0.35 cellw=1 4, L8532 xw=1e0 xlo=-0.45 cellw=1 3, L8532 xw=1e0 xlo=-0.55 cellw=1 6, L8532 xw=1e0 xlo=-0.57 cellw=1 6, L8532 xw=1e0 xlo=-0.61 cellw=1 3, L8532 xw=1e0 xlo=-0.67 cellw=1 6, L8532 xw=1e0 xlo=-0.72 cellw=1 4, L8532 xw=1e0 xlo=-1.03 cellw=1 5, L8532 xw=1e0 xlo=-1.14 cellw=1 4, L8532 xw=1e0 xlo=-1.35 cellw=1 4, L8532 xw=1e0 xlo=0.02 cellw=1e 3, L8532 xw=1e0 xlo=0.04 cellw=1e 6, L8532 xw=1e0 xlo=0.14 cellw=1e 5, centred 2253, notheld 387, wimcap 4 | 1v1/7v1 32505, 2v1/7v1 18492 |

## Findings

**Item 2, the sibling families at `± 0.0005` / `± 0.001`** (whole family one leaf):

| family | switch off | switch on |
|---|---|---|
| notch Down `[0.5, 0.501]` | Pairs 1v1/7v1, 65,506 splits, 28.0 s | Embedded, 108 splits, 0.14 s |
| notch Corner | Pairs 2v1/7v1, 65,505, 25.5 s (uncapped: killed for memory) | Embedded, 212, 0.17 s |
| notch Right | Pairs 1v1/7v1, 65,505, 26.9 s | Embedded, 176, 0.14 s |
| slot floor pose 0 `[0.999, 1.001]` | Pairs 2v1/7v1, 65,502, 25.7 s | Embedded, 141, 0.14 s |
| slot floor pose 1 | Pairs 2v1/7v1, 65,502, 23.4 s | Embedded, 141, 0.21 s |

Off, every one stops at `depB` (65k), read by the order-zero corner value
(`signPt Linear held=true cv=nonzero`, 197k–374k attempts per ask). The slot's
`Zero::Side` Carrier failures are 59k per ask off and 95 on: with the switch on
they stop nothing.

**Item 1, the V notch at `± 0.05` and `± 0.1`, switch on**: 17 of 18 leaves refuse
(Down `[0.5, 0.55]` is Embedded, 196 splits, 0.15 s). Sixteen stop at `depA`, class
(i): 55k–78k `depA` splits against 0–10k `depB`. The face not presented is the cap
(`1v1`/`2v1`), in its two-line corner's cone frame (`present_line_corner`'s `cone`):
- Down: `positive((1 − x)·l)` (L8532, "short of the edge's far end"): `x` reads
  about one unit wide (`xw=1e0`, edge `l ≈ 1.5`) in cap cells `1e-2`–`1e-1` wide;
- Corner, Right: the frame's coordinates do not certify (`L8529`, 36k–41k on 1v1,
  23k on 2v1 per ask).
The refusing cap cells are `0.05–0.09 × 0.03–0.14` in the chart; the tip moves
`Δt` (Down, along y; Right, along x) or `√2·Δt` (Corner): 0.05–0.28. The cells
stop at or below the tip's motion, where each holds the vertex at some members
only. `needs_smaller` returns `Local` 1.1M times over the 18 asks; its
`straddle-shared` arm never fires.

The one `depB` leaf, Down `[0.45, 0.5]` (65,325 `depB`): class (ii). Every split
ends at "the corner's two axes depart, not to one side" (`signPt departs Linear
s=true t=true`, 65,333) after the switch zeroes the corner value. Its cells: cap
`0.09 × 0.13`, wall `5e-4 × 3e-4`.

(iii) RunCuts: the three `± 0.1` asks end on `RunCuts` (Down, Corner, Right
`[0.4, 0.6]`); 1–4 undecided parts per ask (`RUNSTOP Cuts`, the cap's edges
`1v1`, `15v1`, `2v1`). They are the ask's last word, not its spend: those asks
split on `depA` too.

(iv) `Zero::Side` (`signSide Carrier zero_on`): 23k–56k attempts per ask, never
the stop where `depA` dominates.

**(v) A memory runaway in the crossing proof.** Without the cap, Right
`[0.45, 0.55]` (switch on) and Corner `[0.5, 0.501]` (switch off) are killed: RSS
reaches 8.4 GB, then one 16 GiB allocation fails in `k_stats::record_escalation`,
under `where_it_meets` recursing (`injective.rs`, reached from `shown_to_cross`).
Over a family the value on a path piece never narrows below the band, so the
search halves to `f64`'s floor, and every `decide` it makes records an escalation
(`gdb-oom-backtrace.txt`). With the cap the searches give up past 100k calls
(4–509 times per ask) and the asks refuse at the pair budget. This is not a
verdict a cap can stand behind; it is a defect of its own.

## Round-hole asks 11 and 17 under restricted switches (`round-hole/`)

Each leaf is driven at depth 0: three `Sym<Interval>` gate asks (two on the
notched block, one on the tab). Verdict, splits and time per ask:

| mode | ask 11 leaf `[−0.03125, −0.0078125]` | ask 17 leaf `[−0.0078125, −0.001953125]` |
|---|---|---|
| off | Pairs 65,507 (18.1 s); Emb 12; Pairs 65,484 (17.8 s) | Pairs 65,507 (28.2 s); Emb 12; Pairs 65,484 (27.8 s) |
| S1: line plane, listed edge | Pairs 65,507 (21.5 s); Emb 12; Pairs 65,484 (21.4 s) | Pairs 65,507 (28.4 s); Emb 12; Pairs 65,484 (28.7 s) |
| S2: line plane, either edge | Emb 56 (0.09 s); Emb 12; Emb 468 (0.16 s) | Emb 60 (0.09 s); Emb 12; Emb 472 (0.15 s) |
| S3: vertex-alone plane | Emb 56 (0.09 s); Emb 12; Emb 468 (0.16 s) | Emb 60; Emb 12; Emb 472 |
| S2 ∪ S3 | the same as S2 | the same as S2 |
| all (`CAD_ORDER_ZERO`) | the same as S2 | the same as S2 |

Failing `Zero::Point` reads per refusing ask, off (ask 11; ask 17 alike):
- `about` (line plane), held, value nonzero: 25,883 with the corner presented
  off the listed edge, 94,737 off the corner's other edge;
- `vertex` (vertex-alone plane): 286,872, every one presented off an edge the
  separator does not list (it lists no edge);
- `graph`: 120,620, `held = false` (the root is not the vertex), split as above
  by presenting edge;
- no corner presented through a curve's end.

Widths (largest over the ask; `/|∇ψ|`), ask 11 / ask 17:
| arm, presenting edge | `n·(L_e − q)` | `n·(corner − L_e)` | corner value |
|---|---|---|---|
| `about`, listed | 3.3e-2 / 8.3e-3 (sample); 5.0e-2 max with S1 on | 5.5e-2 / 1.3e-2 | 7.2e-2 / 1.7e-2 |
| `about`, other edge | 5.1e-2 / 1.3e-2 | 5.5e-2 / 1.3e-2 | 7.2e-2 / 1.7e-2 |
| `vertex` (q = the stored vertex) | 3.3e-2 / 8.0e-3 | 5.0e-2 / 1.2e-2 | 5.0e-2 / 1.2e-2 |

The leaf's motion is `Δh` = 0.0234 / 0.0059. Both parts are each about one to two
motions wide, so the corner value is the sum of two independent widths even where
the corner is read off the listed edge: the line's point `L_e` against `q`, and
the cap frame's map of the chart corner against `L_e`.

## The restricted switches on the V notch and the slot (`round-hole/s-switch-*`)

`round-hole/instrument-s2.patch` (on `f4ef9708fc`: instrument5, the S modes, the
notch and slot probes). It does not carry `CAD_WIM_CAP`. Per ask: verdict, time.

| family | S1 | S2 | S3 | S2 ∪ S3 |
|---|---|---|---|---|
| notch Down `[0.5, 0.501]` | Pairs 1v1/7v1, 40.3 s | Pairs 1v1/7v1, 40.6 s | Pairs 2v1/6v1, 52.5 s | Embedded, 0.16 s |
| notch Corner | killed for memory (8.5 GB, the crossing search) | killed for memory (8.4 GB) | Pairs 1v1/6v1, 32.1 s | Embedded, 0.18 s |
| notch Right | Pairs 1v1/7v1, 36.6 s | Pairs 1v1/7v1, 31.6 s | Pairs 1v1/7v1, 40.9 s | Embedded, 0.17 s |
| slot pose 0 `[0.999, 1.001]` | Pairs 1v1/6v1, 32.1 s | Pairs 2v1/7v1, 30.9 s | Embedded, 0.18 s | Embedded, 0.16 s |
| slot pose 1 | Pairs 1v1/6v1, 29.9 s | Pairs 2v1/7v1, 40.3 s | Embedded, 0.17 s | Embedded, 0.16 s |

Failing `Zero::Point` reads per ask under S1 (`forced` marks those S1 zeroes):

| ask | `about`, listed | `about`, other edge | `vertex` (other edge) | `graph` (held = false) |
|---|---|---|---|---|
| notch Down | 30,260 (forced) | 74,056 | 286,500 | 95,817 |
| notch Right | 17,292 (forced) | 63,383 | 121,254 | 77,654 |
| slot pose 0 | 47,224 (forced; 3,251 already zero) | 62,636 (5,714 zero) | 235,574 | 93,435 |
