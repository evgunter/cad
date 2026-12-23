# Designer A, round 2

**Yes to (a), (b) and (c) as written.**

**Yes to the last paragraph, with one change to its ending.** I accept taking check 4's decision: at a folded shared crease its closing rate and the form's `b₁` are one number up to a positive factor, so it should be decided once. But "provided the reading closed at order one" doesn't say what happens otherwise, and a shared edge that is an *end* has no closing reading at all. Replace "where a rim … order one." with:

> where a rim of the sector is a shared crease, it takes the sign of check 4's closing reading rather than deciding that number again. A crease that closes past order one there refuses, undecided, naming the vertex. A shared rim that is an end has no closing reading, and the form is read there.

This is an implementer's note, not DESIGN text. The build must make check 4 return the end and the order it closed at, both of which it drops today. The curvature's enclosure still comes from the form: taking the sign from check 4 only avoids a second decision.

**B's flag on "within ε" needs no reconciling (sure).** `pencil` requires `Sign::Zero`, which is |m| ≤ `band.zero()`, and `Band::linear` sets that to ε. Code and wording agree.

With that change, this is my joint recommendation (likely).

Designer A
