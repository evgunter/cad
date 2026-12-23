---
id: a-placed-unions-piece-opens-only-the-unions-placement
kind: issue
title: A pick on a piece of a placed union opens only the union's placement, not the placement of the copy it was built from
status: open
opened: 2026-12-22
---

Read off the code while a placed `⊔`'s pieces were given their members'
placements; not reproduced as a test. `world::placements_through`
(`crates/viewer/src/world.rs`) walks from a placed group to the member a
piece came from, and `world::group_copied` lets it go on through a
`Node::Assemble` alone. A `Union` of copies made in a space of its own
and placed into the world has the same shape: the copies it reads are
not drawn, and a pick on its piece offers the union's placement and
nothing else. A subtract, a mirror or a blend that reads a copy is the
same again.

Left out of that change: the ratified sentence speaks of a placed `⊔`,
whose members stay bodies of their own. A union's piece can come of two
members (a merged face), so which placement it means is a question of
its own. The graph reaches each copy meanwhile.
