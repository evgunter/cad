---
id: props-curved-carries-two-readings-of-d9-unreachable-vs-poison
kind: issue
title: props/curved.rs's mixed_levels answers a kernel-bug-only state (a mixed RimLevel pair) as a typed PropsError::Defect, where D9 asks row 0 then unreachable!
status: closed
opened: 2026-09-16
refs: [2748]
priority: P1
cost: E
closed: 2026-12-09
pr: 8812
branch: verdict/mixed-levels
---

Found by BOOL-5's R2 review (PR 2748) and filed by the S-BOOL
orchestrator on PROPS's slate. One file carries two readings of D9 for
the same class of state (a branch the kernel's own invariants make
unreachable): the wedge helper panics with `unreachable!` and states
why that is D9-compliant (a kernel-bug-only state; a typed refusal
would launder a bug into a user-facing refusal, a zip would truncate),
while `unreachable_zero` returns a poison value with a comment saying
it does so "rather than panicking (D9)". Both cannot be the file's
rule. BOOL-5 stated its argument at its own site and left the
file-wide question here. The fix is one ruling for the file (and the
crate) on how a kernel-bug-only state is answered, applied to both
sites and written once. Measured, not acted on; difficulty S.

## A third site, and why it stays parked here (PROPS, props/recourse-grammar, 2026-10-01)

`props::curved::mixed_levels` is a third answer to the same
kernel-bug-only class, and it is the one that reaches a USER: it returns
a typed refusal, `PropsError::NotIsoRectangle { what: name }` — the same
variant and the same `what` (`props_rim_level`) that a valid notched
cylinder wall carries (`a-notched-cylinder-wall-has-no-volume-measurement`, closed by PR 5689).
So the state its own doc calls "kernel-bug-only (one surface builds every
rim of a face AND both its ends)" renders as a capability gap.

PROPS' recourse-grammar unit split that variant — `PropsError::OffSurface`
now carries the premises no valid body violates, chosen at the raising
site by the premise the residual checks — and deliberately did NOT route
`mixed_levels` into it, on two grounds:

1. The split's rule is the premise a RESIDUAL checks, and `mixed_levels`
   checks none: its own doc says it is "not routed through the funnel —
   the pair has no comparand, so there is nothing to decide and no
   verdict to spend". The rule does not reach it.
2. Both answers this row may pick — `unreachable!` or a poison return —
   remove the refusal entirely, so giving it a refusal VARIANT now is
   exactly the pre-emption `mixed_levels`' own doc warns against.

So the site is this row's, with the extra fact that it is the only member
of the class whose answer is currently user-visible prose.

## The poison site is gone (ONECOPY, onecopy/ring-torus, 2026-11-09)

`unreachable_zero` is deleted. Its one caller, `torus_ends`, now takes the
meridian orientation as a `geom_core::k_stats::NonzeroSign`, so the `Zero`
arm it answered is unrepresentable rather than unreachable. The row's
question, `unreachable!` against a poison return, now has no poison site
in `props/curved.rs`. `mixed_levels`' typed refusal is still open.

## Re-scoped (VERDICT triage, 2026-12-09)

The poison half is gone: `unreachable_zero` was deleted (ONECOPY,
2026-11-09), and `torus_ends`' degenerate orientation now refuses
`PropsError::Defect`. The cone-apex lobe walk's `unreachable!` stands
and is D9's answer. What remains is `mixed_levels`: it returns
`PropsError::Defect { what: "props_rim_level" }` for a mixed `RimLevel`
pair, yet `RimLevel` is a private enum built in-kernel from the surface
kind, so no input or stored data reaches a mixed pair. `[failure]`
says such a state takes row 0 (a type that cannot hold it) first, and
otherwise row 4 (`unreachable!`); a typed error launders the bug.
The fix is that, and the deletion of `mixed_levels` with its mention in
`PropsError::Defect`'s doc (`props/mod.rs`).

Not this row: whether `PropsError::Defect`'s other raisers in
`curved.rs` that read stored data (e.g. a non-finite axis) are row 4 at
all waits on IMPORTGATE's `can-an-import-reach-a-state-only-a-kernel-bug-otherwise-reaches`;
CLEAVETAIL's `classification-invariant-family-types-bug-only-states-against-d9-row-4`
is the same class in the boolean crate.

## Closed

PR 8812 took row 0: rim levels are typed by kind (`LengthLevel`,
`UnitLevel`, behind a private `RimLevel` trait), and `Rim`,
`LinearBoundary` and `RimArms` are generic over that type, so a rim
and an extreme in two representations is no value of any type.
`mixed_levels` is deleted, along with its mention in
`PropsError::Defect`'s doc, and so are the cylinder and torus charts'
"non-length" and "non-angle" `Defect`s. The same sweep fixed three
in-kernel `Defect` raisers with `unreachable!` (`kind_refusal`'s
read-kind arm, `sheet_tip_closure`'s meridian-first piece, the torus
turn's non-circle piece) and made `require_cone_ellipse` take the
ellipse its caller matched. Raisers that read stored data are left to
IMPORTGATE's row.
