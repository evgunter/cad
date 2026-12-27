---
id: a-rounded-rim-that-crosses-its-cap-is-refused-as-a-file-that-misses-by-the-edges-length
kind: issue
title: A rounded loft whose end rows stand 1e-7 m off its cap is not read, though rows moved into the cap read
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Found by the survey of our own bodies, written to STEP with every real cut to 7
or 8 significant digits, stated at 1e-6 m and read at ε = 1e-9. The files are
good to what they state, and the refusal said that they are not.

## What it said

For `loft` 1 of seed 1 at 7 digits:

```
entity #15: the file's statements miss each other by at least 0.262225494378437 m
(step_import::Reading::EdgeOnDescription), past the band it is read at (its
declared coincidence distance ε_in = 1e-6 m). Recourse: re-export the file
```

The edge is a cap's rim. Its wall's end row has its three poles
−1.7e-7, +1.4e-7 and +4.8e-8 m off the cap's plane, so the file agrees with
itself to 2e-7 m.

## Why

The rounded rim crosses its cap. Along part of it the wall runs past the cap,
and along the rest the wall stops short. `spline_pair`
(`crates/step-import/src/build.rs`) takes the wall's row only where the cap
holds it at the run's band, and here it does not. It then asks for the section
of the plane and the wall, which exists only along the first part.
`on_description` holds the printed rim against that short piece, and the miss it
reports is how far the rim stands from that piece. This is read off the code and
the poles below; the section itself was not printed.

Measured on the rims' poles, each off its cap's plane:

| file | poles off the cap, m | said |
|---|---|---|
| `loft` 1, 7 digits | −1.7e-7, +1.4e-7, +4.8e-8 | a miss of 0.26 m |
| `loft` 15, 7 digits | −3.8e-9, +2.7e-9, +2.7e-9 | a miss of 0.010 m |
| `spline-sweep` 2, 8 digits | −3.0e-9, +4.3e-9, −2.2e-9 | a miss of 0.0099 m |
| `loft` 1, 8 digits | −4.9e-8, −3.7e-8, −2.8e-8 (all short) | the built body is refused |

## How many, and since when

33 of the survey's rounded files at ε = 1e-9 said a miss of more than 0.1 mm,
and none did on `eb0950bb039`. None of them came back there either: they were
refused by the body's own check, by the edge's certificate or for a section not
built. So nothing that read is lost, and what changed is that the file is
blamed, by a number that is not the file's. None of it is seen at ε = 1e-6,
where the cap holds the row.

**Since PR 11760** (`e70c7683a1c`), on the five files tried there. Before it a
rational rim was taken as the wall's row at the file's band, ahead of the
section. That PR took the section first on purpose: it is what reads a wall that
runs past its cap along the whole rim (96 files of 96 in its measurement), so
going back is no cure. Main at `fda858234c6` still said it.

## What the refusal says now

`rim_off_its_cap` (`crates/step-import/src/build.rs`) asks, of a rim refused as
a miss from the section, how far it is off its wall's nearest end row and off
the cap. Within the file's distance of both, the refusal is that this run does
not build the edge, with those distances. Past it, the file is told that it
misses, by the less of what is proved. The file is told no distance that no two
of its statements are apart by
(`crates/step-import/tests/a_rounded_rim_is_told_how_far_it_is_off.rs`).

## Can such a rim be read?

Looked at on `fda858234c6`, at ε = 1e-9, with files printed to 7 and 8 digits.

**As the row, at the run's ε: no.** The row is 1e-8 to 7e-7 m off the cap. The
at-rest gate holds a flat face's corners and boundary to its plane within ε, and
refuses (`PlanarFaceResidual`). `loft` 1 at 8 digits shows it: its row lies
wholly short of the cap, so import takes it, and the gate says no.

**With the row moved into the cap: yes, as far as the caps go.** A native loft's
rim is the wall's row and lies in the cap. The file says so too, to within ε_in.
So each file's text was edited: the control points of every wall's end row that
stands within 1e-6 m of its cap were moved along the cap's normal onto it, and
nothing else was. That is at most 7.4e-7 m in the first line below.

| files | as printed | with the rows moved |
|---|---|---|
| lofts and sweeps told the false miss | 25 refused | 25 refused, none for its cap |
| every rounded loft and sweep that refuses with such a row | 201 refused | **76 come back**, at the native volume to 1e-6 of it, and 125 refuse |

Only files whose unrounded print comes back were tried, so that there is a volume
to compare: 25 of the 31 lofts and sweeps among the 33.

Of those 125, 98 pass every edge and refuse at the gate for a seam between two
walls: `SliverDihedral` or `MixedDihedral`. Those walls are smooth across the
seam in the native body, and the rounding leaves an angle that reads between
smooth and creased at ε. That is the second thing in the way, and it is another
relation: two spline walls tangent along a side. The other 27 stop earlier, for
several reasons that were not followed.

**With the wall continued past its end:** not tried. The rim is then the section
of the plane and the longer wall, which stands within ε of both. But each seam
ending there must be continued as well and its vertex found again. The edge would
be a section where the native one is a row, and `[edges]` has an imported copy
carry the native description. The kernel has no such continuation of a net. The
move does the same with less.

**The rule that is missing.** `[import]` step 3 makes a relation *between
surfaces* exact from a closed catalogue: tangent, coaxial, axis-normal, two
records of one locus. That a wall's end row lies in its cap is none of those. The
one move of a net that step 3 names is of a side whose control points read one
point. So reading these files takes a new entry: *a spline wall's end row that
reads in its cap's plane is moved into it*, reported like every other move, and
by no more than O(ε_in). It has to say:

- what moves: the row and not the plane, since the plane may cap several walls;
- a corner that two caps hold, or a cap and a flat side: it moves onto the line
  where they meet, solved with the rest of its class;
- that two walls sharing a seam move their common corner alike, bit for bit.

It is a change to a ratified list, so it is Ev's to say.

## Done when

A rounded loft with sharp corners comes back, its walls' end rows in its caps and
the move reported. The smooth seams are a relation of their own and want a row of
their own if the first is agreed.
