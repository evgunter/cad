# ux/axis-line: a revolve's axis is a line of its profile

Read `briefs/lane-common.md` first. Branch: `ux/axis-line`, from up-to-date main. One row: `work/selfref/a-revolves-axis-line-holds-a-point2-and-a-direction2.md` (U7), with its dated note on `origin/ux/sphere-and-warnings` until that lands. The design is settled and is in `work/ux/the-revolve-axis-is-not-drawn.md` ("Design"), `[variables.poses]` in `docs/DESIGN.md`, and PATHS-DESIGN §1b. Do not re-open it.

A person asked for this: they draw a half disc and expect to click its straight side to turn it into a sphere. **This unit is the kernel and document half.** The viewer's pick is a second lane that starts from your types, so push them early and tell me.

## What I want

1. **First, half an hour of reading, then a short note to me before you build:** does U7 really stand without U1, U3 and U4, as its note claims? Name the types that you will add (`VarKind::Axis2` and its definition, two forms: along a straight piece; the profile's x or y axis with its slides and spin), where each is checked, and what U1 and U4 would have to change in them later. Start building without waiting for my answer, unless you found a reason that it cannot be done.
2. `Node::Revolve { profile, axis, angle }`. No numbers of its own, no sense field, as the row says. The refusals that the design lists, each at the edit door and at load.
3. `Along { piece }` follows the piece when the profile is edited. A dropped piece leaves the read unresolved, and is never re-pointed. A half disc turned about its straight side is a sphere, at every scalar the kernel evaluates at.
4. **No migration at load** (corrected 2026-12-23: the first text of this point asked for one, against `docs/DESIGN.md`, Band 4). A file with the old revolve refuses, as the format's rule says. One script in `scripts/`, outside the product, rewrites an old file's revolves into the profile's own axis with those slides and that spin. Test it on a file written by main.
5. **The app keeps working in between.** The Revolve button inserts what it inserts today, now as the y axis slid clear of the profile, and Properties shows the slides and the spin as rows. Don't build the pick.
6. Python writes and reads both forms (`pncad.pyi`, tags, census rows).
7. Exactness: turning about a piece must not go through rounded numbers. The ray is U2's ray, unchanged.

## Beware of

- In flight on the same files: `ux/outline-held` (`program.rs`, `persist/check.rs`, `edit.rs`), `ux/frame-cost` (after it, a `Doc`'s nodes, variables and names are written only through `nodes_mut`, `vars_mut` and `var_names_mut`), `ux/part-version` (names). They land before you. Merge main when I say so.
- `SlotId::Origin` and `SlotId::AxisHeading` have many readers (about fifty files name the old fields). Let the compiler find them, and keep each change mechanical.
- `ProfileEmission`'s first piece can still be moved by a fillet that closes the loop (the 2026-12-22 entries in `work/selfref/log.md`). A revolve reads the finished outline, so it reads the piece after that. Test it.
- If the change to ratified text goes further than re-wording what moved, stop and tell me: that is an `[ev]` question.
