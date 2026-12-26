---
id: a-thin-necked-trimmed-face-loses-its-tight-volume
kind: issue
title: A trimmed face with a thin neck spends the whole budget for a wide volume, where it finished in one round before PR 10039
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
cost: M
---

Found and measured by the reviewer of PR 10211 (2026-12-24), on main alone.
Every bracket below holds the reviewer's own integration: the answers are
sound, and wide.

## Measured

A spline wall trimmed to a neck 0.02 wide in `v` that opens to a body 0.6
tall, wholly inside the wall's knot domain, through
`props::quad::trimmed_patch_face_rounds::<f64>` at ε 1e-6. Before is
`76b0517c73^1` and after is `76b0517c73`, the merge of PR 10039 (the volume
lane's spend rewritten). "Width" is the flux bracket's.

| wall | before: end, rounds, spent, width | after, budget 64M |
| --- | --- | --- |
| 0: period 2π, counts (6, 5) | Floor, 1, 734,582, 1.3e-12 | Wall, 8, 55,192,182, 3.7e-5 |
| 1: period 1.1, counts (8, 4) | Floor, 1, 4,592,750, 5.6e-13 | Floor, 1, 4,617,968, 5.6e-13 |
| 2: period 1.1, counts (8, 4) | Floor, 1, 5,991,374, 6.1e-13 | Wall, 8, 60,249,876, 3.4e-5 |
| 3: period 1.1, counts (6, 4) | Floor, 1, 5,929,624, 6.7e-13 | Wall, 8, 46,615,118, 2.8e-5 |

At a sixteenth of the budget walls 0, 2 and 3 end after with widths 9.5e-3,
0.61 and 0.47 (wall 2's flux is −2.43); before, the numbers are the same at
both budgets. What separates wall 1 has not been looked at, and no cause is
traced. A closed wall read across its seam gives the same figures as its
unrolled copy, so the cover adds nothing.

## Wall 2

Degree (2, 2), weights 1, 22 × 4 control points, flux −2.4273606088578.

- `u` knots: `0, 0, 0`, then for each of three periods `k = 0, 1, 2` of 1.1:
  `1.1k +` 0.19396801482551396, 0.33029472938562104, 0.5578377476132298,
  0.6998965802643677, 0.9542341890172403, then `1.1(k+1)` twice (three times
  at the end, 3.3).
- `v` knots: `0, 0, 0, 0.5, 1, 1, 1`.
- Rows along `u`: `A B C D E F G` three times, then `A`. Each is four points
  at `z` = 0, 1/3, 2/3, 1:

| row | (x, y) at each z |
| --- | --- |
| A | (1.2161507645544396, 0) (0.8209548700563027, 0) (0.9134850998278119, 0) (1.0637304357702368, 0) |
| B | (0.9376507518565903, 1.175776853407778) (0.632955200608406, 0.7937007170802811) (0.7042958945777964, 0.8831591177792296) (0.8201348648069309, 1.028416592002255) |
| C | (-0.3265717109198102, 1.4308041524183168) (-0.22045016482842164, 0.9658552798385523) (-0.24529721202766894, 1.0747173065214042) (-0.28564243718107796, 1.2514812874466357) |
| D | (-1.279234027216203, 0.616046639022263) (-0.8635388269230235, 0.41585838140095566) (-0.9608687155517697, 0.4627299854159233) (-1.1189074651623048, 0.5388374360164352) |
| E | (-1.2084100730675562, -0.5819396203006861) (-0.8157295653005322, -0.3928346544596347) (-0.9076708483865258, -0.43711124281444713) (-1.0569598861241802, -0.5090050542551008) |
| F | (-0.3143537042739555, -1.3772735676841827) (-0.21220247683558507, -0.9297197976966245) (-0.23611992303860646, -1.034508976300425) (-0.27495571484990367, -1.2046596976521025) |
| G | (0.953072729464361, -1.1951154016562453) (0.6433657089039272, -0.8067550815777736) (0.7158797764164416, -0.8976848461610624) (0.8336240040150642, -1.0453314375584655) |

- Trim, a closed polygon of straight chart chords, `(u, v)`: (0.99, 0.51)
  (2.09, 0.8) (2.53, 0.8) (2.53, 0.2) (2.09, 0.2) (0.99, 0.49).

## Bodies cut beside a seam: working as asked

A bulging closed wall cut 1 and 5 mm beside its seam read its volume 30 to
460 times wider since PR 10039, at ε 1e-9 (2026-12-24). It was the question
and not a loss: the driver asked for 1024 ε (1.024e-6 m of mean displacement), and
one to three rounds meet that and stop. The older, narrower figures came from
cuts at every stored knot, which weren't charged to the budget. Asked for
1e-8 m, main reads each of the six in 2 to 8 s. The volume's half width, m³:

| `d`, operation | now, at 1.024e-6 m | before PR 10039 | now, at 1e-8 m |
| --- | --- | --- | --- |
| 1 mm, subtract | 1.2e-6 | 1.4e-8 | 2.8e-8 |
| 1 mm, common | 4.1e-6 | 1.2e-8 | 2.4e-8 |
| 1 mm, unite | 4.6e-6 | 1.4e-8 | 3.0e-7 |
| 5 mm, subtract | 1.5e-6 | 5.0e-8 | 3.5e-8 |
| 5 mm, common | 1.3e-6 | 4.4e-8 | 3.1e-8 |
| 5 mm, unite | 2.3e-5 | 5.0e-8 | 4.0e-7 |

The unite's body has a volume of 56 and the area of a 6 × 3 × 3 brick, and
each of these is inside what 1e-8 m of its own area allows.

## Done when

Walls of this shape finish as they did, or the wider answer is shown to be
owed; and a row holds the rounds or the spend of one of them. None went red
when the spend moved.

## Closed (2026-12-26)

PR 10496 lets a cut of a trim curve stand on the corner that leads its cell.
The four walls end in one round again, at widths of 1.4e-12, 5.6e-13, 6.8e-13
and 6.6e-13, spending 0.6 to 3.7 million. The neck had no part in it: one
stored curve holds the trim's straight sides, and a cut landed beside each
corner. `props::quad::trimmed::corner_rows` holds the four.
