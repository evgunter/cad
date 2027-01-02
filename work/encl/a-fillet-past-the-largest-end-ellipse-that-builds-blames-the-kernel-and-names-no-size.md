---
id: a-fillet-past-the-largest-end-ellipse-that-builds-blames-the-kernel-and-names-no-size
kind: issue
title: a fillet past the largest end ellipse that builds blames the kernel where it used to name the size and the tolerance that would do
status: open
opened: 2027-01-02
priority: P3
cost: M
---


Since PR 11604 an oblique end face's ellipse is stored by a point of its
arc, so its size no longer refuses it by itself, and larger ones build.
Past the largest that builds, the refusal is a generic one. A roof's ridge
(faces of slope 0.005) filleted at `r = 20` beside an end face that leans
2e-6 from the ridge, whose end ellipse has a major semi-axis of 1e7 m:

| ε | before PR 11604 | since |
|---|---|---|
| 1e-9, 3e-9 | refuses, and says why | refuses |
| 1e-8 | refuses, and says why | builds |
| 2.75e-8 | builds | builds |

Before: "the edge cannot be read: its carrier stores a centre reaching
1.9269e7 m past the 7.3129e5 m the kernel reads at this tolerance, a limit
of the kernel; eps = 2.75e-8 would read it".

Since: "the blended body is not a finished body: a face's boundary could
not be mapped onto its surface: the boundary is undecided. Recourse:
loosen the tolerance, as a last resort; this refusal may indicate a kernel
bug worth reporting".

The second names neither the size nor a tolerance that would do, and
suggests a bug where the cause is the size of the ellipse against the
rounding. The old text cannot be kept by leaving the old check in: that
check reads the centre a conic stores, and this one stores none. The
refusal comes from the boundary's image on the wall (`ValidateError`'s
`Pcurve` finding, `crates/topo/src/validate.rs`), whose ending does not
know what made its reading wide.

## Done when

A boundary left undecided because its carrier is too large for the
tolerance says so, with the size and a tolerance that would read it.
