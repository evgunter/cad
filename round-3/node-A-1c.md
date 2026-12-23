Designer A, addendum: klein wall 3 itself under the prototype, ε = 1e-12 (measured; `demos/tour`, `the_bottles_two_boolean_walls_name_the_pairs_the_scene_claims`, release, 300 s).

Result: the union no longer stops at `EdgeUndescribed { TubeNotOneArc }` on edge 59v3. It runs to the end and stops at result validation:
`ResultInvalid { NotFinished { VolumeUncomputable { solid 1v1, Face 1v39, QuadratureUnsupported: "a General trim image of more knot spans than the trimmed lane measures a face under (1024)…" } } }`.

**My prediction in §5 was wrong.** I said it would reach the stop it has today at 1e-9, `CurvedPairUnsupported { InteriorLoopGuard, Cylinder, Nurbs }`. It went past that guard as well. I have not found out why, and until someone does, this is a caution against the recommendation and not support for it. Two readings, not told apart:
- the guard's "no section loop went unseen" proof reads the same side arm, and with the ε comparison gone the tangent-cornered section is now accounted for, which would be the intended effect; or
- the guard was relying on the ε-cover to refuse something it should still refuse, and the prototype silenced it.

The second is exactly my "wrong if (a)": a reader that needed the old claim. It bears on "topology loses nothing" in §4, which I rated likely on reading `SideCover`'s two callers; I would now rate that **unsure** until the guard's path is read. What I ran was the variant with the carrier tied to the side (rule (i) to (iv)); I did not run klein at 1e-9 under the prototype, so I cannot say whether the guard also passes there.

What I'd check next, in order: which reading of the guard changed (trace `InteriorLoopGuard` to its use of `side_stretch` or `one_arc`); the same test at 1e-9 under the prototype; and whether the body that reaches validation is closed and has the right face count.

The premise corrections and the at-rest measurements in the report stand. Nothing pushed or posted; the prototype is one local commit on `designerA`.
