---
id: a-part-product-read-refusal-carries-the-parts-recourse-unframed
kind: issue
title: A part whose product read refuses is said in the host with the part's own recourse, not 'open the part and …'
status: open
opened: 2026-12-14
---


## Finding

Found by the class sweep of the part-product lane (branch
`ux/part-product`, PR 9272; row
`work/ux/a-part-with-no-product-is-offered-then-fails.md`, decision 6
of PR 9149: every host failure from a part's product says the fix is
in the part).

`PartFault::PartProduct` says a part's product fault in the host as
the part's (`crates/editor-core/src/eval/parts.rs`, `product_recourse`):

- `EmptyProduct`, `StrandedProduct`, `ProductOutsideWorld`: the
  part's own recourse is replaced by "Recourse: open the part and …"
  (`ProductRecourse::InThePart`).
- `ProductInvalid`: "in the part, the product does not finish:", and
  each gate finding's own `Recourse: X` is said as `Recourse: open the
  part and X` (`ProductRecourse::FindingsInThePart`,
  `product.rs` `act_in_the_part`). The finding text is rewritten as
  a string, because `topo::ValidationError` offers no account apart
  from its ending: the session-box arms write their recourse even into
  the payload `Display` (`crates/topo/src/validate.rs`, `particulars`,
  `SESSION_BOX`). `every_gate_finding_is_said_in_the_host_as_the_parts_act`
  holds it over every `validation_error_samples` shape.

Two classes still forward the gather's sentence whole:

- **`ReadRefused`.** The part document's own to repair (a yielded half
  one of whose members' halves is empty, or a family that is no one
  value). Its sentence is "the body the slot reads: " and then the
  read's `NodeErrorKind` with that refusal's own recourse
  (`crates/editor-core/src/product.rs`, `fmt_said`). In the host's
  window that recourse reads as the host's act. **Blocker:** a
  `NodeErrorKind` says no account apart from its recourse, so the act
  cannot be framed.
- **`Graft`.** It forwards the kernel's graft refusal
  (`topo::BooleanError::render`). **Blocker:** the same, for
  `BooleanError`; and whether its recourse is the part author's act at
  all is undecided.

## Recourse

Give `NodeErrorKind` and `BooleanError` an account apart from their
ending (or a typed ending), then say both classes in the host as
"… Recourse: open the part and <act>". The same split on
`ValidationError` would retire `act_in_the_part`'s string rewrite.
