# Delta read of PR 9599 — fix pass 1 at `2b3ac4a87bcead1c2bcebbfe4835c4275937fa96`

Read: the nine first-parent commits `23b3c470..2b3ac4a87` with main's merge
set aside, the PR body as it stands, and the PR thread (two comments, both
the lane's main-red notes; none from Ev since the first review). Merge base
with main: `0f447bee6`. No other review and no `analysis/` branch was read.

## VERDICT: APPROVE-WITH-FIXES

Every ruling of fix pass 1 is carried out and holds under execution, with
one exception to the re-ruled M3: one end site still reads a stored end as
two coordinates (D1). It is main's behaviour, not a regression, so it does
not block; but it is the class ruling (b) set out to remove, at a site the
body says is covered. The merge order (after PR 9580) stands.

## Findings

### MAJOR

**D1. One end site still reads one stored point as two coordinates.**
`crates/topo/src/census.rs:6298`, `ee_bound_backed`, lines 6308–6311:

```rust
let va = edge_vertex_at(ea, s, band, errors);
let q = ea.p0 + ea.dir.get() * s;
let sb = eb.span().line().param(q);
let vb = edge_vertex_at(eb, sb, band, errors);
```

`s` is a bound of the collinear overlap in `a`'s coordinate. Where that
bound is `b`'s stored end, `b`'s coordinate for it is taken from `q`, a
point rebuilt on `a`'s line, and compared with `eb.far()`, the stored end's
own projection. The two differ by the rebuild's rounding (an ulp of the
coordinates, and of `s`), which passes ε at the least band from a few
hundred metres and at 1e-12 past a kilometre; `pm_census_bound_end` then
escalates. The body's sentence "every reading of a span's end uses that
coordinate … `edge_vertex_at`" is true of `a`'s side only. Main reads this
site the same way (`e.len − s` there; the mutant column below), so no
verdict moved; it is the M3 class at a site the re-ruling's sweep missed,
and wider at 1e-12 than the one removed (20–745 per 100 000 against the
body's 13–69). I did not drive it through a body: the demonstration is at
the function, on the same calls `ee_bound_backed` makes. Confidence: sure
for the reading, likely for its reach to a verdict.

DEMONSTRATED. Scratch row in `census::edge_pairs_as_segments`
(`review/PR-9599/delta-scratch.diff`): `a` placed anywhere it fits in the
box, `b` on `a`'s line from 5–40 % to 50–95 % of it, no keys;
`s = on_one_line(…).b.1`, then the four lines above, 20 000 per cell.

```
cargo nextest run --profile ci -p topo -E 'test(review_9599_delta_bound_at_bs_stored_end)' --no-capture

                    head (far)                 site's len restored (main's form)
ε_min  100–300 m    19999 vertex, 1 esc        20000, 0
       300–1000 m   18807, 1193 esc            19239, 761
       1000–2048 m  12100, 7900 esc            13104, 6896
       2048–3400 m   7679, 12321 esc            7983, 12017
1e-12  ≤ 1000 m     20000, 0                   20000, 0
       1000–2048 m  19996, 4 esc               20000, 0
       2048–3400 m  19851, 149 esc             19960, 40
```

(No cell read "no vertex" silently.) A numpy replay of the same formulas
agrees (`review/PR-9599/delta-recon.py`: 3.6 % past ε_min at 300–1000 m,
44 % at 1–3.4 km, max difference 1.8e-12).

### MINOR

**D2. The pin row's 1e-12 leg cannot fail.** `crates/topo/src/census.rs:22835`,
`spans_touching_at_one_coordinate_read_a_touch`. With `len` put back for
`a`'s far end the row goes red at ε_min (below), but run at 1e-12 alone it
passes: 250 draws per bin against a rate the body gives as 13–69 per
100 000. The 1e-12 behaviour is held instead by the one fixed witness
`an_overlap_in_band_reads_the_bands_zero`, which does go red. The row's doc
and the body both say it pins 1e-12. Confidence: sure.

```
R9599_MUT=20 (EdgeGeo::far returns len)            → FAIL "786.46 m at ε 1.97e-13: read None, not a touch"
R9599_MUT=20 R9599_ONLY12=1 (skip the ε_min leg)   → PASS
R9599_MUT=26 R9599_ONLY12=1 (Span.far = len only)  → PASS
```

**D3. Five of the six end sites have no row of their own.** `len` restored
at one site at a time, full topo fast set (5356 tests) each:

```
21 edge_vertex_at            census.rs:3885   5356/5356 pass   survives
22 curved_overlap_cells cuts census.rs:4620   5356/5356        survives
23 ef_overlap_cells cuts     census.rs:4808   5356/5356        survives
24 meetings' CarrierSpan     census.rs:5078   5356/5356        survives
25 ee_overlap_midpoint clip  census.rs:5817   5356/5356        survives
26 Span.far (collinear ends) census.rs:438    2 fail: the pin row, the in-band row
```

Each site reads `far()` today (checked by reading), so nothing is wrong; but
the next edit that writes `e.len` at one of them brings M3's class back
there with every test green. Confidence: sure.

**D4. The family row's exact value takes the rounded axis as given.**
`crates/geom-core/src/one_line.rs`,
`the_readings_fit_under_the_admission_floor_to_the_box_diagonal`. The row
is the shape ruled and its doc is honest about what it compares ("the same
formula over the same `f64` points and axis read exactly"). What that leaves
out is the axis's own rounding: `d = (a1 − a0).normalize()` is a unit to
about 2u, which scales every coordinate by as much, 7.7e-13 m at the
diagonal, 0.43 of main's floor on top of the 0.542 measured. My first
review's 0.78 was against the real chord. It is harmless to a decision (a
common scale moves a gap near zero by nothing) and fits 32·u·D either way;
the body's "by the exact measure the chain fits main's floor to the
diagonal" is closer to the line than it reads. Confidence: likely.

### NOTE

**D5.** The floor row is slow-set (3.7 s here), so after this PR's own
slow-set job it runs nightly only. That is the repository's rule for a row
over 0.25 s, and the body says so.

**D6.** The body's measurement tables predate the M3 change; the body says
so. The sentence "Rows that pinned the charge … restated in-box" is stale
for profile, whose rows are main's again.

**D7.** I did not replay the 1e-6 `geom-brep … window_rows::random_near_passes_…`
seed on main `0f447bee6`: it needs a third build tree and was not cheap. The
hosted 1e-6 run on this head passed 8916/8916, and my local 1e-6 run of
topo, geom-core and profile did not meet it.

## What was ruled, checked

| Ruling | Result |
|---|---|
| **M1** floor row over the whole box, binned to 3464.2 m, exact error asserted | stands (executed): row passes, 3.68 s; bins 375/1500/2000/2500/3464.2, far end 0.75–1.0 of reach, `Dyadic` error against `ADMISSION_FLOOR`; the `Interval` enclosure is checked for containment only and its 2.048 is in the body, not a bound. Merge after 9580 stated. See D4. S3, S9: resolved (the body now says this row cannot tell the anchors apart and names the two rows that do) |
| **M2** profile keeps main's arm | stands (executed): `git diff 0f447bee6 2b3ac4a87 -- crates/profile` is `seg.rs` only, 37+/22−, all of it the local `on_one_line_charged` adapter and doc; the charge is `(n1 + n2) + n3`, main's `((0 + n1) + n2) + n3` bit for bit; `apart − noise`, `extent ∓ noise` as main's `lower_end`/`upper_end`. Rows at main's ranges (`±2e5`, `k` 10²–10⁴), three witnesses present. 17/17 `pair_contact_tests` on seeds 0x1–0x4; the contract row at effort 20 on 0x4 passes. "inside the session box" wording gone (S6, S8) |
| **M3 (b)** every end reads `t(·)` | stands for the six sites named (read), **except D1**. No site compares a norm with a projected end: the only `len` reads left outside tests are the three below |
| kept `len` uses | `EdgeAt::line` `arm: e.len` (census.rs:2965): a lever arm, a length. `pierce_inside` `t·len` (4353 pristine): a fraction of the chord, a length. `ee_lines_closest` shared-key reaches (5733): distances from an end to the shared point, 0 and the length, read only against the band, never against a projected coordinate: a length. `segment_fuzz` fraction·len: test oracle, a length |
| pin row red under `len` for `a`'s far end | stands (executed): mutants 20 and 26 red at ε_min; see D2 for 1e-12 |
| one verdict moved | stands (executed): `an_overlap_in_band_reads_the_bands_zero` has its `#[test]` and passes. topo fast set 5356/5356 at default ε; topo + geom-core + profile at 1e-6 and at 1e-12: 7559 of 7560 each, the one red main's `enclosure_mints`. Hosted on this head: default 13380/13381, 1e-6 and 1e-12 8916/8916, slow set 63/64; the two reds are main's. A change of at most two ulps of a span's length cannot carry a margin across the band's 9ε, so a move can only be into or out of the band |
| **m1** | stands (executed): mutant 10 red in `the_overlap_is_read_from_the_first_spans_start` (and the in-band row) |
| **m2** | stands (executed): mutant 7 red in `pierce_fuzz::the_crossing_is_placed_only_on_the_levers_definite_arm` (the magnitude door panics on −4e-3); mutant 8 red in the same row ("a definite negative lever: Some(−0.25)") |
| **m3** | stands (read): census misread row to 3.1 km in box plus a past-the-box companion to 10⁴ m; gap rows to the diagonal plus a companion and a fixed witness at 10⁶ m; T-junction to the face diagonal plus a companion to 2⁴⁰ |
| **m4** | stands (read): `made + n1 + n2 + n3` at `line_line`, main's order; `line_conic` unchanged from main |
| **m5, S5, n1, n2, S1, S7** | stand (read): tracker row lists what is owed now; the sine row says its bound is analytic and adds option (d); `trait Closest` gone; `pose.rs` doc corrected. S2 overtaken by `Span.far` |

## Style

Questions exercised on the delta: Q1, Q3, Q4, Q5. Q8 again not exercised
for `census.rs`.

- **(Q5)** `crates/topo/src/census.rs:372–376`, `EdgeGeo::far`'s doc: "one
  stored point reads one coordinate whichever edge's reading it enters".
  `ee_bound_backed` (6310) is a reading it enters where that does not hold
  (D1). Confidence: sure.
- **(Q3)** `crates/topo/src/census.rs:22835`: D2.
- **(Q1)** `EdgeGeo::far()` recomputes the dot at each call and `Span.far`
  stores it; `parallel_reading_rows::span` (24412 pristine region) spells
  the formula a third time. Three spellings of the one coordinate whose
  point is to be spelled once. Confidence: likely.
- **(Q4)** PR body, "Rows that pinned the charge or the span machinery are
  deleted or restated in-box": profile's are neither now (D6). Confidence: sure.

## Executed and read

Executed: 11 mutant runs (7, 8, 10, 20 on the named rows; 21–26 and a
baseline on the full topo fast set, 5356 tests each); the pin row's 1e-12
leg alone under 20 and 26; geom-core `one_line` rows with the slow one;
profile `pair_contact_tests` on four seeds; topo + geom-core + profile fast
sets at 1e-6 and 1e-12; the D1 probe, 8 cells × 20 000, twice; a numpy
replay, 5 × 200 000. Local builds carried default-off scratch switches
(`delta-scratch.diff`); the hosted run covers the pristine sha.

Read only: the hosted logs; validate's and the tracker rows' changes; m3's
rows; the router diff; editor-core, step-import and sweep were not re-run.
