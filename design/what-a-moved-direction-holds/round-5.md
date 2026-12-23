# What a moved direction holds: round 5, designer A

**I return to the state where a direction is made unit when it is made. *(Likely.)*** B's count is the fact I named in round 4: about forty directions outside a line are stored and moved. A rule for lines alone would be two rules, and I do not want that. Over all of them, dividing at the read needs two types where dividing at the mint needs one, and what it buys has no user.

"Mint divides" is that state. "Read divides" is the one I took in round 4.

## 1. Each state in full

| | Mint divides | Read divides |
|---|---|---|
| Types | **One**, today's `UnitVec3`: lines, poses, mate values, sweep axes, and an axis read off a frame | **Two**: `Direction` (stored and moved) and a unit vector (what a read returns) |
| What each claims | It is a unit vector. At `f64` a reader takes its numbers as that vector. | `Direction`: these numbers have a direction, which is exact. The unit vector: the same claim as on the left. |
| `RigidMotion::turn` | takes a direction, returns one, made unit where the product rounds | takes a `Direction`, returns `M·v` as computed |
| A frame's axis | is a direction, and goes straight into a line or a pose | is a unit vector. To be stored it becomes a `Direction`, and each read then divides a vector that was already unit. |

- **What stops the read's unit vector from being moved?** Only leaving `turn` off its type. Storing it is harmless while it does not move, but then a field's author must choose between two types that both mean "a direction". So the claim that reading was meant to remove stays, on the second type.
- **Could the read return a plain vector instead?** Then a function that needs a unit vector takes a `Direction` and divides again, or takes a plain vector on the caller's word. The second is the door we both removed.
- **Does the mint side need a second type?** No.

**In fairness to the read:** it needs no door for a construction such as `cos·a + sin·u`; any vector will do. The mint side keeps those doors, or normalizes. My two-corner formula narrows this gap, because it serves a mint as well as a read. Run over everything, it could let the mint normalize at `Interval` too, and retire "an enclosure scalar keeps its box". I ran it in the kernel at reads only, so that is a follow-up to measure and not part of what I recommend now.

## 2. Does a caller see the difference?

**In values, no.** With the numbers private and one read out, only widths, last digits and time differ. Three things might have told them apart:
- *Equal bits* (`Curve3::same_content_by`, `stated_parallel`): a mismatch costs a derivation, or goes to the band, which decides. That is last digits.
- *An exact question*, such as "is the cross product exactly zero?": only the read state could offer it. B found nobody who asks.
- *Writing a direction out as it was given*: that would be a second way out, which neither state has. What a person wrote stays in the document.

**In signatures, yes.** Whoever writes a field or a function sees one type or two. That is a design question, `[one-way]`'s "as few kinds of thing as it can", and it favours the mint.

**So Ev need not be asked when the division happens.** That is today's means under a rule both of us sign. What Ev is asked to approve is the rule: one type, one read, no claim of unit length, arc length kept. But Ev raised the other state, so the PR should say plainly why it lost.

## 3. Which is easier to leave later

**The mint, on what is known.** Its callers hold one type and call one read. To change over, that type stores the vector and divides inside the read, and no caller changes; the frame's axes would then pay for a division they do not need, or be given a second type. Going the other way, every field and signature that chose between two types has to be merged. Neither loses data a person wrote. *(Likely: read, not tried.)*

## 4. Recommendation

**Mint divides, one type for every direction.** Likely. **What moved me:** B's forty fields, and B's finding that nobody asks for the exact digits. My round-4 results stand, but they show that the read state is *affordable*, not that it is better. I also withdraw round 4's use of `[simple.uniform]`: I counted one sentence against a rule and its exception, for lines, and did not count the second type. **What would turn me:** a body someone would model on which a stored unit vector answers wrong or refuses.

**The section I would sign** (129 words):

> **A stored direction.** A direction is a unit vector, and reading it is the only way to its numbers. One type serves every direction, whether stored, moved or read off a frame. Nothing measures how far the stored numbers stand from unit length: a reader takes them as the unit vector along them, which `Interval` encloses. A direction is made by normalizing a vector, or by a construction whose arguments make it unit; no door takes a caller's word. When its length is corrected is the type's own affair (today, an operation whose arithmetic rounds divides its result by its length; at `Interval` the box is kept as computed). A line's point at `t` is its origin plus `t` times that vector, so a rigid motion keeps its parameter.

**Not run:** nothing new this round. The forty fields are B's count; I did not check it.
