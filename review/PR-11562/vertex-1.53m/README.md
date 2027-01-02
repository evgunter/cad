# What stands 1.53 m apart

**The printed vertex, and a wrong root.** The root is the cone's apex, where
three rounded planes happen to cross. No curved surface or section is involved,
and main has the same fault, so it is not PR 11562's. Read at PR 11562's
`dafc1455108` and its base `c6438114eef`.

**The vertex.** `#53` of draw `t9` 193 at 8 digits is a corner of four planes.
Three of them (#83, #131, #1146) share one line, so only the fourth (#1133)
fixes the vertex along it. The file is sound: each of the three crossings that
use #1133 lands within 1e-7 m of the printed point.

**How the wrong root is taken.** At 8 digits the three planes no longer share a
line exactly. One crosses the other two's line at a sine of 7.8e-9. All three
are printed with their origin at the apex, so they cross there, 1.53 m from the
vertex.

- `topo::root_along` levers that sine by the edge's reach from the crossing it
  has just computed, not from the vertex. By my arithmetic that is over 1.53 m
  times 7.8e-9, or 1.2e-8 m, which is past the run's band (1e-8), so it reads
  as a true crossing.
- `rooted` (`build.rs`) returns the first definite root, in edge then face
  order, and does not ask whether it stands near the printed vertex. #1133 is
  never asked.
- `agree_at` then measures the root against the vertex and blames the file.

At full print the sine is 1e-16, reads as a graze, and the fourth plane answers.

**No wrong body follows.** A root beyond the file's band always refuses there.

**Flat faces are enough.** Two wedges of different angle, stacked on one corner
line and turned (`two-wedges-8-digits.step`, 11 kB): ten such bodies, nine
planes each, read by both builds with the same answers:

| Print | ε = 1e-9 | 1e-8 | 1e-6 |
|---|---|---|---|
| full digits, three declared uncertainties | 30 of 30 read | 30 | 30 |
| 8 and 7 digits: read | 0 of 20 | 0 | 13 |
| refused as a miss of 0.4 to 26 m or so | 16 | 2 | 0 |
| refused, an edge's description does not certify | 4 | 18 | 7 |

So choosing the right root changes the words, and would likely leave most of
these refused: the vertex then misses the other planes' line by the print's
rounding. That is cause C in `../../PR-11932/sound-cones.md`, here without a
curve.

**Also seen.** `t12` 56 is the same: 1.52 m, three planes at a determinant of
2e-9. The other two such misses in the cone draws are 3e-6 and 1.3e-5 m, at a
plane or cylinder on a cone near the apex; I did not look into them.

**Rows.** None names this. `an-extruded-prism-folded-just-past-the-band-does-not-re-import`
also ends at this reading, for two nearly parallel planes at full print; I did
not check whether it takes the same path. Main of 2 January still returns the
first root in `rooted`; I read that line and did not build it.
