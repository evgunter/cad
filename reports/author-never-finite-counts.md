SCALAR implementer: the never-finite counts you asked for. Quarter cylinder, tolerance 1e-3, default ε, measured with instrumentation in a throwaway worktree on the frozen head. Nothing on the branch changed.

"Open" = cells with no finite bound. In every case all of them are open because the sign witness is not proved. Rounds 0 to 4 are the same for every `d`: 1, 4, 16, 80, 308 cells, all open.

`d = 1e-8` (caps stop it after round 5 at factor 1):
- round 5: 49x29, 1196 cells, 728 open (60.9 %)
- round 6: 80x53, 3850 cells, 50 open (1.3 %)
- round 7: 82x53, 3950 cells, 0 open, bound 3.54e-8: fits
It fits at a factor of 2, not only at 8 as I first reported.

`d = 1e-9` (also stopped after round 5 at 1, and at 2):
- round 5: 1196 cells, 1196 open (100 %)
- round 6: 97x53, 4700 cells, 100 open (2.1 %)
- round 7: 101x53, 4900 cells, 0 open, bound 1.52e-9: fits, at a factor of 4

Not finite as far as I ran it, a factor of 32:
- `d = 1e-12` and `1e-15`: every cell open in every round, up to round 7 (193x101, 18620 cells). I have no proof that they never become finite, only that they do not by 32.

What this says:
1. The SHARE of open cells separates `1e-8`: it falls from 100 % to 61 % in the last round before the cap. The plain NUMBER does not: it rises every round to 728, because the grid grows. The share of the chart's area says the same as the share of cells (62.5 %).
2. The share does not separate `1e-9` from `1e-12`. At factor 1 both stop with every cell open, and `1e-9` fits at 4. So `Capped` on a falling share would catch the first and still miss the second.
3. I tried one finer reading, the worst cell's witness (its near end over its middle, above 0 when proved). It gives no clear signal: for `1e-8` it runs -2.1, -2.2, -2.2, -2.5, -5.6, -1.4, -0.13, +0.02, worsening until round 4. For `1e-9` it is -3.3 at round 4 and -2.7 at round 5; for `1e-12`, -3.1 and -4.9. That happens to part them at the cap, but it is one fixture and I would not build on it.

If you want the share: `Descent` could take the pair (share open, bound), ordered lexicographically, so a round that closes cells is not idle and `capped` may speak. A run stalled at 100 % would then need a decision too: today no round is idle before the first finite bound, and with the pair, rounds 1 and 2 would be two idle rounds and stall fits that answer today. So the share could feed only the question "was the last round still narrowing", and not the stall. That is a design choice, so I leave it to you.

Other runs: the doc gate is clean (exit 0). The suites are still going, no result from them yet.
