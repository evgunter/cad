# Designer B, round 4

**I take the amendment back up: a stretch is stated where the face holds more of that edge. My round-3
withdrawal rested on a claim that A's case shows to be false.** By reading only; nothing was run.

- **Does the hole's read refuse in the rib case? No.** My round 3 said a bridge across a bore makes a
  profile holding that hole refuse at the hole's read. That holds only when the *naming* edge is divided.
  Here `b` is whole and in one hole, so the read answers. That loop holds one stretch of `a`, and the other
  is in a hole the profile does not hold. Under "another wall of this sweep" the wall stays `{step, a}`, and
  a selection of the wall off all of `a` holds on half of it in silence, which PR 10510 says refuses.
- **Wording:** *a wall is named by the edge it came from, and states its stretch where the face holds more
  of that edge.* The face is far enough: a stretch no longer on it means the face was divided, and the
  chart's own face read refuses first.
- **Its cost** (A's): a wall in the held hole is renamed when the *other* hole's stretch comes or goes. Loud.
- **A's first addition holds** (*likely*). A stretch grown into `Merged{a, x}` is on another line by
  `edge_line`, so my wording left the remaining stretch bare while part of `a` runs on elsewhere on the face,
  which `NameTable::denotes` refuses ("partly in a longer one"). `NameTable::sets_listing` exists for it.
- **A's second addition holds** (*likely*; not built). A closed edge has only a conventional vertex, which
  `Ends` skips (N2), so it has no stretch to state. Two closed edges of one name on one face are an upstream
  tie in two loops: the step id separates their walls, and a hole read by that name is `Ambiguous`.
