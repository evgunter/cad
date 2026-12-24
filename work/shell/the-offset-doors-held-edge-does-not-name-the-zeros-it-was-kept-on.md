---
id: the-offset-doors-held-edge-does-not-name-the-zeros-it-was-kept-on
kind: issue
title: An offset keeps an edge as the moved image of the old one on a Zero, and the edge does not say so
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: coincide/a-proof-answers-for-its-zeros
priority: P3
cost: M
---

Found by reading, in the sweep of `coincide/a-proof-answers-for-its-zeros`.

`topo::offset_derive::holds_the_move` answers whether the held surface is
carried onto itself by the move of the other, each condition decided Zero
(`offset_holds_*`). Where it holds, `replace_face` keeps the moved edge as
the rigid image of the old one, and a corner as the moved point; where it
does not, the edge takes the section route. So the kept curve is that
curve only while those Zeros hold.

`docs/DESIGN.md` `[coincidence.structural]` asks a proof to answer for
every Zero that gave a form it reads. The other sites of the class mark
the form with the Zero (`geom_core::scalar_map::resting_on`); this one
answers a `bool` and drops the margins, at three callers in
`crates/topo/src/replace_face.rs`. A row that reads such an edge or corner
at `Sym` could prove without naming them.

**Done when** the kept curve and corner carry the Zeros they were kept on,
or a row shows none is reached: every condition holds by the operand's
construction wherever the door can prove a row that reads the edge.

**Built.** `holds_the_move` answers the Zero it holds on, and the kept edge
and corner rest on it (`crates/topo/src/replace_face.rs`), pinned by
`an_offsets_held_edge_and_corners_rest_on_their_wall_being_square` in
`crates/sweep/tests/a_form_names_the_zero_it_was_chosen_on.rs`. A shell
opened at a face reaches it: the rim is lifted by the general offset, which
moves that one chart.

**The door proved nothing false without it** in the one scene tried: two
shells of a block whose side wall runs from `(1, 0)` to `(b, 1)`, one opened
at the top and one at the bottom, united so that the lifted rim's corners
meet the other's cavity corners. Every row on such a corner is unproven with
the mark and without it, and with `b` written as the number 1.

A fitted face's row kept beside a plane is not marked: a fit is minted at
`f64` alone, so nothing at `Sym` reads one.
