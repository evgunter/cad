**1. Over a box, a value found by iteration is a point, admitted by a check. It is never an enclosure, at every caller.**
- `Real::from_computed` takes one `f64`. At `Interval` it is `from_f64` (`interval.rs`), so the value is an exact point. At `Sym` it is `Sym::opaque(T::from_computed(x))`: the same point, on a fresh unknown node.
- `solved::decide_admit` mints that point, then decides the check's *residual* Zero within the band over the box. It returns `Admitted { value, bound }`, where `reach.bound` is how far another admissible candidate could lie.
- What the box certifies is that this one number reads "on" within the band at every member. It does not say where each member's own root lies.
- DL5.2 says the same: "what the value claims is … this number lies within that enclosure of the true root and reads on … never that it is the true root". Owed sites that call `from_computed` outside the door (`scripts/gates/from-computed-sites.sh`, e.g. the foot's polish in `geom::curves::on_carrier`) mint the same kind of point with no check.

**2. The last sentence is false: "its interval encloses that function's whole range".** The words that are true:
> "Such a value is one real, with one exception: an expression that contains a value found by iteration in a box of real width. That value is a single number, the same at every member, admitted for a quantity that varies (DL5.2): its interval is that number, not an enclosure of the quantity over the box. A reader may conclude from it only what its admission bounded: that it reads on within the band at every member, and how far another admissible number could lie. The quantity's range over the box is the frontier, named below."

**3. Yes, one sentence leans on the false reading:** "Where the expression gives none, it reads on the value's own."
- An expression that contains such a value, together with a moving parameter, does move. The door then encloses the iterated atom by its value, which treats a varying quantity as a constant. That is the unsoundness the read-door lane measured.
- **Words:** "Where the expression gives none, it reads on the value's own. An expression that contains a value found by iteration in a box of real width gives none: that value is read only as its admission bounded it (DL5.2)."
- **For the lane:** the door's enclosure methods must decline at an opaque atom minted over real width, or carry the admission's `bound` as an allowance. They must never take the atom's point as its range.
- **Unaffected:**
  - the E6 replay sentence (at a point an admitted value is one real);
  - the `[scalars]` edit;
  - the structural-question bullet's new clause ("built from a bracket the door answered").
