---
id: containment-sweeps-skip-the-answers-that-refuse-and-floor-none
kind: issue
title: Six containment sweeps skip the operation's own refusals and floor no count, so an operation that refused everything would pass
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

These sweeps ask an operation for an enclosure, `continue` where the answer
is not finite or not certified, and test containment on the rest. Each
counts what it tested, prints the count and does not assert it. An operation
that came to refuse every input would leave them green, because the answers
that are skipped are its own, not bad draws.

In `crates/geom-core/tests/props1_review_rows.rs`:

- `mirror_translation_encloses_random_wide_inputs` (`:651`) and
  `rejection_encloses_random_wide_inputs_including_wide_onto` (`:749`): the
  `if !finite3(new)` arm skips a non-finite answer. Their floor,
  `rows > 2000`, is on the count taken before that arm. The mirror's
  `checked` and the rejection's `nonfinite` are only printed.
- `p1_rejection_encloses_the_true_rejection_geometrically` (`:439`): a
  non-finite `reject_from` is printed and skipped, and `checked` is only
  printed.
- `p1_mirror_encloses_the_true_reflection_geometrically` (`:360`): every
  refusal of `mirror_across_plane` is skipped, and `checked` is only
  printed.
- `p1_project_plus_reject_ulp_adversarial` (`:85`): a component whose
  reconstruction is not finite is skipped, and nothing counts it. Both worst
  figures start at 0 and are held only from above.

In `crates/geom-core/tests/interval_exact_fuzz.rs`:

- `powi_is_sound_against_exact_arithmetic` (`:568`), second loop: an even
  power that is not certified is skipped as an overflow. The loop adds to the
  same `n_cases` as the first, which is only printed.

## What closing it takes

Count the skipped answers and assert a ceiling on them, as
`between_exact_fuzz.rs` does with `refused * 20 < draws` and
`m5_pr7b_tensor_compose.rs` with `4 * refused < spans`. The
`props1_review_rows.rs` sweeps draw from fixed seeds, so their counts can be
floored close to today's values. The `powi` loop draws a varying seed over
the whole exponent range, where overflow is common, so it needs a ceiling
with room, or a band of exponents in which no power overflows and none may
be skipped.

`fuzz-rows-discard-trials-against-a-floor-that-counts-them` is the
neighbouring shape: there a floor counts the discarded trials and goes red by
chance, and here no floor sees them.

## Not verified

Read, not run: how many answers each sweep skips today is not recorded here.
