---
id: the-tier-gates-table-quotes-float-digits-an-ulp-moves
kind: issue
title: tier_gate's corpus table quotes refusal margins and radii to the last digit, and halfcap_eps6 and poleband_eps12 now print one ulp off
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-05
pr: 8389
branch: importgate/tier-gate-ulp
---

Moved here from GREEN's main-red row
(`main-red-tier-gate-halfcap-eps6-refuses-at-the-last-bit-of-its-recorded-margin`,
closed by PR 8085). ONEROUND's `oneround/reach-from-the-read-point`
found it on 11-23. Kin to
`a-corpus-refusal-that-moves-needs-four-hand-edits`.

## Measured

`step-import`'s `tier_gate::every_corpus_import_passes_the_shared_gate`
(slow set) has been red in every nightly leg since 11-21 (green 11-20,
44680731754, `8039ba062e`). Each leg stops on the first corpus file
whose refusal no longer matches the table's full text. Today two table
entries miss by one ulp of a quoted number:

- **`halfcap_eps6.step`, at the default ε** (the gate's own leg; probe
  run 47049820759 on main `d21a7a0eb7`): `HALFCAP_EPS6_POLE` wants
  `margin 9.999999999789241e-9`, and the import prints
  `margin 9.99999999978924e-9`.
- **`poleband_eps12.step`, at 1e-6** (the 12-02 nightly, 46817639255):
  `POLE_SIBLING_CIRCLE_UNREAD` wants `the file states
  9.000006867897335e-13 m`, and the import prints `…334e-13 m`. The
  1e-12 leg stops on the same entry (STRUT's xsplit lane, local run on
  `e69accbb23`, after re-taking xsplit's census).

On 11-21 the stop was `nist_ftc_09`'s `#4950` gap, which the
four-hand-edits row records. That file has since been re-pinned.

## Cause: not bisected

The ulp moves come from rounding changes in how a margin and a stated
length are computed. "The file states" a radius, so `…334e-13` against
the file's literal `…335e-13` also says the length is no longer the
parse of the file's digits but a computation on it (a unit scale, say).
No merge has been named.

## Held

The whole row is `test_utils::pinned_red::row` at every ε: on halfcap's
margin at the default ε, and on poleband_eps12's radius at 1e-6 and
1e-12.

## Owed

Decide whether the table should quote a margin or a length to its last
digit. If not, match the refusal's class and its decade. If so, find
the merge that moved each one, say whether the move is right, and
re-take the digits. Then lift the pins.

## Closed

2026-12-05, PR 8389: tier_gate now pins each computed number in a refusal by a range (`test_utils::pinned_text::reads`, `⟨lo..hi⟩`), not by its printed digits, and the corpus gate is unpinned. Probes on the final head pass at default, 1e-6, 1e-9 and 1e-12 (runs 47587219008, 47587224723, 47587227689, 47587231968). Not bisected; the range pins make the ulp moot. The poleband message's "the file states" was false (it printed the metre-scaled value of a millimetre file); it now reads "it reads … m". (IMPORTGATE orchestrator)
