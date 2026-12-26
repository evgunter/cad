---
id: a-lean-that-lasts-no-farther-than-the-band-from-an-end-counts-against-the-crease
kind: issue
title: A lean past the band that lasts less than ε from an edge's end is read as a change of sign, though it is the vertex's
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**The rule.** What of an edge is decided to lie within ε of an end, measured
along the edge from that end, is the vertex's, and a lean that lasts no
farther than that counts neither for the crease nor against it
(`crates/geom-brep/README.md`, C7, "An edge's ends are its vertices").

**What the reader does.** It leaves out a knot span that lies within the band
of an end (`contact::spans_within`), and nothing inside a span. So where the
faces turn within one span, `contact::decide_cover`
(`crates/geom-brep/src/contact.rs`) counts the lean however short it is. On an
edge two centimetres long, at an arm of a metre, whose sine runs straight from
−20ε to 0.9, the lean ends 0.44ε from the vertex, and the cover answers
`Contact::Mixed` between 2⁻²⁷ and 2⁻²⁴ of the edge. The edge refuses as `MixedDihedral`.

**What it is not.** No answer is wrong of a body that stands; more is refused
than C7 asks. The reader before the two lengths did not concede such a lean
either. No body that needs it is known.

**What closes it.** A piece beside an end of the edge whose length along the
edge is decided within the band, from above, counts toward neither length.
The cover has to know which pieces lie at the edge's ends (a closed rim has
none) and how long each is along the edge, which a row's cut can tell
(`Walls::run`) and an analytic one's cannot yet.
