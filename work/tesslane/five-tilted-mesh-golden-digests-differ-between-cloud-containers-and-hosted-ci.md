---
id: five-tilted-mesh-golden-digests-differ-between-cloud-containers-and-hosted-ci
kind: issue
title: Five tilted-cylinder mesh golden digests are red on main since PR 9159's merge moved the section ellipse's bytes without re-pinning them; a stale pin in the slow set, not a machine difference
status: closed
opened: 2026-12-15
closed: 2026-12-15
priority: P1
cost: E
refs: [an-inherent-f64-transcendental-has-no-gate]
---


Filed on 2026-12-15 as a difference between cloud containers and hosted CI. That reading was wrong, and this body replaces it. The id keeps the first title's words.

## What

`crates/mesh/tests/d9_mesh_goldens.rs` pins a digest of the mesh of each corpus body at each δ. Five body/δ pairs were red on main: `tilted_above` at δ 0.1 and 0.01, `tilted_below` at δ 0.1 and 0.01, and `wide_tilted_above` at δ 0.0393. They are the corpus bodies built by splitting a cylinder with a tilted plane.

## Cause

Traced by the reviewer of PR 9312 with a first-parent bisect of main in one container (seven debug builds of `every_corpus_body_meshes_to_its_committed_digest`): green at `df8b29aa7` and at `e696001d9`, red at `93632ed846` and at every later commit tried. `93632ed846` is the merge of PR 9159 (`conic/anchor`), which changes how a plane–cylinder section's ellipse is formed and stored. It re-pinned the other byte pins of that body family (`crates/step-export/tests/fixtures/cut_cylinder.step`, `crates/mesh/tests/route_rows.rs`) and did not touch `d9_mesh_goldens.rs`. It changes no file under `crates/mesh/src`.

Nothing caught it because both golden rows are in the slow set (`.config/nextest.toml`), so the per-PR gate runs them only for a diff that edits their file or spells their names, and no nightly had run after the merge.

## What was wrong in the first filing

- "Hosted CI and the nightly are green on the same commits" was not established for any commit at or after `93632ed846`. The hosted `test (kernel)` job runs the `ci` profile, which skips these rows; the orchestrator's line that the 14,972 rows it read "include the goldens" was untraced and is withdrawn.
- The machine is ruled out: main at `df8b29aa7` and at four later commits is green in the container where main's head is red. Built as the hosted job builds (`opt-level` 1, LTO off, the test-crates wrapper), main's head is red with the same five digests. The digests are the same at one and four threads and across about ten runs.
- The implementer's "3540 of 3540 before the restart" was a `ci`-profile run that never executed these rows, so the host change it noted is a coincidence.

## What moved

The reviewer dumped all five bodies before and after the merge and matched positions by nearest neighbour (a bijection on every body). Position, triangle and patch counts are identical on all five. No position moves by more than about three ulps of its coordinate scale.

| body, δ | points | triangles | points moved | triangle differences |
|---|---|---|---|---|
| `tilted_above` 0.1 | 16 | 28 | 6 | one quad's diagonal flipped |
| `tilted_above` 0.01 | 48 | 92 | 22 | one quad's diagonal flipped |
| `tilted_below` 0.1 | 16 | 28 | 6 | one quad's diagonal flipped |
| `tilted_below` 0.01 | 48 | 92 | 21 | one quad's diagonal flipped; a 4-triangle and a 6-triangle region cut by other diagonals, each on the same boundary edges and the same vertex set |
| `wide_tilted_above` 0.0393 | 123 | 242 | 8 | none as sets; three pairs of vertex ids swapped |

Every vertex in the re-cut regions is a chord point of the cut ellipse, and the points come in mirror pairs (the same z at ±y). The three swapped id pairs are mirror pairs in y too. So each difference is a tie between mirror-symmetric points broken the other way once the rim's stored bytes moved by a rounding: no triangle uses a different point, and nothing is added or lost.

## Closed

The five digests are re-pinned (orchestrator's ruling, 2026-12-15: the same points to rounding, the same boundary, a tie broken the other way; nothing the mesh promises moved).

These five digests turn on mirror ties at rounding, so they will move again the next time the section's stored bytes move. That is the digest row reporting, and the re-pin is then the same chore, with the same dump to show that only ties moved.
