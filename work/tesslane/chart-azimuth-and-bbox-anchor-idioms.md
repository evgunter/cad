---
id: chart-azimuth-and-bbox-anchor-idioms
kind: issue
title: Two three-line idioms with no home - chart-frame azimuth of a direction, and the bbox-centre conditioning anchor
status: closed
closed: 2026-12-09
pr: 8857
opened: 2026-08-31
refs: [881, 1389]
priority: P1
cost: E
branch: chord/stale-idiom-and-normal-rows
---

## From GitHub issue 1402

Opened 2026-08-31; 0 comments.

(S-MESH orchestrator) Filed from MESH-1's dual review ([#1389](https://github.com/evgunter/cad/pull/1389)); both reviewers converged on the class independently. At frozen head `f0618c8e`:

**Chart-frame azimuth of a direction** — `w.dot(v_ref).atan2(w.dot(u_ref))` is spelled inline at `mesh/src/walk.rs:216–219` (`Chart::azimuth`, the only named home, one caller, takes a `Point3`), again at `walk.rs:1116–1118` on a `Vec3`, a third time in #1389's test helper `band_mid_az` (`walk.rs:1793–1796`), with a fourth at `step-import/src/chart.rs:213` and a candidate at `sweep/tests/verbs_sphsph_chart.rs:705`. The extractable core ("azimuth of a *direction* in a chart frame") has no signature anywhere, which is why each caller re-spells it.

**Bbox-centre conditioning anchor** — `fold min/max; lo + (hi−lo)·0.5` now has three verbatim Rust spellings (`mesh/src/validate.rs:~142`, `mesh/src/walk.rs:957–964`, `sweep/tests/revolve_common/mod.rs:166–181`) held together only by a comment ("the spelling `validate::signed_volume` uses") — the reconcile-two-spellings comment shape. The Python pair (`test_mesh.py`, `docs/guide/meshing.md`) are deliberate independent oracles and don't count.

Related observation from the same review, recorded with it: `walk.rs` now uses "anchor" in four senses (`Chart::anchor` surface origin, `walk_anchor` traversal index, `unwrap_tie`'s azimuth anchor, `loop_area`'s conditioning anchor) — whoever homes the idioms should pick the word that disambiguates.

S-MESH ground (`crates/mesh`); the `step-import` copy is U's — filed as the seam when reached. Not urgent; a natural rider on MESH-4 (issue 881's named-operations pass, which touches the same files with the same "make the compiler hold it" shape).

## Home

S-MESH: both idioms live in `crates/mesh/*` (S-MESH's territory glob), the issue names S-MESH ground, and it proposes riding MESH-4's named-operations pass over the same files.

## Re-homed at S-MESH's exit (2026-09-16)

Moved from `work/mesh/` to TESS (opened at this exit as S-MESH's successor for the tessellation kernel) when S-MESH closed (`docs/S-MESH-EXIT-WALK.md`); the item's content, id and history are unchanged.

## Three cited `walk.rs` sites are gone (TESSLIE lift-turns, PR 7303, 2026-11-21)

`mesh::walk`'s pole-to-pole band reads its columns off the loop's stored lift now, so the band's area-vector read is deleted with its helpers: the second chart-frame azimuth spelling above (the `Vec3` one in the band arm), the `band_mid_az` test helper, and `loop_area`, which was the walk's bbox-centre conditioning anchor and the fourth sense of "anchor". What remains of the idioms here is `Chart::azimuth`, `step-import/src/chart.rs`, the sweep test candidate and the two other bbox-anchor spellings (`mesh/src/validate.rs`, `sweep/tests/revolve_common/mod.rs`).

## Closed

Stale on `origin/main` `f1ad5e4675`; both idioms have a home now, and
the last loose spelling on this row's ground is repointed in PR 8857.

**Azimuth of a direction in a chart frame.** Every site this row cited
is gone: `crates/mesh/src/walk.rs` no longer exists (so `Chart::azimuth`,
the `Vec3` band-arm spelling and `band_mid_az` are deleted with it), and
`crates/step-import/src/chart.rs` holds no `atan2`. `crates/mesh/src`
holds no chart-frame azimuth read at all (`grep -n atan2`: `join.rs`'s
bulge, `cert.rs`'s cone bound, `trimmed.rs`'s cone unroll and a test
row, none of them a direction in a frame). The home the row asked for
exists: `geom::Frame::azimuth` (`crates/geom/src/frame.rs`), returning
`geom::Azimuth`. The class's remaining hand reads, across `topo` and
`geom-brep`, are ONECOPY's slate:
`work/kindstructs/frame-azimuth-waits-on-the-frame-module.md` lists them,
and `scripts/gates/atan2-sites.sh` holds the raw `atan2` spelling. The
sweep test candidate (`crates/sweep/tests/verbs_sphsph_chart.rs`, the
tilted rim's end angle) is a one-off fixture angle, not the idiom.

**Bbox-centre conditioning anchor.** `crates/mesh/src/validate.rs`
`signed_volume` reads its anchor as `lo.mid(hi)`
(`geom_core::Point3::mid`, `bracket_mid` per coordinate, which IS
`lo + (hi − lo)·0.5`); the walk's copy left with `walk.rs`. The last
spelling, `crates/sweep/tests/revolve_common/mod.rs` `probe_anchor`, now
reads `lo.mid(hi)` too (bit-identical arithmetic). Sweep for the shape,
`grep -rnE "\(hi - lo\) \* 0\.5|lo \+ \(hi - lo\)" crates`: every
other hit is a parameter-interval subdivision (`lo + (hi − lo)·t` at a
sampled `t`), not a box centre. Blind spot: a midpoint spelled
`(lo + hi) * 0.5` or `(lo + hi) / 2.0`; those are scalar parameter mids
across the tree and not this row's point-cloud anchor.

The "four senses of anchor" note went with `walk.rs`.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
