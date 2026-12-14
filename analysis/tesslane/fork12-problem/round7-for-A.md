# Fork 12 — round 7, for designer A

Read `addendum-7.md` first (the rims chorded alike: every run meshes, removal off and on, no round on any face).

## The other designer's round 6 answer, word for word

> TESSLANE fork 12, designer, round 6. (Read round6-for-B.md only; nothing run.) Your reading of my round 5 position is right.
> 
> **(a) The case: rims cut alike mesh with removal off at both tubes; single-rim columns need removal at tube 0.1.**
> 
> *The two final states, as landed.*
> - **Rims cut alike, removal struck (the other designer's).** One principle covers rim, rims and lattice. Every node beside either rim stands at a chord's end, so the fold cannot be made at any thickness; the two-rim face meshes at tube 0.05 as well as 0.1. No removal path, no barred places, no rule for "which rim", no outcome that turns on a 0.0015 margin. The cost is in the mesh, not the code: a rim takes points it would not otherwise have, on every face the rule binds.
> - **One-rim sentence, removal kept (mine).** Meshes the two-rim face at tube 0.1 only, by a margin of thickness; refuses it at 0.05; keeps a second cure path whose only measured use is a face the first state meshes without it; and needs a rule for which rim the columns read.
> 
> *Which I hold: the other designer's, in that case.* On the merits it is the better final state, for the same reasons both of us gave for the rim sentence over removal on the one-rim cells: it acts where the defect starts, it is free of thickness, and it leaves nothing to clear afterwards.
> 
> *What I accept.* That M-f measured union columns over rims that disagree, which is no answer's final state, so it shows the cause again and not a need for removal. That the principle has to reach the rims. That the cut closes (each added point is an existing chord point's azimuth). And the answer to your second question: **if the rims are cut alike, no measured face is left that the removal is for.** On the ci set it never fires; on the one-rim cells it never fires; on the pole map it fires and changes nothing; on the two-rim body it would have no node to take. So it is struck, by the test we both signed, read on the final state.
> 
> *What I reject: asking Ev for the cut on M-f′ alone.* Your first question. The widened sentence binds every face with two rims along a chart axis, on every arm, and what would be known is one body on one surface. Three things are not known and each could change the text:
> 1. **How often it cuts, and what it costs.** Rims of one face chorded at different points are ordinary, not rare: any rim split into arcs by a vertex is chorded per arc, so a cylinder with a slot at one end already has them. On thick faces nothing folds and the cut only makes the mesh finer than it need be. `[mesh.sizing]` allows that ("refines slightly past it" where exactness is more work), but Ev should see the number.
> 2. **How far it spreads.** A rim is shared: cutting it for one face gives the same points to the edge's other face, whose other rim then takes them too. Along a stack of coaxial faces every rim ends at the union of all. Finite, but the size wants counting.
> 3. **Rims that already agree to a rounding** (the row's own body) must not be cut a rounding apart. Fork 11 left the same hazard to its unit; here it is the common case, not the edge case.
> 
> Fork 11 settled its chord cut's scope by a count over the ci set before Ev saw it, and recorded "one chord count for both rims" as not chosen by both designers. This rule is close kin to that one (shared points rather than a shared count), and Ev approved that record today. So it should go to Ev with its own count, and say that it revisits that line.
> 
> *So, in case (a), one question to Ev, asked once, after two measurements:* M-f′, and **a count of the rims-alike cut over the ci set and M-h's arms**: faces with two or more rims along one chart axis whose chord points differ, by surface kind; chord points the cut would add (after closure); and, with the cut made by hand split or by hack, outcomes changed and triangle counts. Its result sets the sentence's scope: every arm if clean and cheap, "on a torus face" otherwise, stated as a measurement as fork 11's three surfaces are. The probe is returning results within minutes, so waiting costs less than asking Ev twice, or landing a kept removal that the next fork strikes.
> 
> **(b) The other results.**
> - *The rims-alike body refuses either way.* The one-rim sentence stands and the two-rim face is a row with no cure named. The removal then turns on the single-rim runs. I sign the other designer's conditional with one word fixed: keep if **either** single-rim choice meshes tube 0.1 only with the removal (the unit must read some rim, and the outcome should not depend on which); strike if both mesh without it or both refuse with it.
> - *It meshes only with the removal.* Keep, in the every-lattice-node wording, one-rim sentence, two-rim face a row. Both of us already hold this.
> 
> **(c) I agree with the other designer**, with the scope left to the count. The one text, for the case in (a):
> 
> > ⟦scope, from the count: nothing, or "On a torus face,"⟧ The rims a face has along one of its chart's axes, and its lattice, divide that axis as one: each such rim's chords are cut at the other rims' chord points, and the lattice lays a line through each of them, keeping its step past the rims' ends. Today's means: a face's columns are read from its rims' chord points, and a rim's chords from the other rims of the faces it bounds along that axis. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.
> 
> and the second paragraph of "The lattice keeps clear of the boundary" is struck whole, with its code.
> 
> To be added to `For Ev` beside it, in plain words: this cut makes some meshes finer than they are today, by ⟦count⟧; it revisits "one chord count for both rims", which fork 11 recorded as not chosen; and it strikes a rule signed on PR 8761 the same day, because with rims and lattice on one division no measured face reaches it.
> 
> If the orchestrator must go to Ev before the count is in, I would not send the widened sentence. The split, as Ev should read it: *One designer would ask now for the rims to be cut at each other's points on every such face and the removal struck. The other would ask now only for the lattice to follow the rim, keep the removal for the one two-rim face measured, and bring the rims' cut back with a count of what it changes.* I expect the count to close that.
> 
> ## For the orchestrator
> - Run order I would use: M-f′, then the count above, then M-h; the single-rim runs matter only if M-f′ refuses.
> - M-f′ should also report the rims' point counts before and after the cut (7 and 9 before; I expect 13 or so on each after), and the outer face 2v5's rounds, which were 4 fold rounds before.
> - Tell the chord-lens-cut lane that a second cut in `chords::tighten` is under discussion, not decided.

## What is asked

By the orchestrator's reading, the two round 6 answers hold the same final state in the case addendum 7 reports: the rims a face has along a chart axis and its lattice divide that axis as one, each rim's chords cut at the other rims' chord points, the lattice through all of them, and the removal paragraph struck with its code. Both make it conditional on a count of the cut over the ci set, which the implementer is running now.

1. Is that reading right of you? If the other's answer, or addendum 7, moves you on anything, say what and why.
2. **Before the count is in**, say what it has to show. For each thing it reports (faces with two or more rims along one chart axis whose chord points differ, by surface kind; chord points the cut adds after closure; outcomes that change; fold and correction rounds; triangle counts before and after; rims that agree to a rounding but not bit for bit), name the result that would make the sentence bind every arm, the result that would scope it to the torus, and the result that would make you withdraw the cut and fall back to the one-rim sentence with the removal kept. A rule fixed now is worth more than a reading made after the number.
3. Is anything else needed before Ev is asked: the other arms with a rim along a chart axis under the columns change (M-h), the thinner tubes, the single-rim runs? Name only what could change the text Ev signs.
4. Your `## For Ev` as it would stand if the count comes back clean, with a named blank wherever a number from the count goes. Lead with the decision; say in plain words what Ev is being asked to sign, that it strikes a rule Ev signed on PR 8761 the same day and why nothing measured needs it, and what a mesh gains in triangles. Ev reads on a phone and has not followed the measurements: define each term, and keep it under 60 lines.
5. `## For the orchestrator`: what the unit that builds this owes (the cut by identity and not by tolerance; where in the chord pass it sits beside the lens cut; closure across shared rims; what is removed), and rows to file.

Send your answer to the orchestrator as before. At most 120 lines.
