---
id: a-read-through-an-edges-halves-drops-a-torn-half-where-it-should-panic
kind: issue
title: Reads through an edge's halves that drop a torn half (filter_map over face_of_half_edge) instead of panicking naming the premise
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Found by the TOPO wedge-reach-torn-half lane's sweep (PR 8543, which routes `wedge_reach::edge_faces` through the linked reads) and its review.

DESIGN D2 ("A torn body is a kernel bug"): a failed read through a record the body holds is row 4, a panic naming the record and why it cannot dangle. The sites below read a face (or a mate) through an edge's `he_plus`/`he_minus` or a half-edge's `parent_loop` with the `Option` door `Body::face_of_half_edge` (or `Body::mate`) and DROP a miss, so a torn body answers a quietly wrong set instead of the premise panic. `sector_shape::SlitTips::of` had this shape and now reads `crate::edge_faces`. Each remaining site is to be read and either moved onto the linked reads (`crate::edge_faces`, `Body::face_of_linked`) or given a stated reason it must tolerate a miss.

## Drop sites (line numbers as of PR 8543's head)

Kernel reads, which the premise rule covers:

- `crates/topo/src/splitting/finish.rs`, the `Cell::Edge` arm of the piece membership read (about line 261): `filter_map(|he| body.face_of_half_edge(he))` over an edge's halves.
- `crates/topo/src/one_record.rs`, the face-flood walk (about line 167): `body.mate(he).and_then(|m| body.face_of_half_edge(m))`, `continue` on a miss.
- `crates/topo/src/rest_facts.rs`, the vertex fan collection (about line 221): `if let Some(face) = body.face_of_half_edge(he_key)` over every half-edge.
- `crates/topo/src/tied_vertex.rs`, the corner collection (about line 503): `if let (Some(face), Some(arriving)) = (body.face_of_half_edge(he), validate::mate(..))`.
- `crates/topo/src/euler.rs` (about line 3829): `self.face_of_half_edge(he)?` inside a `find_map`, so a torn half is skipped as "not on the pair".
- `crates/topo/src/boolean/edge_join.rs`, the vertex shell map (about line 434, `emanating` → face → shell, all `and_then`) and the edge's faces (about line 1378, `filter_map` over `[he_plus, he_minus]`).
- `crates/topo/src/boolean/reduce.rs`, the declaration reads (about lines 859, 2354, 2413, 4062): `[x.face_of_half_edge(edge.he_plus), x.face_of_half_edge(edge.he_minus)].flatten()`; and the same array of two at about line 5085, consumed by `.all(|pf| pf.is_some_and(..))`.
- `crates/topo/src/boolean/fate.rs`, `cut` (about line 1702): `filter_map(|he| kept_body.face_of_half_edge(he))` over an edge's halves, mid-boolean; and the fate edge's sides (about line 274), `[..].map(face_of_half_edge)` consumed by `is_some_and`.
- `crates/topo/src/boolean/factored_crossing.rs` (about lines 95/99): `[he_plus, he_minus].map(face_of_half_edge)`, then `walls.into_iter().flatten()`.
- `crates/topo/src/boolean/glue.rs` (about line 221): `[..].map(face_of_half_edge)` consumed by `face.is_some_and(..)`.
- `crates/topo/src/boolean/slit.rs` (about line 694): `body.mate(x).and_then(|m| body.face_of_half_edge(m))`, a miss falling to the `_ => None` arm.

Validators and census reads, which may have to tolerate a miss by design (a body under validation may be torn); each needs the decision stated, not necessarily a change:

- `crates/topo/src/props.rs` (about line 5221): mate → face → `index.get`, an `if let` that skips the union.
- `crates/topo/src/props.rs` (about line 5649): mate → face with `?`, abandoning the boundary read.
- `crates/topo/src/props.rs` (about line 5900): mate → face → `.ok_or(unresolved)`, a typed refusal (listed for completeness; it drops nothing).
- `crates/topo/src/validate.rs` (about line 12416): mate → face, `continue` on a miss.

## Related scope

- **The linked half → loop → face reads disagree on whether the face must list the loop.** `readback::side_of` (`readback.rs`, about line 719, behind `edge_sides`/`edge_sides_of`) and `Body::face_across_linked` (`live.rs`, about line 1363) read the loop's `face` as a link and stop; `Body::face_of_linked` / `Body::face_of_parent_loop` (`body.rs`, about line 1514) also assert that the face lists the loop. `Body::faces_of_vertex_linked` reads through `face_of_linked`, so it checks. One reading should hold for all of them.
- **`face_of_parent_loop`'s face-lists-loop assertion names no premise constant**: its message spells "on a tier-1-valid body a loop's face lists it" by hand, and the torn-read rows' matcher (`review_d18::ROW_FOUR`) passes it only on that literal.
- **`shell.rs` (about line 4030)**: `unreachable!("{he:?}, walked as a member of {:?}'s cycle, is in it")` names no premise.
- **`crate::edge_faces` is `pub`, and a caller hands it its own key**: `sweep`'s `revolve/partial.rs` `face_wearing` (about line 632) passes an `EdgeKey` it holds. A stale caller key now panics with `live::unproven`'s "which this call minted and kept, resolved, or read out of a record" text, which labels a caller error (D2 row 1) as a kernel bug. Either the door answers a caller's key typed (a `Result` door beside a crate-internal linked one), or its contract says the key must be live and the message says so.

## How it was swept

The sweep matched `face_of_half_edge(` in non-test `crates/topo/src` followed by `unwrap`/`expect`/`unreachable!`, and then the drop spellings `filter_map`, `flatten`, `continue` and `if let`. It missed the `?` (inside a closure returning `Option`), `is_some_and`/`.all(is_some_and)`, and array-`map`-then-`flatten` shapes; the review found the sites above in those shapes. Still unswept: drops through the other `Option` doors (`get_loop(he.parent_loop)`, `get_half_edge(edge.he_plus)`, `get_face(loop.face)`) in any of these shapes.
