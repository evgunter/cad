# Designer A: the probe's numbers, and whether they change my answer

**They do not change my answer on question 2 (always modelled, 65%), but they change what it rests on.** The probe measures threads as general lofted splines with no screw knowledge. Read that way, a thread is unusable at one, not at a thousand. So the screw-aware work is a precondition of having threads at all, not a later optimisation.

## What each number says

- **50 / 151 / 381 s for 1 / 2 / 3 turns, and over an hour for 10.** The cut grows as about turns^1.8. A 20-turn M6 is out of reach this way. This rules out building a thread on today's booleans in any form, cut or blank-then-cut. It does not bear on the choice between the two forms.
- **Re-finishing 3 turns takes 209 s and its volume 290 s.** That is the general self-overlap and volume walk on a spline wall. It confirms the other designer's point that the wall must be stored as a screw: its self-overlap is then a flat check of the section, and its volume is section area times length.
- **A tool that leaves through the rod's end refuses at some start angles from 2 turns up.** The refusal is always the end rim against a flank, where the flank crosses the rim at the helix's 3° slope. I flagged shallow crossings as a risk in round 1. This is the case the known-in-advance section answers: a flank against a plane square to the axis is a straight line in the flank's own coordinates, so nothing is searched and no start angle is special.
- **One turn meshes to 1,990 triangles at 0.1 mm.** My ideal count was about 100 to 160 a turn, so today's mesher spends 13 to 19 times that. My earlier triangle totals were therefore low by that factor for today's code. The mesher row (`work/tesslane/a-long-helical-wall-meshes-far-under-its-delta.md`) moves from a warning to a measured cost for threads.
- **No fully threaded rod, open at both ends, was carried to a finished body.** The simplest case in the row's "done when" is untested today.

## What this does to my answer

- **Question 2 stands, with its condition sharper.** "Always modelled" was conditional on a trimmed screw wall keeping its proof. The probe shows what failing that condition costs: minutes per hole. So the first unit to build is the screw wall with its own certificate, section and volume, tried on one tapped hole whose mouth is cut. If that does not come in under about 50 ms a hole, the blank form is needed, as I said.
- **Question 3 is untouched.** A placed solid and a statement on a face would both need the same screw-aware sections.
- **Question 1 gets a measured reason.** "Custom logic for the helix" is what makes one thread affordable, so it comes first and cannot be left for later behind a general sweep.

## One addition for the PR

The body should say plainly that with today's general machinery a single 20-turn thread does not build in useful time, and that the plan depends on the kernel knowing a thread's wall is a screw. Ev asked about thousands of screws; the honest baseline is that one is too slow today.

I did not read the probe's sections past the tapped-hole table, so anything it reports after that is not reflected here.
