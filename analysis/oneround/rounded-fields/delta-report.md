# Confirming read of `13057d6257` (PR 8247, `oneround/rounded-fields`)

The fix pass for the review of record (`review-report.md`, at `4e7fd6af7`).
Read: the lane's own commits `27314791c9`, `fcc28aa28d`, `13057d6257` (the
two merges of main between them were not read), the PR body, the two rows.

## Verdict: APPROVE

Every MINOR of the review is closed or scheduled, each claim Z1 to Z6 I
tested held, and none of my 18 mutants survives. What follows is NOTE and
style only.

## Executed, and only read

**Executed.** One env-switched build of the head with 18 mutants of my own
(`review/confirming-read-mutants.py`), each over the `ci` profile of
`geom-core`, `geom` and `geom-brep` (4,789 tests; the unmutated run passes
all). The revised gate, its self-test, and 11 plants against it, on a clean
worktree of the head. The hosted run's conclusion by API (success, on this
sha).

**Only read.** The diffs, the body, both rows. I did NOT re-run the decision
differential, `topo` or `sweep`, or any slow row on this head; "no bit moved
at either cut" below is by reading.

## The claims

**Z1, holds. DEMONSTRATED, sure.** With `Neg` put back to `0 − value`, three
rows go red and only those: `running::tests::a_negation_is_the_plain_negation_to_the_bit`,
`conic::tests::the_running_offsets_are_the_plain_ones_to_the_bit`,
`implicit::conic_tests::an_anchored_points_running_bound_holds_against_its_exact_sum`.
I found no other shadow in `running` whose value is not the plain
expression's; `doubled` is `two * value` in `offsets`' operand order. The
stated blind spot (a product by `−1`, a caller's `exact(0) − x`) I did not
sweep callers for.

**Z2, holds. DEMONSTRATED, sure.** 18 of 18 killed, each by a row the lane
names. Mine, shaped off its list: `doubled` bound undoubled; `doubled`
charged; `net_drift` keeping the last point only, zeroing a NaN channel,
widest channel with NaN kept, dropping `y`, dropping `z`;
`rounded_readings` lower end the value, lower end the upper, upper end the
value; the graze's form `|v| + e/2` as an exact value (half the bound, not
none); `phase_error` one component only, and the Euclidean of the two;
anchored slack two channels of three, and the Euclidean of three; `noise()`
the mean of the two bounds; root-slack weights paired with the wrong
extremes. The three `rounded_readings` mutants die on one pre-existing row
(`in_band_sweep::the_sweeps_gap_witnesses_are_judged_in_the_residual`) and
on nothing written for the door. likely worth knowing, not a gap.

**Z6, holds. BY-INSPECTION, sure for the bits; not re-measured.**
`net_drift` is the old fold per channel then `euclidean` over all `N`
channels; the weight's channel is an exact `1` and adds `+ 0²`, so the cut
is the same bits at both sites, and `None` maps to each site's old answer
(`∞`, `poison`). `scaled` is gone; `doubled` charges nothing, so "every
charging method is `with_…`" is true of the head. `net_drift` is on the
three rosters.

**Z3/Z4, holds, with the exits below. DEMONSTRATED, sure.** My earlier
plant (`0.5 * widest_bound([a]) - 0.25 * widest_bound([b])`) is now red. A
missing kind, an unknown kind and a note-less `door` or `size` are red. Still
uncounted, beyond the header's own list (destructure, `Tracked::rounding`,
`magnitude`/`room`/`toward_zero`/the two ends, files outside `crates/*/src`):
- a door called with a turbofish (`widest_bound::<f64>([a])`), through a
  `use … as w` alias, or through a `fn` pointer: all pass, and the header
  does not list them;
- a `door` or `size` entry relabelled `other` needs no note and passes (the
  header does say the kind is the register's word);
- the note is checked for presence only: `x` passes.

**Z5, holds. Read, sure.** The body matches the tree where I checked it:
seven doors and `net_drift`, the share statement in `circle_roots`' module
doc and over the line, `summed_bound`'s doc, the splice row's lines
(`:2174`, `:2178`, `:2181`, `:2190` are right at this head) and its two
added readings, the slow-set margin move, the ±∞ cause. One count I could
not reconcile: "the six new rows" in the differential's paragraph against
seven new names in the rows list. unsure.

## Did a fix mint what it closed?

- **NOTE, sure.** `BOUND_DOORS` is a hand list of the home's scalar-returning
  doors inside the gate. Each name is checked to exist in `running`; nothing
  checks the list is complete, so the next such door is uncounted until
  someone adds it. The bare-rounding gate beside it reads its doors from
  `running` itself.
- **NOTE, sure.** The register's notes restate production expressions by
  hand (`at_root / slope + phase + rounding_charge(τ)`, `gap − read − cut`),
  and nothing reads them: they will go stale as the body's first version of
  the root slack's comment did. The filed row names the design that would
  end the need for them, so this is scheduled, not open.
- **NOTE, sure.** `bare-rounding-sites.tsv` gained the reason `door` on five
  files; `implicit.rs` holds a `summed_bound` site and its row still reads
  `re-pose,far-centre`. Reasons are a hand label per file that the gate
  checks only for membership.
- **Style Q1, likely.** `roots::rounded_readings` has one caller and is
  `spread_readings` with its two margins swapped for `lower_end` and
  `upper_end`: two four-line functions that differ in one expression each,
  side by side. `spread_readings`' remaining callers pass spreads that are
  not a `Rounded`'s, which is the reason given; the pair is still the shape
  Q1 asks about.
- **Style Q7, unsure.** `net_drift` builds `Rounded { value: 0.0, error }`
  from its running drift to feed `box_drift` again: a `Rounded` minted from a
  bare bound, inside the home, to reuse a door that takes `Rounded`s.
- `extreme_graze` and `doubled` each have one caller; both are smaller than
  what they replace and each is what its row tests. No finding.

Questions exercised on this read: Q1, Q2, Q3, Q4, Q6, Q7. Not Q5 or Q8 (no
whole file re-read).

## On the two reported non-fixes

I saw nothing otherwise: `.config/nextest.toml` gains the one slow-set line,
and I did not run the conic census.
