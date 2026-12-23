Designer C, last result: **for klein's wall 4 at 1e-9, subtract + intersect = the bulb.**

| | volume |
|---|---|
| subtract | [2.122715802965, 2.122720795211] |
| intersect (12 faces, tier 3 passes) | [0.004039228539, 0.004039331544] |
| sum | [2.126755031504, 2.126760126755] |
| bulb on its own | 2.126757579961, inside the sum's range |

The `intersect` check and volume took 1802 s on a mostly idle machine, so my earlier 30-minute limit only just missed it. Both runs used my prototype on the 9891 + 9817 merge.

That's everything you asked for. Not done: `union` on B's build, and 1e-6 with `trim-piece-degree-pad`. Nothing is running here now, and I'm available if you need another round.
