---
id: a-transverse-line-contact-and-an-oblique-contact-cap-refuse
kind: issue
title: a transverse line contact, and a contact ending at an oblique or curved cap, refuse ContactUnbuilt
status: open
opened: 2026-12-11
priority: P3
cost: H
---


Filed from `a-blend-names-a-line-contact-as-its-site`. The rule (`a-fillet-leaves-the-kiss-of-two-touching-solids-as-it-is-with-no-refusal.md`) sends a transverse touch's notches through the rim arms. That unit built the tangent touch only, and what it does not build refuses typed (`BlendError::ContactUnbuilt`, `crates/sweep/src/blend/contact.rs`):

- `Transverse`: a side of the contact is an edge between two surfaces, a crease (a block's edge resting on a plate). Its notches are rim-arm bands, and the carve's annulus (`open/contact.rs`, step 5) would hold a crease between its strips.
- `Caps`: an end of the line runs into a cap that is not one stored plane on both sides, or one oblique to the line (`battery::contact_caps_square`). The ruled band's elliptical section (`EndSection::Ellipse`) is not taken.
- `Line`: the touch is not straight. Two cylinders on parallel axes, a cylinder on a plane, and a straight edge are read (`contact::touch_line`).
- `Ends`: a contact whose line does not end in exactly two recorded touches of its sides' boundary cells, e.g. a closed loop of contact.

No consumer asks for any of these yet. Each needs a pin when one does.
