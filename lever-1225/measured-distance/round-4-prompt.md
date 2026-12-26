# Round 4: the words, and the taxonomy under them

Ev read the PR that your round 3 became (PR 11282: the text is on
`origin/lever/ev-measured-distance`, in `docs/ERROR-DESIGN.md` E3) and answered:

> the nomenclature and taxonomy here seem like they could be improved. is there
> any set-operations-inspired things we can do? like, min({d(a,b) | a in A, b in
> B}) = 5, or all({min({d(a,b) | b in B}) = 5 | a in A}) and all({min({d(a,b) |
> a in A}) = 5 | b in B}). idk if that's even getting at what you mean here but
> idk what the difference between distance and gap and miss is or whether
> they're supposed to be minima or the distance everywhere or what

So the words did not carry their meaning to a careful reader. The semantics you
agreed on is not what is asked about, though you may find that it has to move.

**Facts.** `⟨A⟩` is A's carrier, the whole plane or axis. Over two flat faces:

| written | means | who has it |
|---|---|---|
| `clearance(A, B)` | min d(a, b), a ∈ A, b ∈ B | an assertion's bounds; no value exists, a sweep decides at the bound (E3, ratified, Ev's own thread) |
| `distance(A, B)` | d(a, ⟨B⟩) the same for all a ∈ A, and d(b, ⟨A⟩) for all b ∈ B | a measure, proposed |
| `gap(outer, inner)` | signed d(b, ⟨outer⟩) the same for all b ∈ inner; negative inside the material | a measure, proposed |
| `miss(a, b)` | min d(p, q), p ∈ ⟨a⟩, q ∈ ⟨b⟩, both axes | a measure, proposed |

The table in `crates/editor-core/src/eval/measure.rs` has every pair that is
measured today, and they do not all fit those rows: `gap` of an edge and a plane
is the edge's *lowest* end, `gap` of two round faces is read at the point that
would touch, `distance` of two points or of a point and a plane is one number
with no quantifier. An author writes these in the document, in the viewer's
measure tool and in Python, and reads them in a finding, a refusal and a stackup.

**What is asked.**
1. What are the independent things that a measure or a clearance says, and what
   is the smallest set of forms that says all of them? Give each its formula over
   sets of points, for every pair of kinds that is measured today. Say which of
   today's pairs do not fit, and what becomes of each.
2. What does the author write? Give the words or the form, one line of what each
   says aloud, and how it reads in the document, in the viewer and in a finding,
   for: the cap over the wall, the boss on the beam, a rod resting on a plate, a
   pin in a bore, two bores 50 mm apart, the two struts whose axes meet outside
   both parts, and a part that must stay 1 mm clear of another.
3. What each form gives (a value that formulas can use, a rate, or a verdict at a
   bound only), and why.
4. Which ratified sentences move: E3's clearance, `[assertions.quiet]`'s table,
   CONTACT-DESIGN C5's signed gap (`crates/topo/README.md`).

Do not read PR 11282's comments beyond the one quoted above. Ev's question
probes; it is no lean towards set notation as such. Say what moved you. At most
90 lines, as your final message. Do not name your model.
