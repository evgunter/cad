# Fork 2: which sheet of its surface does a face lie on?

**What needs deciding.** The kernel's cone surface is the complete double cone, both nappes through the apex, while nearly every cone face lies on one nappe. A face stores its surface, its sense and its loops, and nothing about the nappe. So each reader that needs to know works it out again, or does without. What should the kernel hold about which part of its surface a face lies on, who knows it, and how do the readers of a point, an edge and a face each get their answer, near the apex included?

**Why now.** The census beside this file (`cone-nappe.md`) finds about 24 sites that decide a nappe, from corners, a slant, an edge's middle, one loop's walk, a net or mesh points, with different levers and different answers to an undecided height: escalate, take the double cone, skip the corner, fold to a default. No two are pinned to agree. Known or suspected wrong answers:

- `work/pcert/a-cone-faces-nappe-is-the-edge-middles-so-an-edge-on-the-other-one-certifies.md`: an edge on the wrong nappe certifies;
- `work/embed/a-cone-face-whose-whole-height-is-within-the-band-of-its-apex-reads-a-far-point-inside.md`;
- `work/honeone/a-cone-faces-normal-takes-the-raw-sign-of-the-height-where-its-check-reads-the-faces-nappe.md`: on a very flat cone the normal can be the other nappe's (by reading; a lane is reproducing it now);
- `work/shell/the-offset-lane-seeds-a-cone-offset-on-the-mirror-nappe.md`.

A spindle torus, whose surface is one sheet of a self-crossing circle of revolution, has readers that measure to the sheet and readers that measure to the whole circle (`point-to-carrier.md` beside this file, section 3B). Say whether it is the same matter.

**Where to look.** `work/honeone/cone-nappe-is-decided-in-five-places.md`; `crates/topo/src/offset_nappe.rs`, `face_normal.rs`, `ruled_region.rs`; `geom_brep::Nappe`; `geom`'s surface conventions; `topo::entity::Face`; `rest_facts`; DESIGN `[one-way]`, `[unrepresentable]`, `[topology]`, `[verdicts]`, `[one-way.readings]`; the neighbouring rows named in the census's section 5; the earlier forks on `analysis/design-fork/cone-apex-reading` and `analysis/design-fork/boolean-at-a-cone-apex` (their problem statements and outcomes; not needed in full). PR 10890 replaces a cone's stored half-angle with a slope. "Owed" sections in the rows are older agents' opinions and not part of the problem. The next question, what a point's distance to a surface carrier is and which readers take it, waits for your answer: say what your answer implies for it.
