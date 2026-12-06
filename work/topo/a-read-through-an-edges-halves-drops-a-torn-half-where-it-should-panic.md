---
id: a-read-through-an-edges-halves-drops-a-torn-half-where-it-should-panic
kind: issue
title: Reads through an edge's halves that drop a torn half (filter_map over face_of_half_edge) instead of panicking naming the premise
status: open
opened: 2026-12-06
---


Found by the TOPO wedge-reach-torn-half lane's sweep (the PR that routes `wedge_reach::edge_faces` through `Body::face_of_linked`).

DESIGN D2 ("A torn body is a kernel bug"): a failed read through a record the body holds is row 4, a panic naming the record and why it cannot dangle. These sites read a face (or a mate) through an edge's `he_plus`/`he_minus` or a half-edge's `parent_loop` with the `Option` door `Body::face_of_half_edge` (or `Body::mate`) and DROP a miss — `filter_map`, `flatten`, `continue`, or an `if let` that skips — so a torn body answers a quietly wrong set instead of the premise panic. `sector_shape::SlitTips::of` had this shape and now reads `crate::edge_faces`. The remaining hits, each to be read and either moved onto the linked reads (`crate::edge_faces`, `Body::face_of_linked`) or given a stated reason it must tolerate a miss (a validator or census reading a body that may be corrupt by design):

- `crates/topo/src/splitting/finish.rs`, the `Cell::Edge` arm of the piece membership read (about line 261): `filter_map(|he| body.face_of_half_edge(he))` over an edge's halves.
- `crates/topo/src/one_record.rs`, the face-flood walk (about line 167): `body.mate(he).and_then(|m| body.face_of_half_edge(m))`, `continue` on a miss.
- `crates/topo/src/rest_facts.rs`, the vertex fan collection (about line 221): `if let Some(face) = body.face_of_half_edge(he_key)` over every half-edge.
- `crates/topo/src/tied_vertex.rs`, the corner collection (about line 503): `if let (Some(face), Some(arriving)) = (body.face_of_half_edge(he), validate::mate(..))`.
- `crates/topo/src/boolean/edge_join.rs`, the vertex shell map (about line 434, `emanating` → face → shell, all `and_then`) and the edge's faces (about line 1378, `filter_map` over `[he_plus, he_minus]`).
- `crates/topo/src/boolean/reduce.rs`, the declaration reads (about lines 859, 2354, 2413, 4062): `[x.face_of_half_edge(edge.he_plus), x.face_of_half_edge(edge.he_minus)].flatten()`.

The sweep matched `face_of_half_edge(` in non-test `crates/topo/src`; it could not match a drop spelled through another `Option` door (`get_loop(he.parent_loop)`, `get_half_edge(edge.he_plus)`) — a second pass over those doors followed by `unwrap`/`expect`/`unreachable!` found only sites whose message already names its record and reason, and did not look for drops through them.
