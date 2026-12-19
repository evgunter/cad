# Second delta read of PR 9599 — fix pass 2 at `7f1724af4ec97d54214dd15c9bb665d317e0d40e`

Read: the three first-parent commits `2b3ac4a87..4084fe44f` (main's merge
`7f1724af4` set aside), the PR body with its "Fix pass 2" section, the two
filed issues, and the PR thread (two comments, the lane's main-red notes,
none new). No other review and no `analysis/` branch was read.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. Every claim of fix pass 2 that I was asked to check holds under
execution. Two MINORs are worth taking before or after merge, neither
blocking: one carrier-span site was left at `t(p1)` (E1), and the ef lane's
far end has no row (E2).

A correction to my own first delta read: D3 there said of the six end sites
"each reads `far()` today, so nothing is wrong". For the carrier sites that
was wrong; fix pass 2's probe shows `t(p1)` there was worse than main, and
main's `len` is back. The rows D3 asked for are what found it.

## The five points

**1. D1(ii) — stands (executed).** `bound_vertices` (`census.rs:6305`) holds
`ee_bound_backed`'s four lines unchanged: `edge_vertex_at(ea, (s, ea.far()))`,
`q = ea.p0 + û·s`, `sb = eb.span().line().param(q)`,
`edge_vertex_at(eb, (sb, eb.far()))`; with `far` now an argument these read
what `e.far()` read inside before. `a_bound_at_bs_stored_end_reads_its_vertex_or_escalates`
(`census.rs:23117`) asserts `vb.is_some() || !errors.is_empty()` over 100 m–3.4 km
at ε_min and 1e-12: a vertex or an escalation, never a silent none. It passes
on the pinned draw and on seeds 0x9599 and 0x5d6cc33c. The issue
`an-overlaps-bound-carries-the-stored-point-it-was-read-from` names the reach
correctly: all five `Meeting::Overlap` sites and the four callers that read
only `.0` exist as described (see N2 for the line numbers). It omits
`census.rs:5499` (`if let Some(None) = collinear_overlap(..)`), which does not
destructure the overlap and is untouched by the proposed type.

**2. The carrier family — the threshold is a real pin.** The four carrier
sites and the ef lane's `edge_vertex_at` read `len`, which is main's code at
each (`e.at = (0, len)` on main). The row
`a_line_carriers_span_ends_at_its_arc_length` (`census.rs:20726`, `pushed <= 5`
of 300), with `CAD_FUZZ_SEED` overriding its pinned seed:

```
seed          len (head)   t(p1) at both   only on_edge_interior   only meetings
pinned 0x1        2            17 FAIL          17 FAIL                16 FAIL
0x9599            4            19 FAIL          17 FAIL                19 FAIL
0x5d6cc33c        2            23 FAIL          21 FAIL                23 FAIL
0x7f1724af        0            16 FAIL          15 FAIL                16 FAIL
0xdecaf           2            16 FAIL          11 FAIL                16 FAIL
```

Four of those seeds are mine. `len` reads 0–4 (mean 2), the mutant 11–23:
the nearest the two come is 4 against 11, and the threshold 5 sits in that
gap on every seed. On the pinned seed the row has a margin of 3 on the green
side and 11 on the red. Under a seed override the green margin can be as
little as 1 (0x9599 reads 4), which does not matter to the gate since the
seed is pinned. The body's "`len` leaves about one in 300" is low by about
a factor of two (N1).

**3. The retracted mechanism — gone from the PR.** Neither the body nor
`census.rs` asserts "t(p1) lands 2δ·len past p1". The body says the families
"part by up to two ulps of the length" and that the mechanism is open; the
issue quotes the retracted account only to retract it. One place still
states it as fact: `work/oneround/log.md:3124` ("**The cause:** … t(p1) lands
2δ·len past the stored point, where `len` lands δ·len past it"). That file
is the orchestrator's and came in by main's merge; it is not the lane's to
edit.

**4. D2, D3, D4, D6, Q5 — stand (executed).**

```
D2  Span.far = len, every leg drawn at 1e-12 (R9599_MUT=26 R9599_ALL12=1):
    spans_touching_at_one_coordinate_read_a_touch FAIL on 0x1, 0x9599, 0x5d6cc33c,
    0x7f1724af, 0xdecaf, 0xabc (6 of 6); same switch, no mutant: PASS
D3  ea.len at bound_vertices' a side (43): a_bound_at_as_far_end_reads_its_vertex
    FAIL on 0x9599 and 0x5d6cc33c; the b-side row stays green, as it should
D3  mutant 25, len at the midpoint clip: the_midpoint_of_a_spans_overlap_with_itself_is_its_own
    FAIL on 0x9599 and 0x5d6cc33c
```

D4's sentence is in the floor row's doc (`one_line.rs:213–217`) and in the
body. D6's sentence now excludes profile. `EdgeGeo::far`'s doc names the two
families (Q5).

**5. The cut lists' end — the argument is sound; a row is owed elsewhere
(E2).** Every other cut's parameter comes from the carrier span that ends
at `len` (`on_edge_interior_reading`'s `Hit::On`, the boundary crossings),
so ending the list at `len` compares like with like, and a point the carrier
reads as its end yields no cut. `t(p1)` at both cut lists (mutant 44) reads
the same count as head in the carrier row on all five seeds and passes the
full topo fast set, 5382 of 5382: at these rows the choice is inert, as the
lane says. What is not inert is the pairing in E2.

## Findings

### MINOR

**E1. One span of a line carrier is still ended at `t(p1)`.**
`crates/topo/src/census.rs:1588`, `distance`:
`e.line().distance_within(u, e.at())`, with `Span::at()` (line 407) returning
`(0, far)`. This is `Line::param_within` and `Line::at`, the carrier's own
parameter, so by the rule the body states it is carrier family; main ends it
at `len`, and fix pass 2 restored `len` at the other carrier spans but not
here. `Span::extent` (line 413, `edge_extent_inf` over the same carrier) is
the same case, and the body lists "the span's extent" under the projection
family. For a point at the edge's stored far end the reading is about three
times as often past ε_min as main's. I found no verdict it reaches: its one
consumer, `drop_shadows`, asks only whether the distance is past Kε, and the
worst reading (1.6e-12 at 2–3.4 km) stays under Kε_min (1.97e-12), by a
factor of 0.81. Putting `arc` there (mutant 45) passes the full fast set, so
neither spelling is pinned. Confidence: sure for the reading, likely for
"no verdict".

DEMONSTRATED. Scratch row (`review/PR-9599/delta2-scratch.diff`), 20 000
edges per cell placed anywhere they fit in the box, `u = e.p1`:

```
                 past ε_min           past 1e-12        worst
                 t(p1)   len(main)    t(p1)  len        t(p1)      len
100–300 m           0       0           0     0         1.8e-13    1.3e-13
300–1000 m        760     156           0     0         5.1e-13    3.3e-13
1000–2048 m      8317    2639           0     0         8.3e-13    6.5e-13
2048–3400 m      8742    2961         127     1         1.6e-12    1.0e-12
```

**E2. The ef lane's far end has no row.** `crates/topo/src/census.rs:4020`,
`edge_vertex_at(e, (cut.s, e.len), ..)`, with the cut lists at 4632 and 4820.
The end cut's `s` is `len` to the bit, so `far − s` is exactly zero only
while the list's end and this argument are the same number. `e.far()` at
4020 alone (mutant 46) leaves the two a couple of ulps apart, the class M3
removed, and passes the carrier row on five seeds and the full topo fast
set, 5382 of 5382. It is also the one family choice the body does not list
among what is pinned. Confidence: sure.

### NOTE

**N1.** Body and issue: "`len` leaves about one in 300". Five seeds read 0,
2, 2, 2, 4. The mutant's "2 to 12 in 100" matches (3.7–7.7 per 100 here).

**N2.** Both issues cite `census.rs` lines three short of the head
(`bound_vertices` 6302 for 6305, `Meeting::Overlap` 5199/5245/11917/12681/25087
for 5202/5248/11920/12684/25090, and so on): written before the last edit.

**N3.** The carrier row is slow-set (4 s), so after this PR's own job it runs
nightly. Fix pass 1's head, with `t(p1)` at both carrier spans, was green on
every fast set at three ε; nothing in the default set sees that choice.

**N4.** The D1 pin row can fail only on a silent "no vertex", which is what
was asked of it; it does not bound how often the escalation fires. The
issue carries the counts.

**N5.** Hosted run on `7f1724af4`: `test (kernel)` default ε 13413/13414,
1e-6 and 1e-12 8949/8949, the diff's tests 11/11, slow set 64/65; the two
reds are main's `enclosure_mints` and `offer_rows`, as the body says.

## Style

Questions exercised on the delta: Q1, Q3, Q5.

- **(Q5)** `crates/topo/src/census.rs:383–387`, `Span`'s doc, and the body's
  family list: they place `at()`/`extent()` in the projection family, while
  both are handed to the line carrier (E1). Confidence: sure.
- **(Q1)** `crates/topo/src/census.rs:407`: `Span::at()` has one caller
  left, and it is a carrier read; `Span` now carries `far` and `arc` beside
  `EdgeGeo`'s `far()` and `len`, four names for two numbers. Confidence: likely.
- **(Q3)** `crates/topo/src/census.rs:20744`: the row's threshold is a count
  on one pinned draw. It separates cleanly today (point 2), and its doc says
  what the count is; a change that moved `len`'s residual from 2 to 6 would
  read red with nothing wrong at the far end. Confidence: likely.

## Executed and read

Executed: the carrier row, 5 seeds × 6 variants; D2 on 6 seeds plus its
baseline; mutants 43 and 25 on 2 seeds each; the E1 probe, 4 × 20 000; the
full topo fast set (5382 tests) at baseline and under mutants 44, 45, 46.
Local builds carried default-off scratch switches; the hosted run covers
the pristine sha.

Read only: the hosted logs; the two issues against the head's line numbers;
D4, D6 and Q5's text; the carrier's `param`/`at` in `geom::curves`. I did
not resolve the open mechanism either.
