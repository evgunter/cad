# Review of PR 11774: a spheroid face measures with any loops

Frozen head `68ea8f08d981ae4a1096374ec980068fd9fd9e9f`, change from
`08faec627991342afd9c670e70d8cdb1320fc838`. Every `file:line` below is at
the frozen head. Probes, oracles, mutants and their logs are under
`review/` on this branch.

## Verdict

**APPROVE-WITH-FIXES.**

No measure that I could produce was wrong: every enclosure of an area
held my own 50-digit reference over some 2,900 readings of sections,
holes, wedges and lenses, and every refusal was typed. What stands
against the PR is one claim of its ruling that a demonstration breaks
(M1), and that the arithmetic which makes the lane *certified* — the
remainder and the slack — is not pinned by a test (m4).

Counts: **1 MAJOR, 7 MINOR, 8 NOTE**, and 22 style findings.

## MAJOR

### M1. A sound face in the band is refused by the closed form, where the quadrature measures it (claim 5) — DEMONSTRATED

`crates/geom-brep/src/props/curved/spheroid/aslant.rs:52-67`
(`reads_by_quadrature`), `crates/geom-brep/src/props/curved/spheroid.rs:33`
("so it refuses nothing decided here"), spec
`work/ovoid/a-spheroid-face-measures-with-any-loops.md:78` ("none refuses
for standing in the band").

Failing input (probe `review_probe_the_band_refuses_nothing`,
`review/probes/probe.rs:257`, and `review_probe_the_band_in_full`, `:382`):
a prolate spheroid, a small cap beside the pole whose plane is turned from
a parallel's by a tilt that the spheroid's own metres read as nothing.

| κ | scale | d | tilt (on the sphere) | routing | closed form | quadrature |
|---|---|---|---|---|---|---|
| 10 | 1 | 0.99 | 3e-10 | closed form (f64 and Interval) | `Escalated { predicate: "geom_brep::SphereFaceRead::CircleOn", margin 2.67e-9 }` | `Ok([0.08760778930065968, 0.0876077893024634])` |
| 10 | 0.2 | 0.99 | 1e-9, 2e-9 | closed form | `Escalated` (same predicate) | `Ok` |
| 100 | 0.2 | 0.99 | 1e-10, 3e-10 | closed form | `Escalated` | `Ok` |
| 100 | 1 | 0.999999 | 1e-9 | closed form (f64) | **`SphereLoop { what: "geom_brep::SphereFaceRead::CircleOn" }`**, a hard refusal | `Ok` |

What happened: `Stretch::edge` decides "a parallel" in the face's own
metres, where the tilt is levered by the circle's small radius and is
inside the band. The sphere's reader then decides the carried circle again
(`crates/geom-brep/src/props/curved.rs:5798`) and sees about `(κ−1)·d·t`,
which for κ > 2 can stand in its band or past it. So the routing sends the
face to the closed form, and the closed form refuses it — in the last row
not by an escalation but by the hard `SphereLoop`. The sphere-side
predicate is older than this PR; what is this PR's is the routing that
relies on it and the two sentences that say it cannot happen. The author's
row `the_two_methods_meet_at_the_band`
(`crates/geom-brep/tests/a_spheroid_face_with_an_edge_aslant.rs:417`) reads
d = 0.4 at κ 1.5 and 0.1 only, where the lever is near one.

No value parted: wherever both methods answered they agreed. The
meridian's side of the band (lean 0 to 1e-5, d 0 to 1e-7) refused nothing.

## MINOR

### m1. The remainder is not the remainder of the function whose terms are summed, on a panel that straddles the series' threshold (claim 3) — BY-INSPECTION, quantified

`crates/geom-brep/src/props/quad/spheroid_rim.rs:135-150` (`kernel`,
`north`), `:198-200` (`integral`). The node's jet and the panel-wide jet
each call `at()` and each choose their branch by their own first
coefficient: `mid(s) < 0` for the hemisphere, `mag() > 0.875` for the
series beside the pole. On a panel whose node lies inside 0.875 and whose
whole reach passes it, orders 0 to 15 are the exact `G`'s and order 16 is
the truncated series', and the node's own left-out bound is discarded
(`(node, _)`, `:200`). Taylor's theorem asks for the sixteenth coefficient
of the same function. `review/probes/remainder_gap.py` bounds what is
missed: at most about 1e-21 (worst at κ = 100, section (1.2, 0.2), h = 0.1),
beside a truncation pad of 1e-19 to 1e-20 and a settled remainder near
1e-13. No enclosure is at risk today, and the proof as written does not
cover this panel.

### m2. Away from the spheroid's centre, the flux's enclosure does not hold the flux of the section an off-surface edge stands beside (claim 4) — DEMONSTRATED

`crates/geom-brep/src/props/curved/spheroid/aslant.rs:195-201` (`slack`),
`:379-381` (the flux). Failing input
(`review_probe_a_grown_section_far_from_the_origin`,
`review/probes/probe.rs:345`): the author's own row
`an_edge_within_the_band_states_its_distance` (test file `:464`), re-run on
a spheroid centred at (30, −20, 17), scale 0.2, measured about the world
origin. The flux misses in all 16 far rows, by 2e-9 to 7e-9, which is 30 to
400 times the enclosure's width; it holds in all 32 rows at the centre.
The term `anchor·(vector area)` reads the stored edge, and the slack's arm
is `2a`, with nothing for `|anchor − origin|`. A closed body's volume is
unharmed (the neighbouring face reads the same edge, and the terms
cancel), so no wrong volume follows. But the sentence in the test's doc and
in the spec (`:75`), that the enclosures hold the measures of the section
beside, is true about the spheroid's centre only, and the author's row sets
`centre: p3(0.0, 0.0, 0.0)` (`:466`). The area's slack held in every row at
every place.

### m3. The loosened row is not needed loose (claim 9) — DEMONSTRATED

`crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs:602`
(`width(got) <= 6.0 * width(want) + 64.0 * ulp`). Over the row's 128 cases
the greatest factor needed is 3.333. The row passes with 4.0 and with 3.5
and fails at 3.0. The base's own file, with its factor of 4, passes against
the head's source (see claim 10). The PR's reason for 4 → 6 does not hold
at this head.

### m4. The remainder and the slack's constants are pinned by no test (claim 11) — DEMONSTRATED

Nine of my fifteen one-replacement mutants pass every spheroid row
(`review/mutants/run.py`, logs beside it):

- **All four remainder mutants**: a panel's remainder dropped from the sum
  (m2); the series' left-out bound dropped (m4); the last jet enclosed over
  half the panel (m16); the truncation's pad zeroed (m17). These are
  `crates/geom-brep/src/props/quad/spheroid_rim.rs:100-133` and `:173-215`.
  `series.rs` has `a_panels_remainder_is_what_the_terms_miss`
  (`crates/geom-brep/src/props/quad/series.rs:156`); `spheroid_rim.rs` has
  no row of that kind, and its one test (`:236`) reads the settled sum.
- The slack's rate `4·|κ−1|` dropped from the area (m5,
  `aslant.rs:195-200`); the quadrature edge's distance from its circle
  dropped (m7); on-the-spheroid's upper bound taken from four points (m13,
  `aslant.rs:266`).
- An off-rectangle face's mean sine read as zero (m11) and the latitudes'
  fall-back in the band removed (m12),
  `crates/geom-brep/src/props/curved/spheroid.rs:422-500`.

m1, m2 and m4 were run against `geom-brep` and `sweep`; the other twelve
against `geom-brep` alone, so a `topo` or `sweep` row may yet kill m7, m11,
m12 or m13. The PR body's "20 mutants, each now failing a row" is true of
its own list, which holds no mutant of the remainder.

### m5. The stated cost is exceeded by half inside the stated range (claim 8) — DEMONSTRATED

Spec `:66-67` ("27 to 219 panels"), `aslant.rs:34-35` ("some 220 at
100:1"). `review_probe_cost` (`probe.rs:310`): a whole circle at 100:1,
section (π/2, 1e-6), takes **343 panels**; 239 at 0.01. Past the range, 423
at 300:1 and 367 at 1e-4. The cap of 1024 was never reached by a sound
face, so nothing is refused; the figures understate, and the dev-build
time I saw at the worst was 0.37 s where the spec says at most 0.3 s. The
spec measured "whole circles", which a section through the pole's
neighbourhood is.

### m6. What the cap says when it is reached names neither the cap nor a true recourse (claim 8) — BY-INSPECTION

`aslant.rs:307` raises `PropsError::QuadratureUnsupported`, whose text
(`crates/geom-brep/src/props/mod.rs:1162-1164`) is "a quadrature input is
outside the certified inventory … Recourse: re-mint a missing stored cache
…". An edge that 1024 panels do not settle is inside the inventory and has
no cache to re-mint. The constant's own comment (`aslant.rs:36`) says
"refused by its kind", which is a third account. `[loud-failure]` asks
that a refusal say what was not done. I could not reach the cap with a
sound face, so this is read and not run.

### m7. A doc promises an assertion that the test does not make — BY-INSPECTION

`crates/sweep/tests/a_cut_spheroids_body_is_measured.rs:141-142`: "The
volumes add to the ball's, and the skins, each body's area less its walls,
to the whole spheroid's." The body of
`a_bite_and_what_it_takes_are_the_whole_spheroid` (`:146`) asserts the
volumes. No assertion reads the skins. Its named mutant ("an edge's part of
the area read without its direction") is about area, which this row then
cannot catch.

## NOTE

- **n1.** `crates/geom-brep/src/props/mod.rs:11` still says the module
  reads "a spheroid face over an iso rectangle of its chart". The PR edits
  this header and leaves the sentence.
- **n2.** `crates/topo/src/props.rs:8000`: `takes_quadrature` is documented
  "Structural, on the surface and carrier kinds, never a runtime fallback",
  and `:8249` now ORs in `reads_by_quadrature`, which is a banded decision
  on the edges' places. The sentence two lines above (`:7998`) says so; the
  two sentences disagree.
- **n3.** At scale 1000 and κ ≥ 30 a thin section near the pole refuses
  `Escalated` from `on_the_spheroid` (`review_probe_large_prolate`,
  `probe.rs:564`; six of 90 rows). Its upper bound is absolute and grows
  with the size. Outside anything the PR claims, loud, and worth a row in
  the tracker.
- **n4.** Boxed surfaces at κ ≥ 10 with a box of 1e-11 (and κ = 100,
  (0.3, 0.95), 1e-13) refuse `Escalated` on-the-spheroid. Loud, and right
  to refuse; the width at which a box stops being measured is nowhere
  stated.
- **n5.** The panels are charged after they are spent (`aslant.rs:386`), so
  a session's work bound cannot stop an edge's 1024 panels part-way. At
  some 215 µs a panel that is 0.2 s in release, which may be the intent.
- **n6.** `W_PANEL = 236` (`aslant.rs:42`) rests on a timing ("some 215 µs
  in release") that no register or bench row holds; `series.rs:52`'s 66 is
  the same.
- **n7.** `crates/geom-brep/README.md` (item 7, C9) is not touched. The
  page describes mass properties in the present tense, and a new certified
  lane for a kind is the sort of thing it lists.
- **n8.** The test's `areas` literals at
  `crates/sweep/tests/a_cut_spheroids_body_is_measured.rs:73` are a copy of
  a column of `CAPS`
  (`crates/geom-brep/tests/a_spheroid_face_with_an_edge_aslant.rs:42`), so
  the oracle's numbers live in two files with one script to regenerate
  them.

## Each claim

| # | Claim | Status | What was run |
|---|---|---|---|
| 1 | The formula | **held** | Re-derived `area/a² = M·(sphere) − Σ∫(W − M·s)dφ` and the kernel `G`. Own oracle (`review/probes/oracle.py`, ∫w·L ds at 50 digits, self-checked against a 2-D integral and cap + complement = whole). 331 sections × 3 places × cap and rest; 36 holes × 3 places × 3 loop orders; 30 wedges × 3 × 2; 30 lenses with corners between two aslant edges × 3 × 2. No miss beyond the harness's own rounding, no refusal. |
| 2 | Every enclosure holds the truth | **held** | The same rows, references as adjacent `f64` pairs from 50 digits. The author's table agrees with mine to 1e-15. |
| 3 | The Taylor remainder is proved | **not settled** | Recurrences, moments, trig enclosures and division guards read and found right. One gap in the proof, m1, quantified at ≤ 1e-21. No row tests the remainder (m4). |
| 4 | An edge off the spheroid states it | **held for the area; broken for the flux away from the centre** (m2) | Constants re-derived (rate ≤ 3.5·\|κ−1\| ≤ 4·\|κ−1\|; `M ≤ max(1, κ)`; arm κ·2a). Shifted and grown caps at κ 1, 1.5, 10, 0.1, d 0.3 / 0.99 / 0.9999, both methods: the area holds in every row. Flux: 16 of 16 far rows miss. |
| 5 | Method, never meaning; none refuses for the band | **broken** (M1) | `review_probe_the_band_refuses_nothing`, `_in_full`. No two values parted. |
| 6 | The volume | **held** | Flux of caps and rests about three places; lens flux at the centre against κ × the sphere's lens (worst 0.000 ulps). See m2 for the off-surface edge. |
| 7 | Boxed inputs | **held** | `review_probe_boxed_surface`: radii and centre ± w for w = 1e-15, 1e-13, 1e-11 at κ 0.1, 1.5, 10, 100; every member's own enclosure lies inside the box's. `mid()` is read for a branch, a node and padded ends only. Caveat m1. |
| 8 | Refusal and cost, cap 1024 | **held as to refusing; the figures are broken** (m5), the message m6 | `review_probe_cost`, `review_probe_wrong_held` (a wrong or missing held pole gives the right value or `SenseContradicted`, never a wrong value), `review_probe_large_prolate`. |
| 9 | The loosened row | **broken** (m3) | The row at 3.0, 3.5, 4.0; the base's file against the head. |
| 10 | No other measure moved | **held** | The base's `a_spheroid_face_measures_its_closed_form.rs` against the head's source: 14 of 15 pass, and the one that fails is `a_face_that_is_no_iso_rectangle_refuses_by_its_kind`, which the PR means to move. Full `geom-brep` suite at the head (default filter): 4531 pass, and the one failure is `every_suite_file_is_aggregated` objecting to my own probe module. By inspection `reads_by_quadrature` is `false` off a spheroid; a spheroid rectangle at `f64` gains `+ x·0.0`; at `Interval` it widens by the slack, which the PR names; `latitudes`' escalation now falls to the edge sum. I did not dump sphere, cone, cylinder or torus measures bit for bit. |
| 11 | The tests can go red | **partly** (m4) | 15 mutants of my own: 6 killed, 9 survive. The author's oracle script and mine agree. |

## Spec deviations

Reported by the PR: a dual refuses an edge aslant (filed); the final check
does not take such a face yet (filed); the row loosened 4 → 6.

Unreported:

- "None refuses for standing in the band" (spec `:78`) does not hold (M1).
- "27 to 219 panels, at most 0.3 s in a dev build" (spec `:66-67`) does not
  hold inside 100:1 (m5).
- "The enclosures hold the measures of the section it stands beside"
  (spec `:75`, test doc `:455-459`) holds for the flux at the centre only
  (m2).
- "20 mutants, each now failing a row" (PR body) leaves out the remainder,
  which is what "certified" rests on (m4).

## Rubric

- **Idiom and structure: 3.** The lane is small and reads well, and the
  split between `spheroid.rs`, `aslant.rs` and `spheroid_rim.rs` is clear;
  but the adaptive loop, the stretch and "on the spheroid" each now exist
  twice or three times (S1 to S4), and the method is chosen by matching
  error variants (S6).
- **Test quality: 3.** The area rows are strong, independent and
  many-placed, and six of my mutants die. The remainder, the slack's rate
  and the band's far corner are untested (M1, m4), one row asserts less
  than it says (m7) and one is looser than its reason (m3).
- **Honesty of docs and comments: 3.** Most comments are exact and say
  what a constant is for. Four sentences are false as written (M1's two,
  m5's figures, m7), and two are stale (n1, n2).

## Style

Lane of `docs/prompts/reviewer-style-lane.md`. Questions exercised: Q1
(duplication), Q2 (greps of the touched area for the repo's banned and
discouraged forms: found nothing new), Q3 (names), Q4 (docs against
code), Q5 (error and refusal paths), Q6 (constants), Q7 (tests' idiom), Q8
(structure and module boundaries). The ones that matter most are marked
**(★)**.

- **S1 (★)** `crates/geom-brep/src/props/quad/spheroid_rim.rs:173-215`,
  `crates/geom-brep/src/props/quad/series.rs:92-150`. The halving loop —
  a stack of panels, a jet at the node, a jet over the panel, a remainder
  compared with a settled size, a count of panels left — is written a
  second time, with `CARRIED = 17` declared in both (`spheroid_rim.rs:34`,
  `series.rs:43`). The spec itself says "the same rule on another
  integrand". The class is a certified rule copied per integrand, and each
  copy needs its own remainder test, of which this one has none.
  Confidence: sure.
- **S2 (★)** `crates/geom-brep/src/props/quad/spheroid_rim.rs:74-98`,
  `crates/geom-brep/src/props/curved/spheroid.rs:581-613`. There are two
  functions named `mean_to_the_pole`, and `stretch_sq` stands beside
  `area_stretch_sq`; `beside_pole` (`spheroid_rim.rs:100`) restates by hand
  what `mean_stretch` computes at the pole. Three statements of one
  function `w` can drift apart, and one is a jet and one a scalar with no
  test that they agree. Confidence: likely.
- **S3 (★)** `crates/geom-brep/src/props/curved/spheroid.rs:119`
  (`stand_off`), `crates/geom-brep/src/props/curved/spheroid/aslant.rs:266`
  (`on_the_spheroid`), and the meridian's `Great` read. Three meters say
  whether an edge is on the spheroid, each with its own bound. M1 is an
  instance of what follows when two readers decide one fact in two
  metres. Confidence: sure.
- **S4** `spheroid.rs:168` (`Stretch::edge`), `aslant.rs:220`
  (`Stretch::section`). Two carry-backs of an edge to the sphere, one per
  method, with the conic's reading repeated. Confidence: likely.
- **S5** `spheroid.rs:486-540` (`measure`), `aslant.rs:379-381`. The flux
  `anchor·VA + κ·shape + slack` is written in both methods. A change to
  one (m2 would be such a change) has to be made twice. Confidence: sure.
- **S6 (★)** `aslant.rs:60-65`. The method is chosen by running
  `by.edge(e, band)` and matching on which error came back
  (`NotIsoRectangle | Escalated`), and the closed form then runs `by.edge`
  again. An error variant is being used as a classification, so a new
  variant from `edge` silently means "closed form". Confidence: sure.
- **S7** `aslant.rs:171-180` (`strip`). Where the edge is not a conic the
  strip is a silent zero and not a refusal. The caller refuses such an
  edge elsewhere, so nothing wrong is computed, but the function's own
  answer is a default on a path it says cannot happen. Confidence: likely.
- **S8** `aslant.rs:335-395` (`spheroid_face_rounds`). The function is
  generic over `T: Decide` and reads brackets throughout, and it has the
  shape of a rounds lane (`AreaRounds`, `RoundWindow`, `Accept`) while
  running one round. The class is an API shape kept for a caller's
  convenience where the body has no such structure. Confidence: unsure.
- **S9** `crates/topo/src/props/quad_lane.rs:986-1032` (`spheroid_face`),
  `:1010`. The face and its tips are read again here, and
  `face_tips(...).ok()` turns a typed error into `None` and then into a
  `Defect`. The cause is lost on the way. The same form is at `:2460`,
  older than this PR. Confidence: likely.
- **S10 (★)** `crates/geom-brep/src/props/mod.rs:1162-1164` with
  `aslant.rs:307`. A variant whose text is about an inventory and a cache
  is reused for a cap on work. The class is a refusal borrowed for its
  type and not for its message (m6). Confidence: sure.
- **S11** `aslant.rs:36`. The `work-bound: cap` marker's comment says
  "refused by its kind"; the code refuses by `QuadratureUnsupported`. A
  gate reads these markers. Confidence: sure.
- **S12** `crates/geom-brep/src/props/mod.rs:11`. A module header that the
  PR edits keeps a sentence the PR makes false (n1). Confidence: sure.
- **S13** `crates/topo/src/props.rs:7998-8000`. Two adjacent doc sentences
  disagree after the edit (n2). Confidence: sure.
- **S14** `crates/geom-brep/tests/a_spheroid_face_measures_its_closed_form.rs:801`.
  The test `a_face_with_an_edge_aslant_refuses_by_its_kind` keeps the
  name of what the PR removed for brackets; it now holds for a dual. A
  name that states the old behaviour. Confidence: likely.
- **S15** `crates/geom-brep/src/props/mod.rs:1038`. `KindUnbuilt`'s text
  for a spheroid is what a dual's user now reads for an edge aslant; it
  speaks of a kind not built, where the kind is built and the scalar is
  what lacks a lane. Confidence: unsure.
- **S16** `crates/sweep/tests/a_cut_spheroids_body_is_measured.rs:141-146`.
  A test's doc lists two assertions and its body makes one (m7). The class:
  a "Mutants:" line that the row cannot kill. Confidence: sure.
- **S17** `crates/sweep/tests/a_cut_spheroids_body_is_measured.rs:73`.
  Oracle literals copied from another crate's test table (n8).
  Confidence: sure.
- **S18** `crates/geom-brep/tests/a_spheroid_face_with_an_edge_aslant.rs:464-470`.
  A row about a place-dependent quantity (flux) runs at the centre alone,
  though `places()` (`:289`) is there for the purpose and the other rows
  use it. Confidence: sure.
- **S19** `aslant.rs:42`, `series.rs:52`. A weight constant justified by a
  timing in a comment, with no row that would notice the timing change
  (n6). Confidence: likely.
- **S20** `aslant.rs:415`, `:422`. `#[allow(clippy::disallowed_methods)]`
  in the unit test without the reason that the repo's other allows of this
  lint carry. (`allow(too_many_arguments)` at `:334` is the repo's common
  form and is not a finding.) Confidence: unsure.
- **S21** `spheroid.rs:498`. `Err(PropsError::Escalated { .. }) => None`
  turns an escalation into a fall-back to the edge sum. It is right here,
  and it is the same idiom as S6: control flow on an error's variant,
  with the escalation's margin dropped. Confidence: likely.
- **S22** `spheroid_rim.rs:137`, `:148`. Two branch tests on different
  readings of one enclosure (`mid` and `mag`), taken independently per
  call. It is what makes m1 possible. Confidence: sure.

## What was executed, and what was not

Executed, all at the frozen head with only my probe module added:

- `cargo nextest run --cargo-quiet --profile ci -p geom-brep spheroid`:
  34 passed. `-p sweep --ignore-default-filter spheroid`: 28 passed.
- The full `geom-brep` suite under the default filter: 4531 passed, 1
  failed (`every_suite_file_is_aggregated`, on my own `mod review_probe`).
- `scripts/gates/certification-doors.sh`: OK.
- Twelve probes (`review/probes/probe.rs`) against five oracle scripts of
  my own (mpmath, 50 digits), and `remainder_gap.py`.
- Fifteen mutants (`review/mutants/run.py`), each one replacement, each
  restored.
- The base's closed-form test file against the head's source.

Not executed:

- The `topo` suite, and `sweep` beyond its spheroid rows. Twelve of the
  fifteen mutants ran against `geom-brep` alone.
- A bit-for-bit comparison of sphere, cone, cylinder and torus measures
  between base and head; claim 10 rests on the base's tests and on reading.
- The other gates and lints (`work.py lint`, clippy, fmt), the release
  build, and any timing in release.
- The cap's refusal itself: no sound face of mine reached 1024 panels.
- The dual's refusal and the final check, which the brief sets aside.

Nothing was cut short by a limit or an outage. The session's context was
compacted once during the work; the checks and their results were carried
across in notes and the logs.
