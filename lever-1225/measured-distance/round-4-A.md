# Designer A, round 4: one formula, two quantifiers, and the words that say which

## What moved me

Ev's set notation shows that we agreed on behaviour and described it with four unrelated nouns. Three things follow from writing each form over sets of points.

- **`miss` and `clearance` are the same formula**, `min d(p, q)`, on different sets: the parts themselves, or their whole carriers.
- **The PR's sentence "true of every point it speaks for" is false for two of today's pairs.**
  - A `gap` with a round inner face: the rod's points stand from `h − r` to `h + r` off the plate.
  - A `gap` of an edge and a face: it reads the lowest end at any lean.
- **C5 already words `gap` as a minimum** ("the point of the inner one that would touch it first"), while E3 as proposed words it as "everywhere". Both are ratified or proposed for one word, which is what Ev could not tell apart.

The semantics we signed does not move, except that the round case and the edge case must be said as what they are.

## 1. The independent things, and the smallest set of forms

**One object.** `Ω(B | T) = { off(b, T) : b ∈ B }` is the set of offsets of the points of `B` from `T`, where `off(b, T) = min d(b, t), t ∈ T`. It is signed, negative inside the material, where `T` has a material side. `T` is either a part's own points (`A`) or its carrier (`⟨A⟩`).

**Two things can be said of that set of numbers:**
- **least**: `min Ω`, how close it comes;
- **one**: all of `Ω` equal `v` to within ε, how far it stands everywhere. (`one` is `greatest − least ≤ ε`, which is the spread test we signed.)

**What is independent** is (a) part or carrier on the far side, (b) least or one, and (c) signed or not. Every form is a choice of those three:

| Form | Formula | Today |
|---|---|---|
| least, part to part | `min d(a, b)`, a ∈ A, b ∈ B | `clearance` |
| least, carrier to carrier | `min d(p, q)`, p ∈ ⟨a⟩, q ∈ ⟨b⟩ | the proposed `miss` |
| least, part to carrier, signed | `min σ(b, ⟨outer⟩)`, b ∈ inner | `gap` of an edge and a face |
| one, part to carrier, signed | `σ(b, ⟨outer⟩) = v` for all b ∈ inner | `gap` of two flat faces |
| one, both ways, unsigned | `d(a, ⟨B⟩) = v` for all a ∈ A, and `d(b, ⟨A⟩) = v` for all b ∈ B | `distance` |

"One, part to part" is empty: two bounded faces are never at one point-to-set distance unless they overlap exactly. That is why the everywhere forms read from a carrier, and the gloss must say so.

**Every pair measured today:**

| Pair | Formula | Fits? |
|---|---|---|
| `distance`: vertex and vertex; point and axis | `d(p, q)`; `d(p, ⟨a⟩)` | yes: one point, so least and one coincide |
| `distance`: point and plane face or pose | `d(p, ⟨F⟩)` | yes; note it is to the carrier, also beyond the face's edge |
| `distance`: two flat faces | one, both ways | yes |
| `distance`: two cylinder faces; two parallel axes | one, both ways, over the axes' stretch along the parts | yes |
| `distance`: two axes not parallel | least, carrier to carrier | **no**: a second formula under one word (agreed in round 2) |
| `gap`: two flat faces; edge and plane pose | one, signed | yes |
| `gap`: vertex and face; plane pose and point | `σ(p, ⟨F⟩)` | yes: one point |
| `gap`: sphere pairs; plane and sphere | `min σ(p, ⟨outer⟩)`, p ∈ ⟨inner⟩ | least over one ring; yes once it is said |
| `gap`: cylinder pairs; plane and cylinder | for every ring ρ of the inner along its face: `min σ(p, ⟨outer⟩), p ∈ ρ`, equal to `v` | **mixed**: least around, one along |
| `gap`: edge and flat or round face | `min σ(p, ⟨F⟩)`, p ∈ edge | **no**: a least, under the word for one |
| `gap`: edge or vertex against edge or vertex | `min σ(p, link)`, the link being the outer cell's material cone | a least; the carrier is the cone |

**What becomes of the misfits:**
- **Round faces.** `gap` speaks for the inner's *nearest line*: on each ring of the inner's carrier, the point nearest the outer's carrier. For a flat face the ring is the point itself, so one sentence covers both: "least around, the same all along". The spread test is taken along the axis, as signed.
- **Edge and face.** It is the one signed least in the table. It gets the least form's name (section 2) and keeps its behaviour. The plane-pose arm stays a one. This is the inconsistency B and C both flagged, and the taxonomy sorts it into two forms.
- **Two crossing axes.** They leave `distance`, as agreed.

## 2. What the author writes

**Two words and one modifier, in place of four nouns.** `distance` (no roles, unsigned) and `gap` (roles, signed) stay, and unmodified they mean *everywhere*. `least` in front means the minimum.
- `clearance(A, B)` is `least distance` between two parts; the ratified word stays as its name.
- `miss(a, b)` is not a new idea: it is `least distance(axis(a), axis(b))`, the same formula on whole lines.
- A face written bare is its points. `axis(f)` and `plane(f)` are its carrier.

| Case | Written | Said aloud | In a finding or refusal |
|---|---|---|---|
| Cap over the wall | `gap(wall, cap) = 5 mm` | every point of the cap's face stands 5 mm off the wall's plane | "not one gap: 4.9996 to 5.0004 mm across the cap, at 8.7e-7 rad" |
| Boss on the beam | `gap(beam top, boss top) = 3 mm` | the boss's top stands 3 mm proud of the beam's plane, all over the boss | the same shape of refusal; swapped, "the beam is not at one height from the boss's plane" |
| Rod on a plate | `gap(plate, rod) = 0` | the rod's lowest line lies on the plate's plane all along the rod | contact row: "assert `gap(plate, rod) = 0`" |
| Pin in a bore | `gap(bore, pin) = 0.02 mm` | at its tightest side the pin stands 0.02 mm off the bore's wall, all along | interference: "`gap ≤ −b`" |
| Two bores 50 mm apart | `distance(bore1, bore2) = 50 mm` | the two axes run 50 mm apart all along both bores | "not parallel along the bores; for how the lines pass, ask `least distance` of the axes" |
| Struts meeting outside both | `least distance(axis(a), axis(b)) = 0` | the two centre lines, carried on past the parts, meet | `AxesMeet` row: "assert `least distance(axis of …, axis of …) = 0`; closest 4r beyond both" |
| Stay 1 mm clear | `clearance(P, Q) ≥ 1 mm` | no point of P is within 1 mm of any point of Q | "violated at this pair of points" |

- **In the document** each reads as written, with its formula as the hover text.
- **In the viewer's measure tool**, picking two faces offers `distance` and `gap`. It shows the least and greatest offset when they are not one number, which is where the user learns the difference. Picking two axes that are not parallel offers the `least distance` with its closest place marked.

## 3. What each form gives, and why

| Form | Gives | Why |
|---|---|---|
| one (`distance`, `gap`) | a value and a rate | all offsets are equal, so any formula may use the number; the rate is the mean's |
| least to or between carriers (`least distance` of lines, `least gap`) | a value; a rate where the nearest point is decided unique | a carrier is a formula, so the minimum is closed form. Two lines not parallel always have one nearest pair. An edge parallel to its face ties, and then the one form is what holds |
| least, part to part (`clearance`) | a verdict at a bound only | the minimum over two bounded sets has no formula; E7's sweep decides against the bound and never computes it |

**The rule is one sentence: a value exists where the far side is a carrier, and only a verdict where it is a part.**

## 4. Which ratified sentences move

- **E3's clearance bullets: none move.** "The clearance is the distance between the sets" already is the formula. Add the table above it, so `clearance` is seen as the part-to-part least.
- **E3's proposed measure paragraph (PR 11282):**
  - open it with `Ω` and the two quantifiers;
  - "every point it speaks for" becomes "every ring of the inner", with the flat face as the case where a ring is a point;
  - the `miss` paragraph becomes "the least distance between two whole lines is a measure, since lines have a formula; between two parts it is a clearance".
- **C5 (`crates/topo/README.md`):**
  - "the distance from the outer face's surface to the point of the inner one that would touch it first" keeps its meaning, with "surface" read as carrier, and gains "and the same all along the inner face".
  - "It reads the same whichever is called the outer" becomes "where both orders read, and the faces lie over each other, they agree to within ε". One order can now read where the other refuses (boss and beam).
  - "A vertex or an edge has a gap too" becomes the `least gap` sentence, since an edge's reading is its lowest point.
- **`[assertions.quiet]` and CHECKS' table:**
  - "a centre on an axis, two axes that are one": `distance = 0`;
  - "two axes meeting": `least distance = 0` between the axes. The struts run shows today's `Distance = 0` quieting that row; the same assertion carries over under the new word;
  - a contact whose record carries an edge touching at a point: `least gap = 0`.
  - Contact, flush and interference between faces are unchanged.

## For Ev, and for the orchestrator

- **Ev's to decide:**
  - the modifier `least` in place of the noun `miss` (the name is Ev's; the formula table is not in question);
  - whether `clearance` stays as a second spelling of "least distance between parts". I would keep it: it is Ev's own word and the only form with no value.
- **Unchanged from round 3:** the spread test, the mean, both operands for `distance`, and the `rss` gate.
- **Not checked:**
  - that the link-read pairs (edge or vertex against edge or vertex) are a least in every arm; I read `gap`'s doc for this, not `topo::link`;
  - no build was made.
- **Confidence:** the table of formulas *sure*; that round `gap` is "least around, one along" *sure* (from `face_gap`); the words *likely*.
