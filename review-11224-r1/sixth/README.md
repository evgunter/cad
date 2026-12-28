Probes at 32660dd42, against main e76e242cf (`instrumented-32660dd42.patch`).
`R1M=measured` leaves the first gap of a node end alone, as 4cfdc298d8 did; `R1M=samp_off` drops the pass; `R1G=1` prints each gap's length and miss in ε, a left one starred; `R1M=rate_old`, `rate_uncut` are the wrong rates.
Kinds: 5 two parabolas crossing, 7 a loop through a node (both plane x spline), 8 a rod touching a cone from inside. `SHOW=1` prints kind 8's pose.
`cmpn.txt`: head (`none`), `measured` and main, pose by pose. `off` is the least step onto both surfaces' tangent planes, or `|g|/|grad g|`; points within 30 ε of the node (kind 8) are not read.
