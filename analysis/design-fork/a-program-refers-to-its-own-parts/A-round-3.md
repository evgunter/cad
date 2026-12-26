# Round 3, designer A: the tangent seam

**Recommendation: (i), the mark (likely). It is today's ratified behaviour with `Start` re-spelled, so it is no separate question for Ev.** What does change is in the seam fillet, and belongs under that question.

| Test | (i) The mark fills the slot | (ii) Reading the entry's direction declares |
|---|---|---|
| Inside a loop: `arc_onto(p, d)` then `.angle(d)`, one `d` | One rule. A shared `d` declares nothing, and the author says `.tangent()`. At the seam the author says the mark | Two rules. The shared `d` is refused inside the loop and declares at the seam. To be one rule, `.angle(d)` would have to declare too, and the smooth joint would no longer be *said* |
| §4 item 2: declared by `.tangent()`, `.cusp()`, `Start.arrives_tangent()` or a fillet's own construction | Fits. The mark fills the slot, so it declares and constructs, as `.tangent()` does | Adds a fifth way, except in the seam fillet |
| Seam fillet | `ends_at(entry, mark)`. `ends_at(entry, the entry's direction)` is refused, and the refusal offers the mark | `ends_at(entry, the entry's direction)`. This is (ii)'s best case, since `along(Start)` needs no mark today |
| Ev, 2026-09-02 | Fits: one arrival declaration, taken by every closing verb, `arc_onto` included | Departs from it: some closing verbs would have a second declaration |

- **Where Ev's words stand.** They are records of a chat, in the longer page (`91c30c8bf1^1`): §2 *Closure*, the §3 table row for `Start.arrives_tangent()`, and §6 PQ4 ("RULED — Ev, in-chat, 2026-09-02"). I know of no comment by Ev that holds them. On main the principle is §4 item 4, without the attribution. The ruling was that there is one token and not two. It did not weigh (ii).
- **What the slot does today.** The same page: where the target carries its direction, the token is "written in place of `Start(dir)`" and supplies it, "what `.tangent()` is on the departure side". That is (i).
- **What (ii) has for it.** A read is something the author wrote, so it is no coincidence of values. That is a fair ground, but it holds inside a loop too, and there the ruled text still asks for `.tangent()`.

**To record under the seam-fillet question:** today `along(Start)` needs no declaration. As `ends_at`, its slot takes the mark, or a written direction for a last side that meets the entry at a corner. If Ev prefers (ii), nothing else in the design moves except the ring below.

## The rounded ring with `ends_at` inside the run

**Correct about the pieces, but not under (i).** Every copy does draw run in, arc and run out, so the piece list needs no values. But the last copy ends at `P[0]` along `D[0]`, a plain read, so under (i) its seam is an undeclared smooth joint and refuses `SeamTurnWithinTolerance`. The inner joints are said by the next copy's `.tangent()`, and the last copy has no next. Under (ii) the ring closes as the other report wrote it.

Under (i) the close stands after the run, in either of two forms:
- **`along` in the run, over `0..N−1`**, then `.tangent().line_to(entry, mark)`. One extra vertex, at the entry, as today. This is the one to show.
- **`ends_at` in the run, over `0..N−2`**, then `.tangent().fillet(Ahead, r, ends_at(entry, mark))`. A vertex in every side.

The sharp ring still closes inside its run in both cases, because its seam is a corner.

## Other remaining differences, neither for Ev

- **`Next` on the surfaces.** The other report keeps the word as sugar. I would not: it means `k + 1` in one ring and `k + 2` in the other. A ring helper that writes the reads is enough. This is the façade's choice.
- **"No pose is constructed from an index".** I agree that it should be scoped to placements in the diff.
