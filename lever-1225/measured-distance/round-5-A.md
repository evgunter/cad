# Designer A, round 5

## Where I stand

I take C's three forms and B's and C's word `offset`. I hold one thing: the closest-point form is the *least* of the same offsets and is signed, so it is neither a `clearance` nor (as a first choice) a new noun.

**1. "Everywhere" is one form, one direction: `offset(b, from a)`. I give up `distance` and `gap`.**
- C's point decided it. A reader who knows the mathematics reads the distance of two sets as the minimum. A reader who knows CAD reads a gap as the opening at its tightest. Each would read my round-4 defaults wrongly with nothing else on the page.
- `offset … from` is read rightly by both. The CAD reader knows an offset surface, which is every point at one distance from a surface carried on past its edges. The mathematician sees the roles in "from".
- `distance` over both operands was my concession in round 2 to a word without roles. With roles written, it is two offsets. An author who means both writes both.

**2. The closest approach of two carriers is a value. E3's reason does not reach it.**
- E3 withholds a clearance's value because the minimum over two bounded parts has no formula and the sweep never computes it. A carrier is a formula, so nothing is withheld by leaving the value in.
- It has readers: the viewer's measure tool shows a number today, and a centre distance is read by definitions.
- I would not fold it into `clearance`. It differs on the second question ("of what": carried on, not as it ends) and on sign, not only on having a value. One word that is sometimes signed, sometimes a value and sometimes 0 on overlap is a signature making three claims.

**3. A closest point, signed, is the least of the offsets: `least offset(b, from a)`.**
- It is `min σ(q, ⟨a⟩), q ∈ b`: the same set of numbers that `offset` says are all equal. The pair of words shows that. The struts are the same form with `a` an axis, which has no side, so there it is unsigned.
- **B's `clearance = 0` fails on the fact given.** A clearance is 0 over a touch and over an overlap alike. `[assertions.quiet]` admits only values of the finding's sign.
- **The open row** (`work/clear/a-clearance-claim-and-a-zero-gap-value-say-one-thing-two-ways.md`): both claims stay, and they do not say one thing.
  - `clearance = 0` says "closest points coincide, as the parts end", which is true through an overlap.
  - `offset = 0` and `least offset = 0` say "touches and does not enter, read from `a` carried on".
  - So the test that keeps a clearance `= 0` loud is right. The row closes with that table. The assertion tool, when asked for clearance `= 0` over a found contact, should offer the offset form the finding would mint.
- Since the finding mints the assertion and the author only reads it, the word has to read rightly cold. "least offset … = 0" does. "miss(edge, ball) = −1 mm" does less well, as C also doubts.

**What I would sign though not my first choice:** `miss` for the closest-point form (C); and `clearance(whole axis, whole axis)` for the struts only if it carries a value there. Not B's verdict-only version, which removes a number main reports.

## 4. The seven lines I now sign

| Case | Written | Aloud |
|---|---|---|
| Cap over the wall | `offset(cap, from wall) = 5 mm` | every point of the cap stands 5 mm off the wall's plane |
| Boss on the beam | `offset(boss top, from beam top) = 3 mm` | the boss's top stands 3 mm off the beam's plane, all over the boss |
| Rod resting on a plate | `offset(rod, from plate) = 0` | the rod's wall touches the plate's plane all along the rod |
| Pin in a bore | `offset(pin, from bore) = 0.02 mm` | at its tightest side the pin's wall stands 0.02 mm off the bore's, all along the pin |
| Two bores 50 mm apart | `offset(axis(b2), from axis(b1)) = 50 mm` | b2's axis runs 50 mm from b1's line, all along b2 |
| The two struts | `least offset(axis(s), from axis(t)) = 0` | the two centre lines, carried on, meet; reported with where |
| 1 mm clear | `clearance(P, Q) ≥ 1 mm` | no point of P is within 1 mm of any point of Q |

**The rod:** I sign C's line and not B's. A rod lying on a plate touches all along, which is an "everywhere" statement and has a rate. `clearance = 0` cannot quiet its contact (point 3). A rod standing on one end is a vertex or an edge against the plate, and the finding mints `least offset = 0` for those cells.

## E3's paragraph, as I would now write it

> **How far `b` stands from `a` is asked in one of three ways**, by two questions: of every point of `b` or of its closest, and from `a` as it ends or from `a` carried on past its edges (`⟨a⟩`: its whole plane, axis, cylinder or sphere). `σ(q, ⟨a⟩)` is the distance of `q` from `⟨a⟩`, positive outside `a`'s material and negative inside it, and unsigned where `a` is an axis or a point.
>
> - **`offset(b, from a) = h`**: `σ(q, ⟨a⟩) = h` for every `q ∈ b`, to within ε. Where `b` is round, `q` runs over the points of `b`'s wall that stand closest to `⟨a⟩`, one at each place along `b`. It is one number or it refuses, giving the least and the greatest and the angle between the parts. The number is the mean of the offsets, so neither it nor the verdict depends on how a face was made or where it was drawn.
> - **`least offset(b, from a) = h`**: `h = min { σ(q, ⟨a⟩) : q ∈ b }`, and it reports where. Zero touches and negative enters. Between two axes both are whole lines, and it is how closely they pass.
> - **`clearance(a, b)`**: `min { d(p, q) : p ∈ a, q ∈ b }`, each part as it ends. It is zero wherever they touch or overlap.
>
> **The first two are values, since a carrier is a formula; a clearance is a verdict at its bound**, as below. An offset has a rate, the mean's. A least offset has one where its closest point is decided to be one point.
>
> *Today's means:* for an offset, the spread (greatest less least, read as `b`'s range along the tilt) is decided zero, with no floor and no fixed length. That refuses some faces of which a number is true, by at most a factor of 2 in the tilt. The mean is read at `b`'s area centroid, or at its place along an axis.

- **E3's clearance bullets** stand. "The signed quantity is `Gap`" becomes "is an offset".
- **`[assertions.quiet]`**:
  - contact: `offset = 0`, or `least offset = 0` where the cells touch at a point;
  - flush pair: `offset = 0`;
  - interference: `offset ≤ b`, `b` negative;
  - axes that are one: `offset = 0`; axes that meet: `least offset = 0`.
- **C5** is retitled to the offset of one face from another. "Would touch it first" stays as the round-face sentence.

## For the orchestrator

- **Ev's to decide:** the word for the closest-point form (`least offset` or `miss`). On the rest we now agree, or it follows from point 3's fact.
- **Separable, not signed here:** C's `thickness` sugar (a plate reads −10 as an offset into material), and dropping the reading of two cylinder faces as their axes.
- **Not yet in code:** `least offset` of a flat face leaning over a plane, which needs the face's lowest point from its cover. Today's edge and round arms are the built cases.
- **Not checked:** that every edge and vertex contact row falls to one of the two offset forms; B and C flag the same. Nothing was built.
