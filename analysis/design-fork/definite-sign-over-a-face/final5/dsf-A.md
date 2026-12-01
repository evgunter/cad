# Are the two kinds of definite sign represented differently?

## 1. The fact, on this tree (read in the worktree; nothing built)

- **`geom_core::k_stats::decide_across`** returns `Result<Sign, Indeterminate>` (`decide_across_reported` adds a `MarginDiag`). Its `Positive` and `Negative` are the every-point kind: its doc says "a definite sign holds at every point". It is a bare `geom_core::Sign`.
- **The split's `face_alignment`** returns `FaceAlignment::Oblique(MarginDiag)`, decided through `decide_magnitude_reported` (`Magnitude::Positive`, unsigned). `rules.rs` turns it into `WallReading::Clear(MarginDiag)`: rule (a) stays silent, and rule (b)'s `wall_graze` maps `Clear` to `side.opposite()`. It is the some-point kind and holds no side and no point.
- **The pair door** returns `PairVerdict::Apart(Decided)`, where `Decided` is `{ sign: Sign, margin: MarginDiag }`. `relation()` flattens it to `CarrierRelation::Distinct`, shared with `TwoKinds`. Some-point kind.
- **`torus_pair_witnessed`** returns `CarrierVerdict::Apart(Decided)`: the same variant as the plane ladder's tilt rung. One is read at a boundary point of a face, the other at a ball's far side, and the value does not say which.
- **A split vertex's class** is `PlaneSide` (`Above`, `On`, `Below`), from `PlaneSide::of_sign` of the vertex's own offset (`classify_vertices_margined`, row `split_vertex_side`). The extent is one point, so the two kinds are the same claim there.

**Can a consumer tell which claim it holds? No.** Both kinds arrive as a `Sign`, a `Decided` or a margin. The nearest thing to a difference is an accident: `face_alignment` goes through `Magnitude` and the plane ladder through `Sign`, which is why the ladder carries an arm for a norm decided negative (`unreadable_norm`).

**A consumer that needs the first:** the plane×cylinder section. `ruled_gap`'s `Negative` becomes `PlaneCylinderSection::Empty`, so no section is minted over the reach; that is true only if every consumed point clears. It gets the first, from `decide_across`.

**Consumers that need only the second:** rule (a) staying silent on `Oblique`; the glue door sending `Apart` to `distinct`; the merge's `unglued_pair_verdict` leaving a `Distinct` pair; `rest_pair_verdict` ruling a rest out as `TwoCarriers`.

**Does any consumer take the second where it needs the first?** None of those I read. The nearest is the review's M-1, where `Clear` was read over the face and used along the contact: the wrong extent, not the wrong quantifier. This is not a census, and nothing in the types would stop one.

## 2. The final state

Two types, and it is one word hiding two claims.

- They are not one thing to every consumer (the `Empty` section above), and the implication runs one way: every point past the band proves some point is, never the reverse.
- Only the every-point kind is a sign of the extent. An extent that is past the band at some point can be past it on both sides, where the plane crosses the face. What it has is a point and that point's side.
- So **"a definite sign" keeps to the every-point kind**: one side, three-way with Zero, what `decide_across` returns. **The some-point kind is "apart"**, the tree's own word (`PairVerdict::Apart`, `CarrierVerdict::Apart`). It is a type of its own that holds the point it was read at and that point's signed stand-off, and it has no mint from a width. A definite sign converts to apart at any held point; nothing converts back. (Not "clear" for the every-point kind: `WallReading::Clear` is a some-point claim today.)

My first report proposed half of this. Its "a definite sign carries its point and that point's signed stand-off" is the apart type. It gave the every-point kind no type, because I did not have that kind until round 3. For a single point the two coincide, so a vertex's class stays a sign.

## 3. The text

In `final4/text.md`, the consumed-extent bullet. From:

> A Zero says every point stands within the band. A definite sign says either that every point stands past the band on one side, or that some point does. Where a verdict acts on every sign and none is proved, the reading is in band and is refused as one.

To:

> A Zero says every point stands within the band, and a definite sign that every point stands past it on one side. That some point stands past it is a third claim, apart, and a type of its own: it holds its point and that point's stand-off. A definite sign proves apart; apart proves no sign. Where none of the claims a verdict acts on is proved, the reading is in band and is refused as one.

No other sentence of that text names a definite sign. One sentence outside it does: PR 7926's "a definite sign [stands] over any extent that holds the one it was read over" is the some-point claim and would read "apart stands over any extent that holds its point".

## 4. For Ev

Today, no. Both reach their consumers as the same things: a `Sign`, a `Decided`, a margin. `decide_across` hands back the every-point kind as a bare `Sign`; `face_alignment`'s `Oblique` and the pair door's `Apart` are the some-point kind, and `Apart` holds the torus's reading at a face point and the plane ladder's reading at a ball's far side in one variant. No consumer I read takes "some" where it needs "every", but nothing stops one.
Under the text as I would now word it, yes: two names and two types. "A definite sign" is the every-point claim, the only one that is a sign of the extent. "Apart" is the some-point claim and carries its point. The first proves the second and never the reverse, so one name for both was one word for two things.
