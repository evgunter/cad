# Round 2, designer A

## Recommendation now

**Take B's formulation, and keep my test for which end a wall gets.**

> `shell_open(B, t, Open)` is the body less its offset, where a kept face moves by t and an opened face by nothing. Where two faces moved by different distances meet at a crease, the wall ends where their moved surfaces meet. Where they meet smoothly **or nearly so**, or their moved surfaces do not meet at a crease near the edge, it ends in the strip of normals between them (B's *ribbon*, my *square end*).

"Crease" is an angle whose sine is at least a fixed value (today 1/3), at the edge and where the moved surfaces meet, all along both. Edges whose two faces move equally keep the closed shell's rule and are never asked.

`sure`: the decision must not sit at the contact class (smooth or crease). `likely`: a fixed angle is the right replacement. `unsure`: 1/3.

## What moved me

1. **Unequal distances, with F at 0.** This is better than my "wall of the kept faces". It puts the closed and opened shells in one form and says why only these edges need a rule. It also covers walls of different thickness.
2. **F's inward offset should never be made.** I had this as a side remark. B's `RadiusFloor` example makes it part of the design: opening a round of radius ≤ t should not inherit a refusal about a surface the answer never contains.
3. **Concave creases exist today**, as the bulging-cap test. I had left re-entrant edges `unsure`. At moderate ones I now agree: the wall ends on F's surface beyond F's edge.

**One correction to B's sentence.** Read as a region, `B − offset(B; d)` does not open at a ribbon edge. On the twelve-edge block the rounds' offset tops out at z = 28, so without the ribbons as part of its boundary the region stays closed. The ribbon must be in the definition, as in the sentence above.

## New measurements (`f64`, default tolerance)

**Cylinder r = 0.5, h = 0.6 under a spherical cap, cap opened, t = 0.05**

| crease at the junction | today, and under B's rule 1 |
|---|---|
| 0° | refuses (B: flat end at height 0.6) |
| 0.0001° | **builds, lip up to 0.8179**, volume 0.14303 |
| 0.1° | builds, lip to 0.8171 |
| 1° | builds, lip to 0.8094 |
| 15° | builds, lip to 0.7219 |
| 45° | builds, lip to 0.6454 |

**Block, two verticals rounded at 0.4, side wall between them opened, t = 0.2**

| crease beside the wall | today |
|---|---|
| 0° | refuses, `Tangent` (B: ribbons) |
| 0.1°, 1°, 10°, 25°, 58° | refuse at the lift, `NoRoot`: the moved surfaces do not meet |

## B's arguments against a fixed angle

- **"An invented constant; the band already exists. `[intrinsic.no-guess]`"** Not persuaded.
  - `[no-guess]` governs a verdict the geometry leaves open. Here the geometry is decided, and we are defining what the operation means.
  - The band is a few ε wide, so it separates nothing a person can see. By the first table, a cap one ten-thousandth of a degree off tangent gets a 0.218 lip tapering to an edge of about 26°. The exactly tangent one gets a flat end.
  - B rejects that very lip as "the wrong body" at tangency (premise 4). It is the same body at 0.0001°.
- **"The present rule has no limit to be continuous with."** True of the present rule. It is an argument for replacing that rule near tangency, not for putting the jump there.
- **"The switch would depend on t" (against ribbons exactly where no section exists).** Partly fair. My second test, where the moved surfaces meet, does depend on t. But so does B's outcome: the same edge gives a lip at one t and a refusal at another. With a missing section, the choice is a square end or no body.
- **"The crease cases are unchanged from today."** True of B and not of mine: shallow creases that build a long lip today would change. Nothing is released, so that is not a reason.
- **"Contact class has one reader."** Mine is a different question (is this crease steep enough to carry a lip), so it adds no second reader of the class. The same whole-edge bound serves, with the sine held clear of a constant and not of zero.

## My arguments against B's rule

- **Answered:** none, as far as I can see. B's report concedes the jump at 0 and the finite angle at which the section disappears.
- **Conceded by me:**
  - The constant is a real cost, and B's rule has none.
  - My "no lip wider than 3t" holds only beside a flat neighbour.
- **Unanswered:**
  - **Ordinary creases beside a curved neighbour refuse.** At R = 4, t = 2 that is every angle under 60°. No tangency is involved, so naming the edge gives the person nothing to do except thin the wall or reshape the part.
  - **Imported fillets.** A fillet written slightly off tangent is a decided crease, so under B it refuses or grows a long lip, while the native part opens cleanly. (`likely`: I measured the off-tangent geometry, not an imported file.)

## Where the two rules give different bodies

| Case | B | Mine |
|---|---|---|
| Cap 0.1° off tangent on the cylinder, t = 0.05 | Cylinder with a curved lip 0.217 high, tapering to an edge | Plain cup with an almost flat annular end, 0.05 wide. Volume ≈ 0.1214, against 0.1429 |
| Block with rounds 0.1° to 58° off tangent beside the opened wall, R = 0.4, t = 0.2 | Refuses | Same body as the tangent one, end faces at right angles to the round |
| Rod of radius 10 with a flat cut 1 deep, flat opened, t = 2 (crease 25.8°) | Refuses: the moved cylinder (radius 8) never reaches the flat (at 9) | A slot 8.72 wide at the outside, with two end faces 2 deep on radii of the rod |
| Flat top beside a flat 10° slope, t = 2 | Lip 11.5 wide on the top | No lip. End face 2 deep, square to the slope |
| Flat top beside a 2° slope, t = 2, top 50 wide | Lip 57 wide, so it refuses | Opens, as for 10° |
| Crease in the band, or smooth along part of the edge and creased along the rest | Refuses | Square end |
| Flat neighbour at a crease whose sine is within the band of 1/3 | Lip | Refuses |

**Same body under both:** every exactly tangent case; boxes; 45° and 30° chamfers; ordinary draft; the tub; adjacent openings.

## The remaining difference, in two parts

**1. A decided crease where the moved surfaces do not meet: refuse, or ribbon?**
- This needs no constant, and I think B can accept it without giving up the contact class.
- What settles it: whether the ribbon is a correct wall there. It is, by B's own reason: it is the fill that keeps the wall exactly t thick and "reads nothing but the edge and its normal". Nothing in that needs a tangency.
- `sure` that it should be a ribbon.

**2. A shallow crease where they do meet: long lip, or ribbon?**
- What settles it: may the answer jump at tangency? If two parts nobody can tell apart may open to visibly different bodies, B's rule stands and needs no constant. If not, the jump has to sit at some angle people do not aim for, and a constant is needed.
- `[verdicts]` accepts jumps at a verdict, so no clause forbids B's. My case is the first table: here the jump sits on the commonest input.
- `likely`.

**Fallback.** If Ev rejects a constant, take part 1 alone: smooth → ribbon; crease → where the moved surfaces meet; crease where they do not → ribbon. It is coherent, and it opens the rod and the off-tangent block. What stays wrong is the near-tangent cap's lip and the very wide lips beside shallow flats.

**For Ev's PR.** Part 1 and the ribbon are one question. Part 2 is a second: "does a nearly smooth edge open like a smooth one, or like a crease?"

**Probe:** `/root/.local/share/cad-work/shell-designer-A/shell_design_probe2.rs`, run as an example of `crates/sweep`. The two profiles at 0.01° refused to build, so they are not in the tables. The square-end bodies above are worked by hand, not built. The worktree is clean.
