---
id: a-point-in-band-of-a-cone-beside-its-face-is-undecided
kind: issue
title: A point in band of a cone, a sphere, a torus or an elliptic cylinder is undecided though it stands clear of the face
status: open
opened: 2027-01-02
---

Whether a face holds a point (`face_holds`, `crates/topo/src/solid_contain.rs`)
asks first how far the point is from the surface that carries the face. Where
that reads in band, the plane's and the cylinder's arms then ask whether the
face holds the point's foot (`Carrier::held`): where the foot is clear of the
face, the point is off the face whatever its distance from the surface. The
arms of the elliptic cylinder, the cone, the sphere patch and the torus do not
ask, and escalate. So a point that stands within the band of a cone, but
beside its face, is undecided, where the same point by a cylinder is answered.

The same class as the one that NEWVERBS PR 12428 mended for the cylinder,
where a point between two turns of a thread is in band of the crest's cylinder
and on no crest. Both of its reviews found the others by reading; no scene was
made.

## Done when

Each trimmed curved arm of `face_holds` reads through `Carrier::held`, or says
why its foot cannot be asked, with a point in band of each kind beside its
face, by the face's edge, and on it.
