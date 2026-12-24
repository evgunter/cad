# Blind coding of PR 10382 (A/B)

- **A/B byte:** 138, drawn 2026-12-24T10:19:13Z. The mapping is not written here.
- **Coder:** a Fable subagent, which was shown `A.md` and `B.md` only and coded them against `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7.
- **Reports:** both were condensed equally by the orchestrator, keeping every finding, severity, mark and figure.

## Headline (the coder's)

- **Tally:** 0. No MAJOR was raised.
- **Bilateral:** 8 of 29 deduplicated items, 6 substantive and 2 style. Severity diverges on 2 of them:
  - `Interval::axis_foot` below 2^-100: a NOTE in A, which calls the code sound and the doc inexact; a MINOR in B, which demonstrates a certified enclosure that excludes the truth and a debug panic. This is the sharpest disagreement. Under a narrow reading the soundness defect is B-only.
  - The corner-only sampling of the PR's row: a NOTE in A, inside a MINOR in B.
- **A-only:** 1 MINOR (the slide reinstated at f64 is not caught, demonstrated), 2 NOTEs, 3 style items.
- **B-only:** 3 MINORs (the `a·step` mutant survives, demonstrated; the 990 m junction margins are misstated, measured; the trait doc is stale), 3 NOTEs, 9 style items.
- **Fair pair:** no truncation. Each recovered its void timing runs. B did not run the slide reinstatement. The two timed at different opt levels, each by its own choice.
- **Claims:** they diverge on C1 (A held, B broken in one corner), C5 and C7.
- **Rubric:** A 4/4/4, B 3/4/3.

These reviews were dispatched at 2026-12-24T06:19Z, after the reviewer comparison concluded (02:31Z), and ran under the concluded protocol instead of `docs/OPUS-FIRST-PROTOCOL.md`. The unit records no row in either experiment; this coding is kept as data only.
