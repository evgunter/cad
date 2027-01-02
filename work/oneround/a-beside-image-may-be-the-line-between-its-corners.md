---
id: a-beside-image-may-be-the-line-between-its-corners
kind: issue
title: An edge whose planes have no section may be run between its corners
status: open
priority: P3
opened: 2027-01-02
---

Two walls that are nearly one plane, moved together, can carry the edge between
them to two lines between ε and 2 ε apart. Where the planes are so nearly one
that whether they are parallel is not decided, they give no section, and the
image under the first wall's move stands in: `Alike::Beside`
(`crates/topo/src/replace_face.rs:4447`, read at
`crates/topo/src/replace_face.rs:4340`). The 2 ε is a
limit of its own, and past it such an edge refuses.

`between_its_corners` (`crates/topo/src/replace_face.rs:6629`)
already runs an edge between two planes from corner to corner, where the
section's line does not pass both. An edge whose planes have no section could be
that same case. Then `Alike::Beside` and its 2 ε go.

It asks for a plan with no carrier until the corners are placed: today
`between_its_corners` starts from a section that was found.
