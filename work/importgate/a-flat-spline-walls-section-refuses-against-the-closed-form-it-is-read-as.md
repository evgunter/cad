---
id: a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as
kind: issue
title: An edge printed within ε of both its surfaces refuses against their closed-form section where they cross at a small angle
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the draw of PR 11743 (2026-12-27): one body of 18 at ε 1e-6, of 51 at
1e-9 none. A loft's wall between two straight sides, drilled at a small angle.

The wall is a bilinear spline whose four corners lie in one plane, so import
reads it as a plane, and its section with the drill is the exact ellipse. The
kernel cut the edge on the spline wall, so its curve was marched, and was
certified within ε of both surfaces. The two cross at a sine of 0.296, so a
curve that near to both may stand some 3 ε from their section. This one stands
1.093e-6 m off, past the band's zero, and refuses:

> entity #484: the file's statements miss each other by at least
> 1.0929553441810854e-6 m (step_import::Reading::EdgeOnDescription), in the band

The same question was cured for a wall that stays a spline
(`an-honest-printed-section-refuses-against-the-imports-own-second-fit`,
`beside_a_wall` in `crates/step-import/src/build.rs`) and between two round
walls (`own_piece`). The branch that builds a closed form (`analytic_pair`,
its `read_section`) still asks `on_description` alone.

## Done when

A printed curve proved within the file's band of both surfaces, beside a
closed-form section, is read as the edge itself on the same terms as
`own_piece` and `beside_a_wall`, the piece of the section told, and one past the
band still refuses.
