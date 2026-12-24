# Designer B, after designer A's round 4

**Final position (likely): unchanged in principle. Hold the wall exactly wherever the kernel can read the exact net; fit only past that.** Two changes to the means: arcs meant to have one angle are first given one weight by a named decision, and I take A's point that a two-section loft always has a low-degree exact net.

## What moved me, and what did not
- **Moved: the limit's cost is real** (point 4 below), and so is A's point about two sections.
- **Moved: speed is off the table for both of us.** A is right that Boolean plus mass is level at three angles and favours the fit at five.
- **Not moved: my main argument was not answered.** I said that "differing angles" is no limit of the kernel, so A's rule approximates where nothing requires it. A replies that the exact net would be "manufactured". It is the same surface rewritten over a common weight, with nothing approximated. A counts my gain as "a quarter of a Boolean's time". The gain I claimed is exactness: STEP prints the wall itself, the cap rims stay closed-form, an offset has an exact base.

## 1. Rounding: common, and it hurts A's rule at three stations
I copied the arithmetic (`sugar.rs`, `segment_curve`) into Python at f64: 4000 random arcs, each scaled along a taper. Python's libm may differ from the kernel's in last bits.

| How the arc is authored | 3 stations: all one weight | 17 stations: all one weight | 17 stations: more than 5 weights |
|---|---|---|---|
| through a point, scales in even steps | 12% | 0.3% | 55% |
| tangent to the last leg, even steps | 32% | 5% | 18% |
| a stated bulge, or a full circle | 100% | 100% | 0% |

- **It reaches our own tour.** `demos/tour/src/skinned.rs` lofts one outline at scales 1, 1.6, 1. Its two weights come out one bit apart (`…3c3c` and `…3c3b`).
- **A's rule on bits** makes that loft a fit, along with 88% of three-station tapers through a point. On the table's circ2 that costs 14.4 s against 4.4. A's "commonest loft, circle to circle" is safe.
- **My rule on bits** keeps every three-station case exact, at degree 7 at most. At seventeen it wrongly fits about half.
- **So both rules need the decision.** Giving a section its neighbour's weight moved it by at most 5e-16 m in the model, on coordinates up to 1.5 m. That is the rounding its points already carry. The decision is a margin in metres at that scale, not at ε. After it, both rules hold these lofts at degree 3.
- **What remains:** a wrong answer there changes A's *kind* of wall. Below the limit it changes only the size of mine.

## 2. A box of parameters that straddles an equality
- **Mine, below the limit:** keep the angles as distinct. That net is exact for every member, the equal one included. This is what C6 (`crates/geom-brep/README.md`) asks: "A decision that only chose a faster lane takes the general lane."
- **A's:** A is right that the *low* net fits one member only, and that a fit serves every member. But at the equal point the `f64` lane then holds an exact wall while the box holds a fit. C6 wants the interval lane to prove what the `f64` lane chose.
- **C6 also says** "No structure decision breaks at a value that documents sit on." Equal angles are such a value, and A's rule changes kind there. Mine changes only a degree there, with the same surface on both sides.
- **Past my limit I have A's problem too,** where enough angles coincide.
- Neither runs today: at an enclosure scalar an arc's weight is no point and refuses (`CarrierWeightNotAPoint`).

## 3. When the design allows an approximation
- `[surfaces]`: "`Nurbs` is the universal kind", and a wall swept from a segment with no kind of its own "is the exact rational surface".
- O2 fits a spline's offset *because* "the offset of a NURBS is not a NURBS". O1 keeps every offset that has an exact form.
- I found no sentence that forbids fitting a surface the kernel could hold. But every use of `Approx` I found is for one that it cannot.
- A's rule would make fitting ordinary for walls that are NURBS. Mine also needs a new sentence, but a narrower one: an approximation is allowed where the exact form is beyond what the kernel can read. Either way Ev should see that sentence.

## 4. The charge that my limit is a number tuned to today's readers
- **Granted in part.** It is a number, it follows the readers, and raising it changes some bodies' kind. A's rule has no such event, and that is its real merit.
- **It is tuned to reach, not to speed.** A timing never moves it. Raising it only turns a fit into the exact wall, moves the wall by at most the bound, and changes no face or name. The document stores its recipe.
- **I prefer that to A's boundary.** Mine is met by lofts of six or more angles. A's is met by every loft whose angles differ at all, and by the rounding above.

## Confidence and what would change it
- Exact where readable: **likely**. The one-weight decision, needed under either rule: **sure**. The value 11: **unsure**.
- I would move to A's rule if the exact wall's loose volume (±1.1e-3 at five angles, against ±1.3e-5) cannot be tightened and is already poor at two or three. The exact arm would then be one that the kernel cannot read well, and by my own principle it should go.
- The uniform-weight saving is still unproved. My sketch from last round stands as a sketch. If it fails, the exact wall is slower, and the rule does not rest on that.
