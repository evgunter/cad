# The answer to C1: `EdgeThere`, `19a9f62f46..3bd492ad72`

Read at `3bd492ad72411c65755d49e9a4b1d9704b27cb43`. My probes are in
`edge-there-probes.patch`, which applies to that head. "Demonstrated" means a
probe printed it; "read" means I only read it.

**Verdict: C1 is cured as I reported it, and the change can merge.** One MINOR
(D1) and one NOTE (D2). D1 is on boundaries made by hand; I did not reach it
from a pose.

## 1. C1

- `rv_close` at my separations (0, 1.2e-16, 1e-14, 1e-12, ½ε, 2ε, 4ε): 0 of 350
  cells EMPTY, no pair certified. With any length accepted (planted): 144 EMPTY.
- At ε = 1.37e-12, 12 EMPTY and certified at `4ε`. There `½ − (½ − 4ε)` rounds to
  4.0000039ε, so that is just over the bound, not under it.
- `rv_parted`: the notch cut into `v` or into `u`, on three cylinders, three tori,
  three spheres and three cones, down to 1e-6 from a pole or an apex. One corner
  read apart: 0 of 816 EMPTY at each of 0, 1.2e-16, 1e-12, ε and 3.99ε; 504 at
  4.01ε, where the rule lets go. At ε = 1.37e-12 also 0 up to 3.99ε, and 524 at 4.01ε. Two planted faults, any
  length and a length in the chart alone, are both caught.

## 2. The length in metres

`rv_metre`: 460,317 stretches on the same twelve surfaces, two seeds, two
values of ε: from 1e-10.5 to a whole turn long, the way across from nothing to a
turn, with lines on the pole and the apex and near them. Each is compared with
the least, over nine lines across, of the greatest distance between 13 places on
the stretch. **None said longer than 4ε is not; the shortest said so is 4.0008ε.**
A length in the chart alone (planted) is wrong 2,819 times in 1,500 draws a surface.
Beside a pole or an apex and over a wide way across it often says no where it
could say yes. That is safe, and it costs only cells.

## 3. The clip

So as far as I searched. `rv_holds` with ends parted by up to 2ε and up to 4ε
each (900,000 draws): the tallest strip a clip dropped is 1.44ε. `rv_slice`,
cells across the notch on a ½ε grid of heights, one side parted or both: 3.0ε at
most, both sides at 3.99ε included. Nothing above 4ε. In `rv_holds` an empty
cell also drops strips, up to 0.5ε high, as the module's docs now say.

## 4. What it costs

- `rv_fuzz`, `rv_fuzz2`, seeds 1 and 2, draw by draw against `19a9f62f46`: 91,711
  asked, 21,965 crossing, **0 certified wrongly**; right answers 17,150 → 17,145,
  5 lost, none gained.
- `rv_holds` plain (seeds 1, 2), tall and loose: drops only inside joints. `rv_name`
  150,000 draws: 57,624 asked, 9,528 crossing, 0 wrong. `rv_tall`: 0 certified.
- `injective::presentation_rows` less the slow row and my probes: 713 of 713.

## 5. The words

C2: the pose row now says what the code does. C3: the README's two sentences do
too, and `CornerAt::of_lines` says that the concession has a depth and no length.
Two things are left, D1 and D2.

## D1, MINOR, demonstrated by hand: two vertices, each read at two places

`holds_the_edge` allows for the two readings of **one** vertex. The line that
faces the cell (`beyond`, `Behind::of`) is still taken at its own end's reading.
Where the notch's two corners part in opposite directions, the edge beyond runs
up to 8ε past the end of the edge facing the cell, and each vertex is within 4ε.

- `rv_parted`, "both corners": 0 of 816 at 1.99ε each; 301 EMPTY at 2.05ε, 364 at
  3ε and at 3.99ε. Each cell is full of the face but for the strip at its top.
- `rv_close` with `RVUP=3.9`: 48 cells EMPTY **and the pair certified**, at
  separations of ½ε, 2ε and 4ε at the other corner.
- It needs a cell whose top lies between the two sides' ends, above the notch's
  bottom, so only a few ε of heights reach it. C1 needed none of that.

Reach. A loop has one closing joint, so there one corner alone parts, and the
other holds one enclosure whose far bound is asked (read). In a pose every use
reads its own ends. I minted a notch on a sphere through `posed_use`, every
end within 0.999ε of its vertex and the bottom's circle tilted by 0.9ε: the ends
come 4.04ε to 4.09ε apart. No cell was EMPTY, **but the planted fault was not
caught there either**: the cell's ball never listed the far side. So that search
says nothing about a pose, for or against.

Cure: 8ε in place of 4ε (`RVMUT=41`) gives 0 of 816 in every row and no certified
pair, and in `rv_fuzz2` seed 2 loses none of the 4,163 right answers. Or say in
`Stretch`'s docs and in the pose row that one vertex alone is allowed for. As
written, "whichever reading of its vertices is taken" is true of the edge itself
and not of the line facing the cell.

## D2, NOTE, by inspection

`NARROWINGS`: "from a whole turn to a sixth of a degree". Six stretches are asked,
the whole and five quarterings: 360°/4⁵ = 0.35°, a third of a degree. The sixth
quarter is computed and not asked.

## Not run

The slow 60,000-face row, the sweep's reflex bodies at this head, clippy and lint.
Four probe builds and the runs above; 70 minutes in all.
