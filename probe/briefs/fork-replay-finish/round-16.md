# PR 8350, round 16: the counts are in (to designers A and B, the same text)

From the BOXFINISH orchestrator. Probe 3's Q6 is below, verbatim: the numbers you both said the inside of a step would be decided by, taken before either of you saw them. Its read notes (whether a payload-carrying scalar can hold the gates' certificates; what a scalar may be; whether `Carries` and escalation read only the value; the distribution of n) are still to come and will follow in one note. Nothing has come from the owner since round 15.

One fact I read myself, for you to check: `geom_core::Real` requires `Copy` (`crates/geom-core/src/real.rs`, the trait's bounds), and `Dual<T>` is `{ value: T, deriv: T }`, `Copy`.

**What I ask, in this order, and briefly (≤ 60 lines):**
1. By the thresholds you each stated before the numbers, what do these numbers decide? Say which of your earlier positions they end.
2. The text you both signed (`state-1-text.md` on `boxfinish/briefs` at `04da410a748`) sorts itself by three states, and state 1 is conditioned on "memory and time hold". On these counts, what does state 1 cost in memory and in time for the median document, the largest document and the tour's plate, at the n you expect? State what you assume about which numbers have a row and for how long, and cite where in the tree that assumption is true or would have to be made true. Mark each figure measured, computed from a measured count, or assumed.
3. Does anything in the signed text change? If a sentence does, give the sentence; if a state's condition should be worded otherwise, give the wording. If nothing changes, say so in one line.
4. What you still need from the read notes before you would call the state, if anything.

As before: do not name yourself or any model; your `For Ev` part, if your recommendation to the owner changes, leads with the decision.

---

## Probe 3, M27 Q6 (verbatim)

probe-3 M27 Q6 (a tape), sent first as asked. Branch boxfinish/probe-3 @ 600a1c0a95; summary probe/m27/q6-summary.txt.

READ. `geom_core::k_stats::Probe` (feature `probe`, k_stats.rs ~2268) is `Probe(pub f64)`: arithmetic and every `Real` fn delegate to f64 and record NOTHING; only `Decide::sign_within` records (a margin sample into the k_stats sink, when one is installed). So it records decisions, not operations. Nothing in the tree counts or traces arithmetic. It is run in production by drive.rs's K-probe (`KProbe::CertifiedMidpoints`, `evaluate::<Probe>` and `Sym<Probe>`, drive.rs ~2114-2121) and in tests (parallel_node_map_probe, assemble_one_local_battery, …).

MEASURED. Probe tree only: atomic counters on Probe's + − × ÷ neg, sqrt, transcendental (powi, sin_cos, less_sin, tan, asin, acos, atan, atan2), "other" (abs, min, max, floor, copysign, select_le_zero), "composite" (difference_dot, harmonic_belly, quartic_sign_algebra, which delegate to f64 and do their arithmetic uncounted), and sign_within. Per node: a snapshot around `eval_node` (98.8% of the counted operations land in a top-level node; the rest are outside node ops). Trigger: once per document content, from inside `evaluate_recorded`, the record's own options, serial: an f64 evaluation (timed), a Probe evaluation with counters off (timed), and one with counters on (timed, counted). Population: the M23a corpus (108 tests, editor-core + pncad), 124 distinct (document, operation count) runs; and `demo-tour certified`, 2 runs of the plate document. Result size = stored numbers in each node's value (`Probe(` occurrences in its Debug; cross-checked against float literals in the f64 Debug, equal, e.g. 270 = 270).

Dual corpus (124 runs): 649 M arithmetic ops (+/− 290 M, × 185 M, ÷ 11.7 M, neg 12.6 M, sqrt 19.7 M, transcendental 65.4 M, other 64.1 M, composite 0.37 M); 2.79 M decisions; 316,574 stored numbers in node values (2.5 MB at 8 B).
 Per document: largest 104.3 M ops / 352 k decisions / 65,738 stored numbers (57 nodes, the r2/m10_4 probe corpus doc); median 1.34 M ops / 7.6 k decisions / 1,383 stored numbers (3 nodes).
 Largest single step: an Assemble, 29.7 M ops. Per step kind (top-level nodes, ops; decisions; stored): Assemble 37 steps 168 M; 877 k; 48 k — Subtract 33: 142 M; 503 k; 62 k — Fillet 11: 122 M; 365 k; 26 k — Union 31: 93 M; 481 k; 19 k — Extrude 173: 45 M; 311 k; 42 k — Place 308: 18 M; 13 k; 100 k — Intersect 2: 15 M — Split 7: 11 M — Revolve 23: 8.0 M — Loft 4: 7.7 M — Shell 3: 3.1 M — HollowTube 3: 2.9 M — Tube 5: 1.8 M — InstantiatePart 44: 1.1 M — Chamfer 1: 1.0 M — Mirror 1: 0.29 M — Measure 29: 0.27 M — Profile 205: 0.20 M — Assertion 12: 20.
Tour (plate, larger run): 6.13 M ops, 20.3 k decisions, 3,199 stored numbers, 13 nodes; largest step a Subtract, 3.04 M ops.

TAPE BYTES (ops × bytes/op) beside the stored numbers ×8:
 corpus total: 10.4 GB at 16 B, 15.6 GB at 24, 20.8 GB at 32, vs 2.5 MB.
 largest document: 1.67 / 2.50 / 3.34 GB vs 526 KB. Median document: 21 / 32 / 43 MB vs 11 KB.
 tour plate: 98 / 147 / 196 MB vs 25.6 KB.
 Median ratio tape(16 B) : stored numbers(8 B) per document ≈ 2,600 : 1 (tour 2,575).

SLOWDOWN (wall time, opt-level 1, serial): corpus Σ f64 2.31 s; Probe, counters off 3.29 s (1.43×); counters on 6.59 s (2.86× f64, 2.0× Probe). Tour: 1.56× and 3.10×. So a recording floor is ~2× the wrapper even with one relaxed atomic increment per op, before writing anything.

WHAT A COUNT CANNOT SEE: (1) the inside of libm calls (each sin_cos/atan2/powi counts 1) and of the three composite fns (Probe's difference_dot / harmonic_belly / quartic_sign_algebra run `<f64 as Real>`'s plain-f64 bodies, 373 k calls); (2) arithmetic on plain f64 outside the scalar: every `Bounds::lo()/hi()` read followed by f64 math, the band and margin arithmetic inside f64's own `sign_within` (counted as one decision), `Tol`/`Band` construction, `from_f64`/`from_computed` literals (not ops); (3) the interval backend (never reached at Probe; a Dual<Interval> tape would add its own); (4) the dual's own tangent arithmetic (a tape replays only value ops; the forward-mode cost is per op on top). Counts are at Probe = f64 decisions bit for bit, so a step's op count is its f64 build's.
