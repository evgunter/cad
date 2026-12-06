M28 INTERIM (probe lane, branch boxfinish/probe-read-cost @ first push; --release, single-threaded drive, leaf times medians of 3 except where marked)

Family built through the public API: a plate with N holes on a pitch-1 grid, every radius one parameter r (0.25 ±0.05), extruded by a parameter depth (0.5 ±0.05). 2 params; drive with a 2-leaf budget (3 leaves: root and halves; all bisect at budget, so every leaf builds the whole body). "On" = the first-order reading answering undecided AND invalid asks (M17=/dev/null M22_ON=1 M22B_ON=1 M16_VALUES=1).

Q1, per read (MEASURED): a read's time follows the per-leaf memo's MISSES, not its reach: ~1.2 µs per newly enclosed node (log-log slope 0.89 at N=4, 1.01 at N=16); a read served wholly from the memo costs 1–1.7 µs. Reach per read: median 300–700 nodes, tail 15k (N=4) / 57–64k (N=16); depth ≤ 242; params always 2. The per-leaf memo already shares a lot: summed reach / distinct nodes reached = 24x at N=4, 4.9x at N=16 (so without it reading would cost that factor more).

Q2, growth with N = 4 / 16 / 64 (MEASURED; N=64 one rep so far):
- leaf, reading off: 0.74 / 6.65 / 101 s  (16→64 slope 1.96: quadratic)
- leaf, reading on:  1.27 / 14.4 / 214 s
- the reading's own time a leaf: 0.11 / 1.26 / 19.0 s (slope 1.96 at the tail)
- reads a leaf: 91 / 372 / 1,473 (linear); time per read 1.2 / 3.4 / 12.9 ms
- session graph a leaf: 0.34M / 1.94M / 19.3M nodes (off); RSS 0.27 / 1.1 / 6.7 GB off, 0.32 / 1.5 / 9.8 GB on. At N=64 the reading's memo holds 12.9M of 19.4M nodes: the reads together touch two thirds of the leaf's graph.

What grows fastest: ONE read kind, side_at_infinity_denom on an INVALID margin: reads ∝ N (8→32 a leaf), reach ∝ N (15k→57k), each read mostly new nodes (6k→24k misses) → N² a leaf (51 ms → 980 ms, 77 % of the reading at N=16), and every one of those reads DECLINES (poison). The per-hole reads (props_chart_*, props_face_extent) keep a constant reach (~300–660) and grow linearly. So a read's cost follows the size of the FACE it is cast at (the plate's cap carries all N loops), not the history.

The quadratic is today's, not the reading's: with the reading off the leaf (and its symbolic graph) is already ~N² at the tail. A caution I have not yet separated: "on" costs +94 s a leaf at N=64 beyond the reading's own 19 s; arms isolating the prototype's side channels (value table, M17 mode) run next. The chain family (each hole centre = previous + pitch) fails the root leaf at ±0.05 in both arms (carrier_endpoint_start invalid, then dihedral_sign wide) and is cheap and meaningless there; re-running it at ±1e-3, where N=4 certifies whole.
