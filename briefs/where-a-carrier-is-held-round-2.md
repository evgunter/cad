# Where a carrier is held: round 2

All three first reports are in, and all three name one final state on the main points: a carrier's construction chooses its point, beside the piece; a motion maps it and nothing chooses it again; the box-centre rule goes; a cone stores a point of its axis, its radius there and its slope, with the apex derived; the cone waits for neither the anchor row nor the motion step. Those are settled between you unless you now find a reason against one.

Read the other two reports first (`design/where-a-carrier-is-held/round-1.md` on each branch, at its newest head):

| Label | Branch |
|---|---|
| A | `oneround/design-carrier-726132bd` |
| B | `oneround/design-carrier-bbc298c6` |
| C | `oneround/design-carrier-581626f1` |

## One new fact

`[ev]` PR 10985 (HONEONE's, open, unanswered; branch `honeone/cone-is-one-nappe`) asks Ev whether a cone surface is one half of a double cone, its axis running from the apex into it. `[ev]` PR 10986 (open) asks over which points a fact about two surfaces is read. Read both, bodies and diffs. You all wrote a signed radius, since a revolve gives every wall one axis direction. Under PR 10985 a narrowing wall would turn its axis instead.

## What is still open between you

1. **A cone's radius: signed, or a length that is never negative?** Say what the form is if Ev says yes to PR 10985 and what it is if Ev says no, and whether our text can be written so that it holds under both. Say too what an offset past the apex is under each.
2. **Where import puts a carrier whose stated point the session box does not hold.** A: the foot of the face's first vertex. B and C: the carrier's point nearest the world's origin, of those the box holds. Weigh it against the principle itself ("beside the piece"), against one record that several faces wear, and against `anchored_by_its_surfaces`.
3. **Points a user or a sketch states** (a split plane, a sketch's plane and the caps on it). A moves the split plane's point to the foot of a point of the body, and the caps' to a vertex of the profile. B and C leave a stated point where it was stated. A's table has two native bodies that refuse at the least ε because of it. Is the principle "beside the piece" there too, or is a stated point the user's?
4. **Is a sentence needed in "Re-posing"** for the apex as a quotient? A adds one. B and C say that the clause already covers it.
5. **The text.** Below is a draft that joins your three. Sign it, or give the exact words that you would change and the reason.

> ### Where a carrier is held
>
> **A carrier is held at a point that its construction fixes, at or beside the piece it serves, and that point is part of the carrier from then on.** Where the geometry has a point of its own, as a sphere's centre, it is that one. Any point of a plane, a line or an axis would serve, so there it is a choice, and the choice is made once, because the carrier's chart, and every number stored in it, is measured from that point. A rigid motion carries the point with the body and changes no coordinate in the chart, and a copy and a trim keep it. Two records of one carrier may be held at different points, so whether they are one is decided, and never read off their numbers.
>
> A file's own point is kept where the session box holds it. Otherwise the import restates the carrier, before it stores anything in its chart.
>
> A cone is held at a point of its axis, with its radius there and its slope, and at its apex where its piece reaches it. Its apex is otherwise derived, and is asked for only by a reading of a piece that reaches it.

With it, the last sentence of "Stored lengths" (a cone's apex is not asked) goes, and "The consumed extent" takes another example than an apex.

## What to send

At most 60 lines, `design/where-a-carrier-is-held/round-2.md` on your own branch: your answer to each of the five, what moved you and whether your own argument was answered, and anything in the other reports that you think is wrong. Then a short message with the head. Do not name your model anywhere.
