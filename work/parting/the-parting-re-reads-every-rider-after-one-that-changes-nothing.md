---
id: the-parting-re-reads-every-rider-after-one-that-changes-nothing
kind: issue
title: The Boolean's parting re-reads every edge lying in a face after each one, changed or not, so K touching edges cost K+1 whole-body reads
status: open
opened: 2026-12-25
priority: P4
cost: E
---


Found by inspection. Nothing here was run or timed.

## What

`boolean::slit::part_riders`
(`crates/topo/src/boolean/slit.rs:563`) loops on
`riders(body, &records, band)?.into_iter().find(|(e, _)| !read.contains(e))`.
`riders` (`slit.rs:1812`) reads the whole body on each call: it goes over
every edge, gathers the faces its ends lie on, and asks `holding` of each
face, which reads the carrier against the surface, the crossings and a
containment of each piece. The loop keeps the first edge not read yet and
throws the rest of the list away.

The comment above the loop gives the reason: a parting that divides a
face gives a piece a new key, so later edges are read again. That holds
after a parting or a division. It does not hold for the `[] => continue`
arm, where `walls_inside` answers that the edge touches the face from
outside its wedge: neither `body` nor `records` has changed, so the next
call works out the same list again.

So K edges that lie in faces and part nothing cost K + 1 calls, each
running `holding` for all K, where one call would do.

Input: K separate ridges, each a prism standing on one plate along a
knife edge, in one operand, and the plate in the other. Each ridge's
bottom edge has an edge-on-face record with the plate's top, and both
its faces leave the line on the plate's empty side.

Inside one call there is a second factor. The closure `on`
(`slit.rs:1829`) and the `recorded` set (`slit.rs:1863`) filter the whole
vertex-face, vertex-edge and edge-face record sets for each edge, and
`partners` (`slit.rs:4207`) scans the vertex-vertex records, so a call is
edges times records even where nothing lies in a face. The three sets are
`BTreeSet`s keyed by the cell filtered on, so a `range` or a map by cell
answers the same thing.

## A fix

Keep the list and walk it while the body stands, and call `riders` again
only after an arm that changed `body` or `records` (a division, or a
parting). The order in which edges are read stays edge order.

A count of `riders` calls, or of a `SlitRead` predicate, on K ridges
would pin it.

## Not verified

- That a Boolean of the ridge input reaches this stage and is not refused
  earlier. The claim about the loop is from its text alone.
- What share of a Boolean's time this is on any body in the suites.
