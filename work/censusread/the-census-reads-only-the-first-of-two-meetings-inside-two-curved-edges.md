---
id: the-census-reads-only-the-first-of-two-meetings-inside-two-curved-edges
kind: issue
title: The census reads only the first of two meetings inside two curved edges, so a contact answers for a crossing elsewhere
status: open
opened: 2026-12-24
priority: P2
cost: E
---

## What

`interior_meeting` (`crates/topo/src/census/curved.rs`) answers the first of
the meetings that `meetings_of` places on two edges' interiors. Pass 5′
(`pair_curved_edge_edge`, `crates/topo/src/census.rs`) asks the pair's
declared contact at that spot alone, and an edge–edge record answers for the
pair with no spot read at all. Two arcs can meet inside both twice. A
contact that holds the first spot then answers for a true crossing at the
second, at every scalar.

It is read, and no gate is known to pass such a body.

## What was tried

- Two discs whose rims share two points, at 80 poses (four offsets, five
  tilts, either side, two starts), the rims' crossing recorded wherever the
  census named one: each of the ten bodies that had one to record still
  refused, on `CensusUndecidable`.
- That finding hides it, by construction. An edge that is curved bounds a
  curved face, unless both its faces lie in one plane. Two curved edges of
  two solids that cross therefore bring two curved faces into reach, and
  the census reads no such pair yet
  (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
  **The change that reads two solids' curved faces in reach makes this
  reachable, and a wrong answer**: it lands with this row's cure or after
  it.
- A curved edge against a straight one, which has two flat faces, met twice:
  the straight edge runs in the cap's plane, its solid stands wholly to one
  side of the cap, and the two spots read alike.

Not tried: two edges of one solid, and an arc between two faces in one plane.

## What is owed

Pass 5′ asks the declared contact at each meeting, as `interior_meetings`
beside it lists them. What a refusal past the first one says is
`work/restfront/the-census-drops-what-a-curved-pair-could-not-read-past-a-found-meeting.md`'s.
