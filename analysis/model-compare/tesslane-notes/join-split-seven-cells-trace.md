PR 7573: trace of the seven cells at 0.434 of base (box0.2 h0.03 az90 at lat76 δ 0.1–1e9, lat±70 δ 0.1).

Verdict: these cells are the three-face family itself, reached only in part by the trigger. They are not a (c), and main plays no part beyond being the base.

Tree and controls: merge head plus local switches, ε 1e-9. Controls on the same binary: trigger off (`JS_NOPAIR`) and chart midpoint (`JS_CHARTMID`). Base is origin/main 985009a7b7. All runs pass `check_mesh`.

Per-patch signed-volume shares, lat76 δ 1e9:
- base: sphere 2220 tris, +5.95399e-2; box plane 1 tri, +9.03e-5; cap plane 1079 tris, −5.74066e-2. Total +2.2236e-3 (0.815 of the body).
- trigger off: sphere 1082 tris, +5.77677e-2; cap plane 1079 tris. Total +4.513e-4 (0.20 of base).
- head: sphere 2216 tris, +5.82822e-2; cap plane 3235 tris, the same −5.74066e-2. Total +9.659e-4 (0.434 of base).
- chart midpoint: refuses `FoldedTriangle` at lat76 (δ 1e9 and 0.1). At lat±70 it meshes 0.47 of base.
- The plane patches carry the same volume in every run, as they must. The whole loss is the sphere patch sitting lower: −1.26e-3 against base.

The sphere patch, point by point (rim = points the cap plane also has):

| run | lat76 δ 1e9 | lat70 δ 0.1 |
|---|---|---|
| base | 1082 rim, 570 inner, 0 all-rim triangles; inner points up to 0.0284 over the cap plane (the cap is 0.03 high) | 20 rim, 13 inner, 0 all-rim; max 0.0252 |
| trigger off (the lane's own patch) | 1082 rim, 1 inner (at 0.0003), 975 of 1082 triangles all-rim | 3 inner, 12 of 24 all-rim |
| head | 568 inner from the trigger's splits, max 0.0168; 407 triangles still all-rim | 10 inner, max 0.0206; 5 all-rim |

(Lat−70 matches lat70.)

Mechanism:
1. The lane's patch is the family's shape. The sphere is laid on its rim points alone, n−2 triangles across a 0.03-high cap. At lat76 the cap's rim nears the box face tangentially, so the chord pass lays 1,081 rim points even at δ 1e9.
   - The base's sphere is not the same lane output. Main still carries the in-lane refinement this unit retires, which put 570 interior points on the sphere at up to 95% of the cap's height.
   - So the loss against base is the unit's own retirement, the same as the family, not something main changed.
2. The pair trigger does fire here (the box face touches only a corner: 1 triangle). The cap plane takes 1,078 splits and the sphere 567.
3. It splits each side once, at the foot of its midpoint, in one pass:
   - The pieces are never re-examined, so new interior points reach only 0.0168 of 0.03.
   - 407 sphere triangles stay all-rim. They have a corner on the box's arc (an F–K point), the same three-face exclusion.
   - Result: 0.434 of base instead of the family's worst 0.018.
4. H1 and V1 are byte-identical to head here. Their extra sides are the same F–G sides the trigger already split, and a side with an end on the box arc is outside both.

So none of the forms measured, nor V1 as specified, can lift these seven cells. That would take a split that recurses on its pieces, or one that reaches sides with an F–K end. I am not building either: the ruling's V1/V2 measurement now runs as specified, and these seven cells will show under both as they do here. I have not re-taken the cell on c58b8f5294 (its own merge-base). If you want that control, say so; it costs a base build.
