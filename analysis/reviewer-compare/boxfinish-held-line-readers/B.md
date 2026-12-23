# Review of PR 10137 at d476e6996 (FULL) — verdict: APPROVE-WITH-FIXES

No reading I could build is decided wrongly at head, and every row the body names goes red as named. The fixes are four unpinned or mis-stated things (M2–M5) and one framing correction (M1). Probe and keepable rows: branch (probe branch), commit  (never-merge), `crates/topo/src/census/rv_probe.rs`.

## Findings

**M1 — MINOR, demonstrated, sure. Claim 1 is false as worded: base-decided contacts go undecided at head near a band edge.**
Search (`rv_base_against_head_crossings`, 400k pairs through `crossing_reading`, edges 1e-6..100 m, 0..1000 m out, angles 1 mrad..1.5 rad, 0/1/4 extra roundings per vertex; base = `read_through(None)`, head = `line_through`):
- decided → opposite: **0**. Pairs placed clear of every threshold (≈200k): **0 lost, 0 flipped**.
- pairs placed within 0.1 % of ε or Kε (gap, or the crossing's distance from an end): **6,258 base-decided are undecided at head** (out 0: 198; out 1000 m: 2,518), half of them under 10 mrad. Head's enclosure is up to **3.0 zeros** wide there; base's is ~1e-19 m.
- Cause: the reach now pays `miss/s` (`census.rs:7031`), and miss is the vertices' real rounding (~u·|p|), which a chord never paid. So "nothing rests on the constant, it only sets how often the held direction is taken" (`certify.rs:5069`, PR body) understates: taking the held line also widens every reach by miss/s. Base → undecided-at-head is the only direction seen (14 went the other way).

**M2 — MINOR, demonstrated, sure. `miss/s` does not bound how far the held and chord reaches part (claims 3, 4).**
Same search: the two enclosures of one reach are **disjoint in 7,220 readings** (all four reaches, never the gap), by up to 0.35 zero overall and 0.065 zero (3.7× head's own width) where the gap is within Kε. Mechanism: a tilt θ = miss/L out of the two lines' plane turns `n` by θ/s, so a gap g moves the closest point by g·θ/s², which exceeds miss/s whenever g > L·s (short edge, shallow angle). The table's "each reach: both edges' miss over s" and `reach_from_end`'s doc (`census.rs:7027`) claim the bound. No verdict flipped on it; it is uncharged and unlisted. The PR's row (`census.rs:25524`) asserts only `lo <= hi`, so it cannot see this.

**M3 — MINOR, by inspection, sure. An all-straight loop is still read on chords, and the body says otherwise.**
`point_in_loop_projected` and `carrier_loop_side` send a loop of lines only to `point_in_vertex_polygon`/`polygon_walk` (`containment.rs:1813`, `:1891`), whose boundary pass is `ray_walk::on_boundary` over the vertices (`containment.rs:729`). So "`on_boundary` … `chart_region` … is the only caller left" is wrong, and `LoopEdge::contact`'s held reading reaches only `place_off` and loops with a curved edge. Every polygon face keeps the box-wide chord on that door. Neither tracker row says so; `a-straight-edges-line-is-redrawn…` now reads "The readers are done".

**M4 — MINOR, demonstrated (mutants), sure. Unpinned (claim 10).** Each mutant run on this head; "topo" = all 5,883 `ci` tests.
| mutant | PR rows | all of topo |
|---|---|---|
| chord always / held regardless / bound ×1e6 / rounding bound dropped | certify row red (as named) | held-regardless, ×1e6, rounding-dropped: **all pass** |
| census reads chord; walk chord; ruled chord | red as named | — |
| miss uncharged; gap only; reach only; reach miss not over s; `miss = 0` | miss row red | — |
| direction not turned toward the chord | 4 PR rows pass | red, ~40 rows |
| **a tie takes the held direction** (F60's rule) | pass | **pass** |
| **`HELD_TILT` dropped** | pass | **pass** |
| `span_reach` without the miss | pass | pass (as the body says; confirmed) |
- The tie rule is what keeps the pick sound over a box (claim 2), and nothing holds it. `topo` has no row with a vertex off its line past rounding.
- Rows offered, each green at head and red with its mutant: `rv_keep_a_box_that_leaves_the_miss_open_is_read_on_its_chord` (tie), `rv_keep_a_short_edge_tilted_past_the_cap_is_read_on_its_chord` (`HELD_TILT`), `rv_keep_a_long_edge_off_past_rounding_is_read_on_its_chord` (rounding bound, a second guard).
- Not taken: the certify row's third bullet ("each vertex asked against the held line").

**M5 — MINOR, demonstrated, sure. `one_line.rs:187` "one `u` more on the ten" is derived for the on-axis part only.** A second span 0.9 zero off the first's line has its projection moved by h·θ, not D·θ²/2: measured up to **3,400× the charge** (1.3e-17 m against 3.9e-21 m; 1 µm edge 600 m out). Harmless in metres, but the sentence and `HELD_TILT`'s doc (`certify.rs:5043`) are wrong as bounds.

**N1 — NOTE, by inspection, sure (claim 5, framing correction).** There are three readings of one edge, not two: (i) `line_through`, the held direction from the first vertex (census `e`, `contact`); (ii) the chord (polygon door, `ray_crossings`, the pierce); (iii) the stored line over its own params (`meetings`' boundary `census.rs:6239`, `line_edge_hit`, `on_its_line` `census.rs:13807`). The brief's "the ruled face reads the held line" is (iii), not (i). (i) and (ii) part by miss; (iii) parts from both by up to the held share of the band's zero. That predates this PR.

**N2 — NOTE, by inspection, likely (claim 7).** The old fault was unreachable: `edge_geo` always sets both point keys. Nothing was lost. But `shared_segments` (`census.rs:2824`) no longer goes through `edge_geo`, so an edge whose `edge_sides` does not resolve is now included where `line_edges` skips it; the comment "as `line_edges` skips it" is not exact.

**N3 — NOTE, by inspection, likely (claim 8).** One point set, given `t0 ≤ t1`: the minting door refuses a reversed line span (`certify.rs` `the_minting_door_refuses_a_callers_interval`). `Line::distance_within` clamps by `max(t0).min(t1)`, so a reversed span would read every point at `t1` and say "off", silently. `line_edge_hit` (`ruled_region.rs:669`) rests on the mint; the old chord of the two ends did not.

**N4 — NOTE, measured (claim 6).** `a == b` (far out, and at the origin): tie → chord → NaN direction, length 0, miss 0, as base. A box over a zero length: NaN/`Trv`, miss 0. One ulp apart: chord. `Chord(None)` and null scaffolding take `read_through`'s chord arm; `on_segment_margin` asks the distance only past its length decision.

**N5 — NOTE, by inspection, likely (claim 2).** Holds, given the tie rule: Positive over a box needs the whole enclosure of `|(b−a)×dir|` under the bound, so a box with any width across the edge reads the chord (row above). Witness-held with box-chord, and the reverse, differ by miss, plus M2's term.

**N6 — NOTE, inferred (claim 9), unsure.** Not measured. Sources I would expect: a vertex merged onto another within the band, a joined edge keeping one piece's line, imports. The "no chord at `f64` in 1,079,422" count has nothing that takes it again (Style 9).

**N7 — NOTE.** `edge_line` (10113): read whole, nothing wrong found. `rounding_charge` at `certify.rs:5083`: marked and gate-legal, but it is a new site that decides at `f64` on a hand rounding bound, which the README's "No site holds a rounding bound" exists to shrink (Style 9).

## Style
Most important: 1, 4, 7.
1. **Q1, sure.** `on_its_line` (`census.rs:13807`) and `read_through` (`census.rs:2662`) are two "an edge read along its stored line" in one file, anchored differently (the line's own point at `t0`; the first vertex). `line_passes` (`census.rs:13867`) calls `edge_geo`, now a `choose` and a cross product, only for keys and faces, then discards its line. Class: every `EdgeGeo` constructor.
2. **Q1, sure.** `shared_segments` (`census.rs:2828-2835`) re-derives `edge_geo`'s vertex and point resolution (`:2682-2685`) by hand, to avoid the new `Decide` bound.
3. **Q1, likely.** `read_through`'s chord arm (`census.rs:2666-2673`) is `line_through`'s else arm (`certify.rs:5092-5099`) again; the shared reader lives in `census` and is borrowed by `containment` (`:1199`).
4. **Q2, sure.** `line_through`'s doc is longer than its body and argues "Nothing rests on that constant"; M1 shows what does rest on it.
5. **Q3, likely.** `certify.rs:8478` `read.miss <= 8.0 * rounding` looks always true (`miss = off.min(bound)`); the ×1e6 mutant died at `:8504`, not there.
6. **Q3, sure.** Both box rows (`containment.rs:2171`, `ruled_region_rows.rs:2513`) put the box along the edge only. A box across it, the case that must fall back, is not tried.
7. **Q3, sure.** `census.rs:25524` asserts non-empty intervals; a charge too small that leaves them non-empty passes (M2).
8. **Q4/Q5, sure.** Stale: the new row's last paragraph "Also not moved: `ruled_region.rs`'s `on_edge`…" (row file line 36), which this PR moved; `cell_region.rs:584` "a line edge: the chord between its two vertices (`LoopEdge::Chord`…)"; `containment.rs:1113` a variant still named `Chord` that holds a line. Class: every doc naming `Chord` or `on_segment`.
9. **Q6, likely.** Unscheduled: the corpus counts (`predicate-dimension-audit.md:2665`, the row, the body) with no register; "owed a re-posing" at `certify.rs:5082` with no row; M3's polygon door.
10. **Q7, likely.** `on_segment_margin(a, b, q, distance, …)` (`ray_walk.rs:682`): nothing ties the closure to the segment `a, b`; `line_edge_hit` evaluates two ends only to feed the length test.
11. **Q7, unsure.** `EdgeGeo.miss` must be remembered by each new reader that takes `p1` for a point of the line; the table in the PR body is the only list.

Questions exercised: Q1 (by reading; the `rg` prose patterns not run), Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly: `census.rs` is 26k lines and I read the touched functions and their callers, not the file.

## What I ran
- **Measured:** the base-against-head search and the `one_line` and zero-length probes above (default ε 1e-9 only); 18 env-switched mutants against the PR's four `topo` rows; 8 of them against all 5,883 `topo` `ci` tests; 9 against the certify row; my three rows under their mutants and green on the unmodified head.
- **Read:** the diff; `line_through`, `edge_line`, `anchored`, `holding_spare`; callers of `line_through`, `read_through`, `on_segment_margin`; `ee_lines_closest` and its helpers, `crossing_reading`, `span_reach`, `meetings`, `edge_crossings`, `shared_segments`, `line_passes`; `k_stats` `prove`/`choose`; `one_line.rs` module docs; "Float rounding"; "Which line is a straight edge's?"; F60; the PR body (no comments exist); both tracker rows; the style brief.
- **Not read in full:** `docs/DESIGN.md`'s four clauses (located only), ERROR-DESIGN E6 (E12's first section read), PR 10113's thread. No slow set run. No `Sym<Interval>` search: claim 2 is by inspection plus one `Interval` row.
- **Inferred:** N6.

## Ratings
- **Idiom and structure: 3.** One clear door (`line_through`), but a second "edge on its line" beside `on_its_line`, a hand copy in `shared_segments`, and a miss field each reader must remember.
- **Test quality: 3.** Named rows all die with their mutants; the tie rule, `HELD_TILT` and the across-the-edge box are unpinned, and the miss row cannot see a charge that is too small.
- **Honesty of docs and comments: 3.** The body discloses the gap and the unpinned share, and both check out; "only caller left", "nothing rests on that constant", "one `u` more" and the row's "not moved" paragraph are wrong.
