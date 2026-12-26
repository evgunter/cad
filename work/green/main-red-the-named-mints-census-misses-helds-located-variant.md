---
id: main-red-the-named-mints-census-misses-helds-located-variant
kind: issue
title: Main red: enclosure_mints::every_variant_of_held_is_a_named_mint misses Held's Located variant
status: open
opened: 2026-12-18
---


`geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint`
(`crates/geom-core/tests/enclosure_mints.rs:96`) is red on main, in the
fast set at the default ε:

    assertion `left == right` failed: a new variant of `Held` is a new mint: name it with its search
      left: ["Advance", "Bisected", "Composite", "Located"]
     right: ["Advance", "Bisected", "Composite"]

`Held` (`crates/geom-brep/src/curve_face/cross.rs:171`) gained
`Located(crate::half_angle::Located<T>)`, and `HELD_MINTS`
(`crates/geom-core/tests/enclosure_mints.rs:58`) does not name it.

Reproduced on clean main `71ff35a37c` (`cargo nextest run -p geom-core
--test all --profile ci -E 'test(every_variant_of_held_is_a_named_mint)'`),
and still red at main `8beac7043f`. Hosted: PR 9031's run 50363150550,
`test (kernel)`. SPLICE's open
`work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`
holds the same red as SPLICE's fix to make; this row is GREEN's record of
main being red.

Found by ONEROUND (PR 9031, whose diff touches neither file).
