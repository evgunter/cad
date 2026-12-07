# Design question, a weighing round — how does editor-core name a coincidence row keyed in a Boolean result's own cells?

You are a further designer, dispatched to weigh two designers who have not converged. Read `docs/prompts/designer.md` IN FULL first; it binds you. Then read `briefs/fork-result-cell-names.md` on this branch: the original statement of the problem, and the sources it lists.

**Where the two designers stand after two rounds.** Their positions have crossed twice: each adopted the other's answer, then moved back. So the arguments are still live, and a question beneath them may not have been asked yet. The orchestrator's condensation of each one's latest report follows.

**Agreed by both:**
- The panic's premise ("only the census makes a result cell") was wrong.
- The half revolve's caps row (`SmoothJoin`, `Body::one_record_across`, called from `sweep/src/revolve/partial.rs` `finish_partial`) is decided by the revolve about two cells it made, with no input cell beneath them. Naming both caps by the profile piece collapses them, so rung 1 of the door's prover would prove a θ≠π turn structural, falsely. The caps need names that tell them apart (`Cap(Start)`, `Cap(End)`), including their pose. That is filed as `work/coincide/a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document.md`.
- No door today mints a result-keyed row for anything but `OnCarrier` / `SameOriented`. The writers are the census, the parting's `edge_on_face`, and `one_record_across`.
- No repro of the panic on main was found. Three attempts stopped earlier at other refusals.

**Position I: input keying, enforced by type.**
- The parting's row is keyed in its operands' cells: the operand edge, the operand face, and where two operand cells merged, the one whose description the result keeps (DESIGN's fixed rule).
- The Boolean's and the split's rows hold only Input|Tool, by type. `NamedCell` is unchanged. [coincidence.door] holds as written.
- The caps get their own row kind for cells a sweep made, decided on the caps row.

Reasons:
- The parting's verdict (`holding`, `edge_on_face`) reads only the operands' carriers. They are unchanged by merge or division. The only made thing that enters is the span the margin is sampled over, which for analytic carriers changes the margin, not the truth.
- `split_on_row` already keys the same kind of fact as Input × Tool.
- The recourse edits the operands, so naming them points at what the user wrote.
- Non-carrier relations that input keying can't express (a Meet at a minted vertex, a span tangency, CommonFoot) are hypothetical today and should refuse typed when they arise.

**Position II: key each cell as the deciding operation read it, with a made-cell `NamedCell` variant.**
- An input's cell takes the name of the read it entered through. A cell the operation made takes its name on that operation's own result.
- The parting keeps result keying, since it reads after its own merge. The split keeps input keying (it reads before surgery). The caps take `Cap(Start)`/`Cap(End)`.
- [coincidence.door] is amended to say "as the deciding operation read it: … a cell the operation made by its name in that operation's own result".

Reasons:
- The caps need the made-cell name anyway, so input keying for the Boolean is a second rule beside it, exact only for OnCarrier on analytic carriers. One rule covers the census (named through its arrivals), the split, the parting and the revolve.
- A made cell's construction is its name, so `Cap(Start)` ≠ `Cap(End)` keeps rung 1 safe.
- The soft spot, by its own account: naming then depends on when the operation reads, so moving the parting's read before its merge would rename its row.

**Weigh them from the tree.** Do not just pick one. Find the question beneath, if there is one: for example, what a row's cells *are* (what was read, what was decided about, or what the user can edit), and whether the caps and the parting are the same kind of fact. Then say which final state is better, or a third.

Specific things to settle:
- Is "the parting reads on its result" true of the *verdict*, or only of where the code stands when it reads?
- Would Position I's caps "row kind" end up as the very made-cell variant Position II proposes, making the difference only where the Boolean's row is keyed?
- What does each final state let a future door do wrongly?

Work in a scratch clone of your own; push nothing. Report ≤120 lines, with `## For Ev` and `## For the orchestrator` as `designer.md` says, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. No model names; no email or personal identifier anywhere.
