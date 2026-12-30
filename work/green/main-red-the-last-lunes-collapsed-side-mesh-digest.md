---
id: main-red-the-last-lunes-collapsed-side-mesh-digest
kind: issue
title: Main red at d27a14b18: the collapsed-side class's last lune meshes to another digest than the one pinned
status: open
opened: 2026-12-24
---


`trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
(`crates/mesh/src/trimmed_collapsed_rows.rs:554`), a slow-set row (run
with `--ignore-default-filter`), is red on main `d27a14b18` at the
default eps. Ten of its eleven digests are the pinned ones. The last,
"lune, last slab", reads `0x7905cf3cf8213d2f` where `0x186795311a91e0a1`
is pinned. When it moved was not bisected. The same test was red before
at other bodies, and closed
(`work/green/main-red-four-slow-mesh-rows-since-prs-9006-and-7272.md`).

Found by SECTARMS (lane `a-lofts-wall-is-its-kind`), whose branch reads
the same eleven digests as main.
