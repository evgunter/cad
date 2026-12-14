---
id: same-key-contact-caps-escalate-at-a-tilt-main-built
kind: issue
title: Contact caps on one stored plane escalate at a reach-levered tilt that main built
status: open
opened: 2026-12-14
priority: P3
cost: S
design: false
---


PR 9275's `ContactCapsOnePlane` reading (`crates/sweep/src/blend/battery.rs`,
`contact_caps_square`) levers a cap's tilt off square at the larger of the two
caps' reaches from the touch. Where both caps lie on one stored plane, the
reading is that plane's own term, so a plane off square by a tilt θ with
θ·R just over the band's zero width escalates in band
(`Escalated { decision: ContactCapsOnePlane }`).

Five probe cases from the review of 9275 sit there, at margins between
1.0005ε and 1.37ε. One is a rod on a plate 500 wide tilted 1e-12, read
`plate, rod`. They built at 076c087, which levered each cap at its own reach,
and by inspection main built them too. The probes are
`rv_p2`/`rv_p6` in the reviewer's `rv9275_probes.rs` (not committed).

The refusal is typed and in band, and the geometry really is about ε off
square at the far extent. So this is not a wrong answer. The open question
is whether the one-surface case needs the reach lever at all. With one
stored plane, `fuse` restates nothing across two planes, so the backstop
argument does not need the reach. What the reach still guards is the
`end_point` premise in `crates/sweep/src/blend/contact.rs`, where the far
start point lies within band of the square plane through the touch. Decide
whether that premise needs the cap's full reach or only the band's arm. If
only the arm, the one-surface branch can read the arm-levered term alone.
