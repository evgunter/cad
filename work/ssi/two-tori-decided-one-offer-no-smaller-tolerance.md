---
id: two-tori-decided-one-offer-no-smaller-tolerance
kind: issue
title: SsiError::CoincidentTori ends as a sign-certain refusal, though a smaller tolerance may part the two tori
status: open
opened: 2026-12-26
priority: P4
cost: E
---

`SsiError::end` (`crates/geom-brep/src/ssi.rs`) ends `CoincidentTori` on
`RefusedArm::SignCertain(None)`. Its cause is a decided `Zero`
(`TorusPoseRefusal::Coincident`, from `TorusCoincidence::One` in
`pair_section/torus.rs`), where a smaller tolerance may part the tori.
`TorusCoincidence::One` holds the margin, and the refusal drops it. The cone's sibling was closed by PR
11490, which carries a `Classified` through.

It is not only the same plumbing. A refused coincidence is a pair that the
user may have meant as one, so "if this coincidence is intended, tighten
the tolerance" says the wrong thing. The words have to ask whether the
gap between them is intended.
