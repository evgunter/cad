---
id: a-torn-body-fuzz-seed-panics-in-wedge-reach-naming-no-row-four-premise
kind: issue
title: review_d18's torn-body fuzz at seed 0x74818d5bf00d4475 panics in wedge_reach naming no row-4 premise
status: open
opened: 2026-11-17
priority: P1
cost: M
---


Found by the band-cut3 lane (PR 7072's fix pass): hosted CI's `corrupt input (release profile)` job at 958758cd22, which touches no topo source (its tree's `crates/topo` is origin/main's at a9b4bbe5aa).

`review_d18::torn_bodies_fail_reads_only_on_a_row_four_premise` (`crates/topo/src/review_d18.rs`, about line 3549) fails at fuzz seed `0x74818d5bf00d4475`. `classify_neighborhood` panics in `crates/topo/src/wedge_reach.rs` (about line 182) with `unreachable!`: "HalfEdgeKey(6v1), a half of live EdgeKey(3v1), has no face". That panic names no row-4 premise.

Reproduce, red locally:

```
CAD_FUZZ_SEED=0x74818d5bf00d4475 CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=false \
  cargo test --release -p topo --lib -- review_d18
```

A counterexample the fuzz found, not a flake. It makes the job red on any PR that draws this seed, and the nightly whenever it is drawn. Pin it as a deterministic row beside the fix. The torn half reached by the walk should refuse typed, or its panic should name the premise.

- 2026-11-21 — **another seed, from ONEROUND's PR 7227** (its diff touches no file under `wedge_reach`, `splitting/` or `review_d18.rs`): CI's `corrupt input (release profile)` job drew `0x2dc7388623d34e51` on head `59e6e11f` and panicked at `crates/topo/src/wedge_reach.rs:182` ("HalfEdgeKey(5v1), a half of live EdgeKey(3v1), has no face"), reached from `classify_neighborhood`.

## 2026-12-02: a second seed, a second panic site (GERM S4, PR 8014)

The hosted `corrupt input (release profile)` job of PR 8014 at
`3ddb7f8e4` drew `review_d18::torn_bodies_fail_reads_only_on_a_row_four_premise`
red at `CAD_FUZZ_SEED=0x39c44c793d699a63` (effort 1):

```
split_reduce panicked naming no row-4 premise: panicked at crates/topo/src/pcurves/site.rs:395:36:
internal error: entered unreachable code: HalfEdgeKey(3v1) is a member of its own loop
```

The same job was green on that PR's two previous heads (`54b3ae144`,
`6137ba899`), which differ from this one only under `work/`, and the PR
does not touch `pcurves/site.rs` or `review_d18.rs`: the seed drew it,
not the diff. Not replayed on main.
