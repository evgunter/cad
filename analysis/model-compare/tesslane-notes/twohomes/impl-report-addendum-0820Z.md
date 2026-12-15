one-exact-dyadic: frozen at 9490e5fa58. The full report went to you at about 08:15Z and may have crossed your 08:12Z message. It covers what D1 and E changed, what ran locally, the cost table and the hosted result. This adds the two pieces it didn't spell out. I'm pushing nothing until the fix list comes.

NOT RUN locally on 9490e5fa58:
- the slow set outside the ci profile for geom-brep and topo; I ran only the rows filtered by name;
- sweep, profile, persist, viewer and pncad-py's suites;
- the Python suite;
- the nightly-only k-lint and render lanes;
- the ε rows for sweep and topo, unfiltered.
- The hosted run covered what the gate selects: kernel at three ε, app, python, demos, tools and wasm.

WHAT A REVIEWER SHOULD DOUBT:
1. The `2^±300` cut in `line_side`. Its argument: products of three coordinates in that range stay normal, and differences are 0 or at least 2^-352, so the filter's smallest product is 2^-1004. Check that the filter's permanent and its bound can't underflow in between, and that Shewchuk's bound holds unchanged on differences.
2. Mesh's sameness with main rests on interval multiplication commuting bit for bit: `orient` now multiplies d_i·x_i where main multiplied normal_i·d_i. The instrumented hashes agree on six timing cells, which is evidence, not proof. Check that `DInterval`'s pow2 and signed-corner paths are symmetric in their operands.
3. The bounds' widths: two steps in the normal range, three below it. These are argued and fuzzed, but the normal-range argument (floor and ceil of the top 64 bits, then a +1 ulp for dropped bits) has only the fuzz behind it, with no worst case pinned.
4. That `Expansion` implements `ExactRing` at all. Its exactness precondition is the reader's to check, yet the trait's other two instances carry their guarantee unconditionally. Its only readers now are rows.
5. The ruling-B classification of 14 decode sites, oracle against helper copy. It is my reading, especially certification_door_differential counted as a helper copy.
6. `gap` without its `(1 + 1e-12)`: the rows that read it passed, but a margin that existed only "to cover truncation" is my inference from the doc.
7. The test-profile cost: one round, sphere 64×32 at +13%.
