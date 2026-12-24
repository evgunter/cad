---
id: a-part-product-read-refusal-carries-the-parts-recourse-unframed
kind: issue
title: A part whose product read refuses is said in the host with the part's own recourse, not 'open the part and …'
status: open
opened: 2026-12-14
priority: P4
cost: M
---


## Finding

Found by the class sweep of the part-product lane (branch
`ux/part-product`, PR 9272; row
`work/ux/a-part-with-no-product-is-offered-then-fails.md`, decision 6
of PR 9149: every host failure from a part's product says the fix is
in the part).

`PartFault::PartProduct` says a part's product fault in the host as
the part's (`crates/editor-core/src/eval/parts.rs`, `product_recourse`):

- `EmptyProduct`, `StrandedProduct`, `ProductOutsideWorld`: the host
  names the act itself, in the part ("Recourse: open the part and …",
  `ProductRecourse::InThePart`).
- `ProductInvalid`, `Graft`, `ReadRefused`: the part's sentence, each
  line cut before its own "Recourse: …", then the host's one recourse,
  "open the part, which says what to do" (`ProductRecourse::SaidInThePart`,
  `without_its_acts`). A defect ending ("There is no way through …") is
  kept, and the host adds none beside it.

**What is left is the means.** The act is cut off the part's sentence
at the words "Recourse: " (`Sentence::before_last`), because none of
the refusals the part's product forwards holds an account apart from
its ending:

- `topo::ValidationError`: its session-box arms write `SESSION_BOX`
  even into the payload `Display` (`crates/topo/src/validate.rs`,
  `particulars`), so the account cannot be had without the ending.
- `NodeErrorKind` (through `ReadRefused`) and `topo::BooleanError`
  (through `Graft`): the same.

A refusal whose ending does not open with "Recourse: " and is not a
defect ending would reach the host whole.
`every_gate_finding_is_said_in_the_host_with_one_ending_its_own` holds
the rule over every `validation_error_samples` shape; nothing holds it
over `NodeErrorKind` or `BooleanError`.

## Recourse

Give `ValidationError`, `NodeErrorKind` and `BooleanError` an account
apart from their ending (or a typed ending), and say the host's text
from the account, retiring the cut at "Recourse: ".
