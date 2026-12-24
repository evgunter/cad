---
id: connectedness-counts-outer-shells-where-it-could-count-solids
kind: issue
title: The Connectedness check counts solids but still walks every shell's sign, only to refuse a body whose shell role it cannot read
status: closed
opened: 2026-10-03
closed: 2026-12-24
pr: 10517
priority: P1
cost: M
branch: perf/count-solids
---

Left by PR 3891 (the piece rule's sort), from the FUSE orchestrator's
rework list: "`Connectedness` counts solids instead of probing".

`crates/editor-core/src/checks.rs`, `connectedness`: the component
count is `topo::classify_shells` over each root output, counting
decided `Outer` shells, with `CheckEvidence::Escalated` /
`Unsupported` findings where a shell's role does not decide. Under Ev's
ruling (PR 3901) a solid is one piece of material, every verb sorts
its result that way, and tier 3's check 10 refuses two `Outer` shells
under one solid. So on the bodies the editor builds the count of
decided `Outer` shells equals `body.solids().count()` — except a solid
with one decided `Outer` and a shell whose role stays undecided, which
the sort leaves alone and which may really be a second piece
(`one-home-for-where-a-shell-stands` (closed, PR 4108), NOTE-1): there the
classifier escalates where a solid count would say 1. Counting solids
would need no sign walk and no escalation.

Not done in PR 3891 because it retires the check's two escalation
arms, whose bindings run through `crates/pncad-py` (`tags.rs`,
`check_payload.rs`, `tests.rs`), the façade's doc in
`crates/pncad/src/document.rs`, and two `dsc_checks.rs` rows
(`thin_sheet_…`, `in_band_void_shell_escalates_with_its_valued_ending`)
that exist to pin those escalations. Until then the check pays a sign
walk per shell, and answers differently from a solid count only on the
undecided-shell case above.

## 2026-12-22: partly done (UX, `ux/connectedness`)

The check now counts solids at every operation (`checks/pieces.rs`), and
runs `topo::classify_shells` once per counted body, only to say whether
its pieces can be counted: a role it cannot read is still an `Escalated`
or `Unsupported` finding, as CHECKS DS6 words it. What stays open is
that walk and the two arms, which go together or not at all.

## 2026-12-24: what the walk costs (NEWVERBS orchestrator)

On a lofted spring of 1,544 control points the walk takes 8 to 9 s, for
each copy in the document, and the viewer asks this check after each
evaluation (measured on `newverbs/thread-scale-probe`, the check alone and
not in the app). Everything else that is checked takes under 5 ms. So an
advisory check costs more than the rest of an edit, and I raised this row
from P3. The time is the certified volume integral.

## Closed

PR 10517. The check counts a finished body's solids and classifies no
shell: the finish read the roles already, and refused a body where one does
not read. `CheckEvidence::Escalated` and `Unsupported` are gone, through the
Python binding. Left over:
`work/coincide/the-check-registrys-certified-bound-has-no-reader-left.md`.
