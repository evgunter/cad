# The lane's figures on the 864 edge rows, main against the recommended state (its claims; received 23:55Z to 23:57Z, 2026-12-11)

Main is merge-base `7e37b47ce` in a clean worktree; the state is the recommended one (double-double arm with the floor, `Interval`-ended refusal window). A meeting counts as right when it is within ε along the arc of an oracle root. Rows: `oneround/conic-distance-walk-wip-alt-probe` @ `4f7509ecc`, `r8/edge_main_pos.tsv`, `edge_LDF_pos.tsv`, `edge_cmp.py`.

- Main answers 299 rows. 215 are right: 131 with no meeting, the oracle having no root on the arc, and 84 with one root placed within ε. The other 84 are end meetings: the arc starts dm past a root (dm from 1e-5 to 1e-8, sg = +1) and main places a meeting at the arc's start, which is at most 0.103 ε from the surface.
- Main answers wrong (a crossing missed, invented, or more than ε from its root): 0.
- Of main's 299, the state refuses 2. Both are near closed100 (R 100 / r 99.9), Villarceau-like at offset −1e-7, the arc starting 1e-6 past the root (sg +1), at ε 1e-9 and 1e-12. In each the oracle has no root on the arc and main answered no meeting. The arc's start is 2.8e-14 from the surface.
- The state answers 22 of main's 299 differently. In all 22 main answers no meeting and the state answers one end meeting at the arc's start: 5 rows closed100 Villarceau-like ±1e-5 at ε 1e-8, 7 t1 Villarceau-like ±1e-7 at ε 1e-9, 10 thin Villarceau-like ±1e-6 and ±1e-7 at ε 1e-9. Each such start is within 0.103 ε of the surface. No row is answered differently in any other way.
- The state on all 864, unchanged: 229 right, 517 refused, 118 end meetings, 0 missed.
- Largest distance of an arc's start from the surface among the 118 end meetings: 1.033e-10, on t1 Villarceau-like ±1e-5 with the arc starting 1e-5 past the root, at ε 1e-8 and 1e-9 (0.103 ε at ε 1e-9). Main's 84 end meetings have the same maximum.

## The 16 point values at `f64`

The `Interval`-arm state (2,032 on v2, 2,338 on v3) was measured with the 16-point transform in double-double. Re-run with the 16 values of F and the transform at plain `f64`: v2 2,032 and 2,032, 0 of 2,982 rows differ in verdict or count, largest shift of any root 0.0; v3 2,338 and 2,338, 0 of 3,426 differ, largest shift 0.0. The lane's caveat, reasoned and not measured: `Σk⁴|Aₖ|` at `f64` carries the transform's rounding (about u·max|F| per amplitude, times up to 8⁴ in the sum) on either side of the true value, and nothing charges it.
