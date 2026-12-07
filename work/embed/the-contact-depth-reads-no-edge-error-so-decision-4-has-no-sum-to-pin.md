---
id: the-contact-depth-reads-no-edge-error-so-decision-4-has-no-sum-to-pin
kind: issue
title: The contact depth reads no shared edge's certified error, so decision 4 (the depth within ε on its own, never summed with the edge's) has no operand a mutant could sum and no row pins it
status: open
opened: 2026-12-07
priority: P3
cost: E
---

## Finding

Decision 4 of PR 8533 (`work/embed/beside-a-tangent-contact-the-certificate-reads-a-sign-and-a-depth.md`):
the depth beside a tangent contact is held within ε on its own, not
summed with the shared edge's certified error. The unit's brief asks for a
mutant that reads it as a sum, red on a stored edge whose error is near ε
beside a tangent contact, "or say that no body shows it and file that".

On `embed/contact-depth` @ `c1aaf28782` the two depth readings,
`contact_depth` (an edge's end) and `tied_parted` (a tied vertex), in
`crates/topo/src/injective.rs`, read the presentations and the separator's
carrier only. No shared edge's certified error reaches either:
`injective::Rim` carries the edge's carrier, its span, its stated conic,
its ends and its uses, and no error. So a sum has no operand at those
sites, and a mutant that adds one would first have to plumb the error in.
No row pins decision 4, and no body can show it: the edge's error enters
the question only where a presented side is decided on the separator at
the band (`side_on`, `self_intersection_on_shared`), which is not the
depth's decision.

What would make it pinnable: a reading that carries the edge's certified
error into the certificate (for example tier 3's `End` fact with its
edge's error beside it). Until then decision 4 holds by construction.
