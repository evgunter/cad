---
id: a-moved-body-can-lose-its-refutation
kind: issue
title: topo::releases_along can refute a body and leave it undecided once it is moved
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`topo::releases_along` (`crates/topo/src/release.rs`, `Search`) seeks a
line that leaves the material and enters it again from places on each
fold and each hollow. Which places are decided to be inside their faces,
and how near a fold the last start is, turn on rounding. So of drawn
booleans, two went from `Release::Refuted` to `Release::NotDecided` when
the body and its pull were moved together, both with an undercut whose
reach is small beside the part (1.7e-5 m in one). No witness was wrong.
Every row of `crates/sweep/tests/a_body_releases_along_a_pull.rs` that is
answered is asked again turned with its pull, and answers alike there.

It is P3, though DR6's page discloses it: two of some hundreds of draws
were touched, and what is lost is an answer, never its truth.

## Owed

Starts that are taken from the shape of the overlap and not from a fixed
count of halvings, so that the reach they find is a known part of the
greatest there is; or, short of that, the reach below which a refutation
can be missed, said in the answer.
