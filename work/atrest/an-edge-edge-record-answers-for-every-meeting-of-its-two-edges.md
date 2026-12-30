---
id: an-edge-edge-record-answers-for-every-meeting-of-its-two-edges
kind: issue
title: An edge-edge record names two edges and not a place, so a second touch of the two, or a sweep that gave up on them, is not said
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the reviews of `atrest/seats-that-share-a-rim`, by reading.

A contact record of two edges names the two and no place on them. So where the
two are on record, `pair_curved_edge_edge` (`crates/topo/src/census.rs`) says
nothing of any meeting of theirs (`Declared::ee_recorded`): not of a second
touch, away from the one that an op recorded, and not that the sweep gave up
before it had them all (`curved::refuse_unsettled` is not reached there). The straight pairs of pass 5 read
the record the same way, and two straight edges meet at one point or along one
run, so there it says too much of nothing.

A crossing on record is left to the touch analysis for its sides
(`Declared::vouch`), but the site names the two edges alone too
(`TouchSite::EdgeCross`), and where one of them is curved no reading reaches it,
so the touch is held on its record (`VouchedBy::Records`). So that reading
finds no second place either.

**When it is silent.** Main reads it alike, but the curved walls beside two such
edges stayed undecided there, and that kept the body loud. Now a pair of walls
with a seat between them is clear (`crates/topo/src/census/seat_between.rs`),
whose argument is that the sweeps ask for every touch of their edges. A recorded
pair of edges is the one place where a sweep asks less. A pair of flat faces with an arc is
clear on the same argument (`census::in_plane` `arcs_in_sight`). No scene is known: it
takes two parts at rest whose rims meet twice, with one meeting on record as two
edges and the other outside the seat.

**Not a line.** A record that answered for its own touch alone would have to
hold where that is, or the census would have to tell which meeting of several is
the recorded one. To say the give-up of a recorded pair, without the rest, would
make loud each body at rest whose op recorded a touch that this sweep cannot
settle; how many there are was not measured.
