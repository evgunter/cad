# A rest along a revolved face's own axis

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/rest-on-the-axis`, from `embed/rest-feet-run` at `09db40675fec0831cbde0b40a21620f3b7a91051` (PR 10051, in review; merge its later head when the orchestrator says so). Push only to your branch.

**Tier: single, full, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a reading from below on a closed form. Copy that line into the row.

**The row** is `an-edge-on-a-revolved-faces-own-axis-stalls-at-the-band-where-its-distance-grows-at-once`, on `embed/rest-ask-wired` (not on main). Bring it onto your branch as it is, set it **P0** and say why: the rest ask cannot be wired while it refuses a body that holds on main, and EMBEDGATE's P0 gate waits on what waits on that ask (`work/README.md`, Priority).

**What is wrong.** With the ask wired, an edge that meets what two faces share is asked that its *rest*, past its first stretch, stand more than the band (10 eps) from the other face. An edge on a cone's own axis, starting at the apex, stands `h sin a` from the cone at `h` along it, `a` the half-angle, so it plainly clears. No reading says so: every point of the axis has a circle of nearest points and no one foot, and the cells at the apex hold the apex.

**What to build.** The row has a lead: the exact distance of an axial stretch from its axial part and its radial part, each enclosed over the stretch. Before you build it, ask whether it is a special case or the general reading:
- Is there one statement for a stretch *near* the axis of any face of revolution (cone, spindle sheet, sphere, ring torus, cylinder), where the distance is a function of height and of distance off the axis alone? The faces' meridians are circles and lines, so that distance has a closed form in the half-plane. `carrier_distance::distance` and `signed_forms` may have most of it, read of a point or a box and not of a stretch.
- What does it do that `by_feet` cannot, and where does it stand in the reading order? Does it make another reading, or a special case in one, unnecessary?
- It reads the distance to the whole carrier, not to the face as trimmed. From below that is sound. Say where it would refuse what the trim would clear, and that the later readings still get their turn.
- Which carrier kinds of the EDGE does it serve: a line, and what else can lie along an axis?
- The cone's two nappes, the apex itself, an edge that crosses the apex, a stretch that starts at the apex exactly.

Send `AXIS REST DESIGN`, at most a page. I answer within minutes; go on to build unless I object.

**Rows** in closed form: on the axis and near it (0, half an eps, eps, 1e-3 off), half-angles from thin to flat, near misses at 9 and 11 eps, both ends, any pose, `f64` and `Interval`; a sphere and a spindle through their poles, a cylinder on whose axis the edge runs. The body, `a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex` (`crates/sweep/tests/self_intersection_proves_injectivity.rs`), with the ask wired, in a scratch tree of `embed/rest-ask-wired` and your branch; the lane `session_018u3gVGnEwUXh58bu9CjQEA` has such a tree and can say how it resolved the conflicts. Mutants by the argument's parts.

**What must hold**: no verdict on main moves but from undecided to decided; no body's time rises.

**Checks** by the common rules, `topo` and `sweep`.

**Report** as `AXIS REST READY <head>`.
