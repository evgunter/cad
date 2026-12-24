# INSTR — the plan

the instrument crates and the documents they feed

Re-scoped 2026-09-20 by INSTR's priority-seam cut
(`work/README.md`, Track size). Picked up 2026-11-10; the P0 is dispatched.

## The slate

**23.5 budget points** of dispatchable work against a ceiling of 30
(re-counted 2026-10-26 in the tracker sweep). Live rows only.

| pri | item | cost | status | title |
|---|---|---|---|---|
| P0 | `main-red-tess-lint-release-budget-gate-fires-eight-findings` | — | closed | main red: the nightly release-budget tess-lint gate fires 8 findings |
| P2 | `k-lint-dev-probe-large-k-gate-fails-on-51730-margins-once-the-sweep-runs` | M | open | k-lint (dev-probe): the large-K lint fails on crowding margins once the probe sweep runs to the end |
| P2 | `bool-pair-gap-is-eps-coupled-and-flags-74-rows-per-eps-under-k-lint` | M | open | bool_pair_gap records 24·eps on touching pairs: an eps-coupled margin off the rule (4) roster, 74 k-lint rule-2/3 flags per eps row |
| P3 | `C15` | D | open | The budget gate's per-face join has no stable face identity — the same-shape face pairs the CSV cannot tell apart |
| P3 | `baseline-census-chart-nurbs-assert-has-no-witness` | D | open | baseline_census's chart-is-nurbs assert can only red on a tag no committed blob carries |
| P3 | `baseline-census-scene-set-derivation-has-no-home` | E | open | Four spellings of the scene set in the one file that gives every other derivation one home |
| P3 | `baseline-census-test-name-encodes-a-moving-reading` | D | open | A #[test] name states a census reading a re-cut moves, and two sites quote the name |
| P3 | `baseline-census-transcription-sweep-literals-stale` | D | open | The transcription sweep's hit list certifies a sweep whose subject has moved, and nothing schedules a re-sweep |
| P3 | `c15-is-dischargeable-now-that-a-sized-scene-carries-names` | E | open | C15 is dischargeable: the canal is the first sized scene whose names separate its pairs |
| P3 | `k-lint-eps-coupled-criterion-unwritten` | D | parked | What makes a predicate eps-coupled is nowhere written, so k-lint's roster cannot be pinned against the kernel in the ADDED direction |
| P3 | `k-report-still-names-ci-yml-for-the-k-lint-row` | E | open | K-REPORT names ci.yml for the k-lint row at five sites; the row moved to nightly.yml at 49d5b2aee |
| P3 | `no-guard-reds-a-decide-name-missing-from-the-k-report` | D | open | the K-roster claim has no mechanical guard: a new decide("…") name can ship with no docs/K-REPORT.md row and nothing reds |
| P4 | `k-lint-csv-header-unpinned-against-five-producers` | E | open | k-lint's EXPECTED_HEADER is hand-copied at five producer sites with no pin in either direction |
| P4 | `k-lint-rule-1-prose-assumes-every-in-band-site-refuses` | E | open | k-lint: rule 1's prose says an indeterminate sample means the kernel refused typed; a folding site records one and does not refuse |
| P4 | `k-report-m11-reading-is-stale-and-unwatched` | E | open | the M11 addendum's corpus figures are 39% stale eight days on and nothing re-takes them; the zero-side ceiling moved 12x |
| — | `derivation-ceiling-asserts-print-percentages-to-five-decimals` | — | open | tess-meter derivations.rs: bare <= ceilings print both sides as percentages to 4-5 decimal places, which cannot show a last-bit red |

## Order

`k-lint-eps-coupled-criterion-unwritten` first. What makes a predicate
eps-coupled is nowhere written down, so every other k-lint row here is
being judged against a criterion that does not exist — including
`k-lint-rule-1-prose-assumes-every-in-band-site-refuses` and
`no-guard-reds-a-decide-name-missing-from-the-k-report`.

The `C15` family (three rows) is now dischargeable — the canal is the
first sized scene carrying names — and should be taken together rather
than one at a time; `c15-transcribes-the-sized-row-identity-split`
exists only because the first two were split.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch.

## From BUDGET (merged in 2026-12-23)

Fifteen P3 and P4 rows on `tools/tess-lint`, `tools/tess-meter` and
`docs/TESS-BUDGET.md`. `tess-lint-zero-certificate-two-meanings` first:
`worst_cert = 0` read as a certified zero where the kernel means "no
certificate" makes the instrument report a fact that is not true. Then
`tess-lint-re-cut-folds-uncompared-columns`, the same shape at the gate
level: a column that can move with nothing saying so. The doc rows are
drive-bys for whoever edits `docs/TESS-BUDGET.md` next.
