# Build: the crossing proof's search ends (P1)

Read `briefs/_common-1222.md` on `embed/w3-briefs` first. Branch: `embed/crossing-search-ends`, cut from `origin/main`. Row: `work/embed/the-crossing-proofs-search-runs-away-in-memory-over-a-family.md`. It also takes over `work/embed/shown-to-cross-halves-a-path-without-end-where-a-familys-value-never-narrows.md`; read both in full.

**The defect.** `where_it_meets` (`crates/topo/src/injective.rs`), under `shown_to_cross`, halves a path's piece until it is decided off `psi`'s carrier, its value is within the band or no wider than the band, or its parameters stop halving. Over a family, a piece's value stays as wide as the members' spread. So the search runs to `f64`'s parameter floor in both halves at every level, and each `decide` logs an escalation in the open `k_stats` frame. Memory runs out before the ask can refuse.

**What must be true after.**
- A refusing ask refuses typed, in bounded memory and time, at every scalar.
- The interval returned still holds every parameter at which the path can meet the carrier (a superset). A too-small interval would let a crossing be told that was not.
- On every body that ends today, the answer is the same or its interval is wider only where halving gained nothing. No verdict moves from right to wrong.

**Two observations to weigh. They are not instructions.**
- The result is only the hull `(l.0, h.1)`: the low end of the first surviving piece and the high end of the last. Two descents, one for each end, find the same two numbers without visiting what lies between them.
- Halving is worth nothing once the value's width comes from the family and not from the path. The width at one parameter measures that directly. A stop that says so in terms of the value is better than a call cap. The measure branch's `CAD_WIM_CAP` is an instrument, not the cure.

Give the bound on the number of calls that your version guarantees, and state it at the function. If you find a better shape, take it and say why.

**Measure first.** Reproduce on main at least one abort under a memory cap (`ulimit -v`, 10 GB):
- the notched plate, tip `Down`, `t ∈ [0.5, 0.501]` (`embed/round-hole-notch-measure`, `round-hole-measure/instrument4.patch`);
- tip `Corner`, `t ∈ [0.5, 0.501]`, with the order-zero switch off (`embed/moving-corner-scope-measure`, `moving-corner-measure/`).
Record the calls, peak RSS and verdict before and after. Say which refusal each reads now.

**Rows owed.**
- A body row at `Sym<Interval>` that aborts or runs away on main and ends now, asserting its verdict and a bound on the work (a count, not a clock).
- A unit row on the search itself: a family value that never narrows, and a point value whose crossing sits near each end. The superset is asserted against a dense sample.
- The body-level row the older item owes: a notched or boxed body whose plane corners are read in parts through `embedded` at `Sym`. If it still cannot be `Embedded`, say what stops it.
- Mutants, each red on a committed row: the low descent returning the wrong half; the high one likewise; the stop firing one level early on a narrowing value; the stop removed.

**Checks**: topo's CI set, the `sweep` rows that reach `shown_to_cross`, clippy, fmt, the endpoint census (`geom-core` `all`; it is red on main in files that `embed/endpoint-census-1222` is fixing, so list only your own moves), and the rustdoc step for topo.

Close both rows on the branch.

**Marker**: `CROSSING SEARCH READY <head>`. Then hold the head still for review.
