---
id: a-carrier-that-signs-some-of-a-faces-pieces-is-offered-to-none
kind: issue
title: A carrier that signs some of a face's pieces and not all parts none of them: three visits parted one by one are refused together
status: open
opened: 2026-12-24
priority: P3
cost: M
---


## Finding

Found by a review of PR 10411 and traced there. A face that passes a vertex two or three times (`read_visits`, `crates/topo/src/injective.rs`), against a partner that every visit is parted from alone, is refused in 3 of 2,574 drawn pairs. All three have three visits. The slides do not matter: with none the pairs are refused alike.

One cause in all three. `first_order` asks a face's own plane as the separator only of all the other face's pieces at once. Where it signs some and not all, each pair of pieces is left to the planes through the vertex (`planes_through`), which do not include it. In each of the three the partner's plane signs two visits and not the third, a plane through the vertex parts the third, and for one of the two that the partner's plane signs no plane through the vertex is found.

It costs a refusal, and certifies nothing. No body is known to need it.

## Next

Offer the two faces' carriers to each pair of pieces, beside the planes through the vertex. `held_to_turns` and the choice of side are asked per piece already; what a certificate read under different separators for different pieces rests on is argued at `every_piece_pair`'s use. Not tried.
