# Why import refuses sound cones

5,430 of 6,835 readings of sound cone tips are refused at `bd9e0bdc29f`. Sorted
here by cause, and each refused file read again with PR 11562's build
(`dafc1455108`). Main of 2 January was not built, and its tracker was read.

**Nearly every everyday cone that fails is cured by PR 11562.** At full print
with right labels, 60 of 369 fail today, and 4 with PR 11562.

## Which everyday cone fails

A cone of radius 1 and height 3, full print, right labels, one cut:

| Cut | 1e-9 | 1e-6 | with 11562 |
|---|---|---|---|
| none; slanted base; stepped base; cut through or past the apex | reads | reads | reads |
| **round channel across the base, through the axis** | **refused** | **refused** | reads |
| the same, 0.2 off the axis | reads | reads | reads |
| hole parallel to the axis | reads | **refused** | reads |
| cross hole, level, low on the cone | reads | reads | reads |
| cross hole near the apex, or leaning | reads | **refused** | reads |

The channel is the one to have in mind: it fails at each of five prints and
both ε. The 369 random tips, refused of all, by shape: base flat 6 of 80,
stepped 11 of 64, slanted 11 of 95, **spline-cut 27 of 61**, notched 5 of 69.
Without a hole 7 of 126, with one 53 of 243.

## By cause

"Full" is full print with right labels in the 369 ordinary tips. "Near" is the
107 tips cut or drilled 1e-7 to 1e-3 from the apex, right labels, any print.
The ordinary tips at a coarser print have no column: they count in "All".

| Refusal | All | Full | Near | Labels none or both | Hole as outer | Full cured by 11562 | Row |
|---|---|---|---|---|---|---|---|
| edge's section undecided, mostly at 10.0 times the band | 2,386 | 27 | 396 | 992 | 257 | 25 | `an-edges-section-is-cut-at-the-edges-own-end-…` |
| stated outer bound is an interior ring | 937 | 0 | 0 | 0 | 937 | | right to refuse |
| ring not on the face's chart | 544 | 0 | 0 | 544 | 0 | | **none** (A) |
| boundary's winding not stated | 413 | 19 | 177 | 50 | 83 | 19 | `a-cone-cut-by-a-slot-…-refuses-its-winding` |
| ring depends on where the seam was cut | 344 | 0 | 0 | 344 | 0 | | **none** (B) |
| a bound beside the seamless one is not read | 236 | 0 | 59 | 118 | 59 | | near apex only |
| no component of cone and plane, or its start | 145 | 0 | 100 | 0 | 17 | | `an-imported-edge-on-a-pair-the-c5-table-…` |
| section builds at the file's band only | 98 | 0 | 78 | 0 | 8 | | `a-relation-the-snap-catalogue-…` |
| apex within the band of a boundary | 88 | 0 | 88 | 0 | 0 | | right to refuse in band |
| the march's exit | 60 | 7 | 4 | 26 | 0 | 7 | `an-edges-section-is-cut-at-the-edges-own-end-…` |
| knots not clamped or ordered | 52 | 0 | 22 | 20 | 10 | | none; 7 and 8 digits print knots alike |
| torus band between two tube circles | 50 | 2 | 0 | 20 | 20 | 2 | `step-import-refuses-curved-faces-…-no-seam` |
| other | 77 | 5 | 34 | 6 | 3 | 3 | |

Where a row is named, the refusal's words match it. I traced the cause only for
A and B.

## Print: what the file declares costs more than its digits

Right labels, 369 tips:

| Print | Reads today | With 11562 |
|---|---|---|
| full, run's ε declared | 309 | 365 |
| full digits, 1e-6 declared | 180 | 359 |
| 8 digits, 1e-6 declared | 167 | 312 |
| full digits, 1e-5 declared | 120 | 338 |
| 7 digits, 1e-5 declared | 112 | 282 |

## Causes with no row

I searched the words of each refusal in `work/`. Files are in `sound-cones/`.

- **A. Half a cone with a pocket in its wall, no bound stated outer**
  (`half-cone-pocket-no-outer-stated.step`, 11 kB; the same with both stated).
  `chart::image` takes every sample's azimuth, and the apex on the cut's edge
  has none, so the import cannot say which bound is outer. Refused at 1e-9 and
  1e-6, with PR 11562 too; with the right label it reads.
- **B. A cone cut 0.1 past its apex, with the same pocket, no bound stated
  outer** (`cut-past-apex-pocket-no-outer-stated.step`, 12 kB). By reading, the
  cut's hyperbola turns so fast about the axis by the apex that two samples are
  over a quarter turn apart, and `unwrap` gives up. `lifted_runs` halves such a
  step and `image` does not. Refused with PR 11562 too.
- **C. A cone with a cross hole, printed to 8 digits, run at 1e-9**
  (`cross-hole-8-digits.step`, 121 kB). Today the first cause above hides it.
  With PR 11562 the built edge's end misses the surfaces by about what the
  print rounds off, which the run's ε does not forgive ("the start-endpoint
  residual at sample 0"). With PR 11562 it reads at 1e-6. This is most of what 11562 leaves
  at 7 and 8 digits: 102 of its 144 refusals of the 369 tips.

A and B together: of 248 files that read with the right label, 93 refuse with
no bound stated outer, and the same 93 with every bound stated so, as some
writers do.

## For PR 11562's rerun

Draw `t9` file 193 (stepped base, a hole along the axis, cut through the apex)
reads at full print and, at 7 and 8 digits, is refused as a file whose
"statements miss each other by 1.53 m". The file is sound.
