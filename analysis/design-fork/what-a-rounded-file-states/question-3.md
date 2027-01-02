# Round 3: Ev's answer, and one variant that no report weighed

Ev on PR 12541: to question 2 (corners healed by moving surfaces) yes; to question
3 (joint least move, in place of "the earlier record stays") yes; to question 1
(a print is held to its surfaces, its distance from what is built has no limit):
"idk, having a point move further than eps_in sounds not great... these points are
user-visible, right?" They are: drawn, measured from, placed against.

**The variant (V).** Add to the least joint move one more condition: every vertex
built lies within eps_in of its print (and every edge within eps_in of its printed
curve, if that can be had). Surfaces move, each within eps_in, only where that
condition would fail; where it already holds nothing moves. A file for which no such
move exists refuses, because its numbers miss its own stated uncertainty. The
orchestrator's argument that it is satisfiable: the writer's own solid is a witness,
with every face, edge and vertex within eps_in of its print.

You all rejected "fit the surfaces through the printed points". V is weaker: a bound,
not an equality, active only where a corner would otherwise be past eps_in.

Try to break it. In particular:
1. Is the witness argument right? Consider writers whose prints are rounded from caches
   that were already off their own surfaces, splines fitted by the writer, parameters
   and trims, and a kernel whose own tolerance was eps_in rather than its last digit.
2. Edges: can "the whole edge within eps_in of its print" be asked too, and decided, at
   small angles? If it cannot, is it right to hold vertices alone to it, and what does a
   user then see of an edge?
3. What moves, how far, and what is lost: level planes, parallels, the relations Ev said
   yes to keeping. How often is the condition active (your own draws of three surfaces at
   small angles; stacked wedges, where 2's move could itself carry a corner past eps_in)?
4. A curved surface that must move: 26 of 48 flat-loft-wall files refuse today at a
   corner of a spline wall, a plane and a drill. What is the move there, and is it a means
   that can be built soon? What should such a file do until then: refuse, as today, or
   build and report the distance?
5. Against your own first answer (no limit), and against "refuse past eps_in, as today":
   which of the three do you now recommend, how sure, and what would change your mind?

Small scripts are fine; no builds of the repository. Write at most 60 lines to
`report-<letter>-3.md` beside your other reports, then tell me the recommendation in
five lines.
