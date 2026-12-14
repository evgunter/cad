---
id: a-part-product-read-refusal-carries-the-parts-recourse-unframed
kind: issue
title: A part whose product read refuses is said in the host with the part's own recourse, not 'open the part and …'
status: open
opened: 2026-12-14
---


## Finding

Found by the class sweep of the part-product lane (branch
`ux/part-product`, row `work/ux/a-part-with-no-product-is-offered-then-fails.md`,
decision 6 of PR 9149).

`PartFault::PartProduct` now says a part's product fault in the host
as the part's ("… Recourse: open the part and …") for the three
classes whose act is the part author's and whose sentence states one
recourse of its own: `EmptyProduct`, `StrandedProduct` and
`ProductOutsideWorld` (`crates/editor-core/src/eval/parts.rs`,
`product_recourse`, `ProductRecourse::InThePart`).

`ProductInvalid` stays `Carried`: each of the gate's findings ends in
its own recourse ("this is a kernel defect or a damaged file; report
it"), so an "open the part and …" after them is a second recourse,
which `refusal_concision_chains::every_node_refusal_renders_within_the_budget`
refuses.

Two other `Carried` classes forward the gather's sentence whole:

- **`ReadRefused`.** `product_recourse`'s own comment says it is "the
  part document's own to repair" (a yielded half one of whose members'
  halves is empty, or a family that is no one value). Its sentence is
  `ProductError::ReadRefused`'s, "the body the slot reads: " and then
  the read's `NodeErrorKind` with that refusal's own recourse
  (`crates/editor-core/src/product.rs`, `fmt_said`). In the host's
  window that recourse reads as the host's act. Framing it needs the
  nested kind said without its recourse, which `NodeErrorKind` does
  not offer today; that is why the lane left it.
- **`Graft`.** It forwards the kernel's graft refusal
  (`topo::BooleanError::render`), whose recourse is the kernel's, not
  the part author's. Probably right as it stands; listed so the
  decision is made rather than inherited.

## Recourse

Say `ReadRefused` in the host as "the part has no product: the body
the slot reads: <problem>. Recourse: open the part and <act>", with
the act the nested refusal names, and decide `Graft` explicitly.
