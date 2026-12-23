---
id: a-lofted-lunes-mesh-digest-differs-from-its-pin-on-one-box
kind: issue
title: The last digest pin of the collapsed-side class differs on one container, on main and on the gate alike
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding (EMBEDGATE, 2026-12-23)

`mesh` `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
fails on one cloud container (Intel Xeon, 2.1 GHz, `opt-level` 1, default
ε): the last of its eleven digests, "lune, last slab", reads
`0x7905cf3cf8213d2f` where the pin is `0x186795311a91e0a1`. The other ten
match.

Main and `embedgate/merge-main-3` read the same eleven digests there, so the
at-rest gate does not change the body. The failure annotations of the
nightlies of 2026-12-22 and 2026-12-23 do not name the test.

**A guess, not checked:** the fixture's section is an arc of bulge
`FRAC_PI_8.tan()`, taken from the platform's maths library
(`work/green/platform-dependent-test-pins-from-std-transcendentals-in-fixtures.md`
is that class). "Lune", built from the same section, matches its pin.
