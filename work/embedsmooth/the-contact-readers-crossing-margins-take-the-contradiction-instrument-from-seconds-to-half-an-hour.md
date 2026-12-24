---
id: the-contact-readers-crossing-margins-take-the-contradiction-instrument-from-seconds-to-half-an-hour
kind: issue
title: Since the whole-edge contact reader (PR 9514) the contradiction instrument spends half an hour on documents it read in seconds, and its corpus row is killed at the nightly's 30-minute end
status: closed
opened: 2026-12-22
priority: P1
cost: M
closed: 2026-12-23
pr: 10178
branch: embedsmooth/contact-asks-the-tier-once
---

Found by GREEN lane D on 2026-12-22, sorting nightlies 50735113468 and 50980679397.

## Measured

`editor-core::all contradiction_corpus::the_measured_documents_contradict_nothing_at_sym_interval` (`crates/editor-core/tests/contradiction_corpus.rs:111`), default ε, `editor-core`'s `all` built at opt-level 1 with the test crate at 0:

| main at | | time |
|---|---|---|
| `b972cd0bff` | before PR 9104 | 9.6 s |
| `48ce8e0285` | the first parent of PR 9514's merge | 14.2 s |
| `cee484d9fd` | PR 9514's merge | stopped at 60 s |
| `1850e96bc` | three kernel merges later | stopped at 40 s |

The nightly read 4 to 12 s on every night from 12-11 to 12-20, 1272 s on 12-21 and the 1800 s end on 12-22; at ε 1e-12, 6 s on 12-20 and about 1725 s on both nights since. On 12-22 it had read four documents of the corpus (`two_hole_plate`, `r1_annulus`, `r2_link`, `r2_filleted_bracket`) when it was killed. No contradiction was found where it finished.

A second row that asks the same instrument moved with it: `m10_sym_profile_interval::the_plates_largest_form_is_under_the_growth_guard`, 1 to 2 s before and 164 to 266 s since.

A third: `sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling` at ε 1e-12 passes in 11 s at `48ce8e0285` and was stopped unfinished at 600 s at `cee484d9fd` and on main `404d79063d` (2026-12-23), holding under 0.3 GB throughout. At the head of the open PR 9707 (`a3bea73aa7`) it was stopped at 600 s too. Five stack samples there stand in `contradiction::check`, in the squarefree step of a form's reduction (`gcd::brown`).

## Where the time goes

Three stack samples on main `4a8d1258f4` stand in `geom_core::sym::contradiction::check` (`crates/geom-core/src/sym/contradiction.rs:124`) under `ladder` and `walk`, multiplying and reducing forms (`Poly::mul`, `Form::reduced`, `gcd::squarefree`). The instrument asks the symbolic tier about every margin the numbers decided definite. PR 9514 decides an edge's crossing over the whole edge, a definite margin at every crease, and the forms of those margins (a triple product of two normal fields and a tangent, over a folded arm) are inferred to be what it now walks; which predicate is the dear one was not read off. The drive never walks these definite margins. It does walk the reader's touches, in the build, and pays for them in memory: `work/embedsmooth/a-touch-asked-of-the-symbolic-tier-per-piece-grows-a-fillets-build-past-ten-gigabytes.md`.

## Fix

Name the dear margin (`counts` by predicate, or the profile's `Instrument` origin), then either give the tier a spelling of it that stays small, or withhold it from the instrument with the reason, as the growth guard's withheld margins are. The row is a gating slow row: it is not trimmed or ignored, and it is held here until then.

Reproduce: `cargo nextest run -p editor-core --ignore-default-filter -E 'test(=m10_sym_profile_interval::the_plates_largest_form_is_under_the_growth_guard)'` (the quicker of the two).

## 2026-12-23: read from the pull-request job (VIGIL, `vigil/gate-long-pole`)

In six of the last seven `sym instrument` jobs of pull requests, the two rows
take 630 to 1,060 and 820 to 1,330 seconds; in the seventh, whose branch was
older, 10 and 8. PR 9964 cuts the job's build to 650 to 950 seconds, so these two
rows are now most of the job, and it is the longest job of any run that has it.

## Closed

Closed by PR 10178. Timed per decision on the plate row, the dear margin was the definite **touch** at each crease: 75 of them took 224 s of a 240 s run. The crossings, asked after it, found its forms in the memo; with the touches out of the way they cost as much.

Both are bounds over a piece, so they are decided as bounds (`Margin::hull_bound`), and the instrument counts them (`Report::hull_bounds`) and does not walk them. The reason is on that field. CPU time on one box: `48ce8e0285`, and the PR at `f2cb455816`, where another test ran beside it:

| row | before | after |
|---|---|---|
| `the_measured_documents_contradict_nothing_at_sym_interval` | 25.2 s | 30.0 s |
| `the_plates_largest_form_is_under_the_growth_guard` | 5.4 s | 7.3 s |
| `sym11_the_exact_channel_never_contradicts_past_the_ceiling`, ε 1e-12 | 18.9 s | 26.3 s |
