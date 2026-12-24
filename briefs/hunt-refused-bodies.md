# Hunt: valid bodies that the rest ask refuses (PR 10220)

**The question.** The kernel proves that a finished solid does not pass through itself (`topo::clearance::embedded`). PR 10220 adds an ask: where an edge leaves a neighbour face and runs on, the stretch between (the **rest**) must be shown to stand clear of that face, by more than ten times the tolerance's error band. It has shipped nothing yet. **What it must not do is refuse an ordinary body that main accepts, or take a minute over one that main reads in seconds.**

Three classes were found one after another, each on a body that nobody had asked before:

1. a donut cut by a rod across its tube (runs out of its pair budget);
2. a rod with a round cross hole, turned (runs out of cuts, its low end at 9.93 of the 10 bands needed);
3. a loft that turns about a hinge by 4.5 rad or more, beside its wall's collapsed side.

Each has a lane. **You look for the fourth and the fifth**, and say how wide the first two are. You mend nothing.

**The tree.** `embed/rest-ask-scratch-feet` at `230b557134d`: PR 10220, with PR 10176 and the commit that reads a part by its feet once (untested), and a review's probe. Branch your own from it: `embed/rest-ask-hunt`. Do not merge it anywhere.

**The probe.** `crates/sweep/examples/rest_ask_review_probe.rs`: families of bodies, each asked whole. `PROBE_MUT=rest_off` turns the ask off, `PROBE_MUT=log` prints each rest, `POSES=n` adds n turns. `review-probes/run.sh` runs families on and off, some at a time. Build it in release.

## What to do

1. **First, within your first run**: the class 2 family (`crossbore0.1`, `0.4`, `0.8`, all sizes, with poses) on and off. Send me the result at once. Then the donut of class 1 as a family of its own (`sweep`'s `torus_doors_join` has the body: build it in the example), with the rod's radius and offset varied.
2. **Then everyday bodies made by booleans and by the sweeps**, which the earlier hunts hardly touched: they asked mostly extruded and revolved ones. As a machinist would name them: T and cross pipes, with equal and unequal radii; a hole at a slant, and one that breaks out of a side; a keyway, a slot with round ends, a flat milled on a rod; a ball end in a plate; a dome on a box; a countersink into a cylinder; a hole through a cone, a sphere, a donut; two spheres joined; a shell of each, where `topo` has the door; fillets and chamfers by the kernel's own verbs, on a box and at a corner of three; a swept tube along a bend, cut square and at a slant; a loft between a square and a circle, straight and twisted, and one that closes to a point; a revolve by part of a turn. Unions, differences and intersections alike.
   - Each at about 1 m, 20 mm and 2 mm, as built and in at least two turns. Three sizes and three poses come before more families.
   - Compare verdict and reason, on and off, and the time. Cap each at three minutes.
   - A body that does not build, or that is refused with the ask off too, is not your subject: one line, by class.
3. **For each new refusal**: the smallest body and pose that shows it; the reason in full; from the log, which rest it is (the edge's curve, the face's surface, the span, where its head ends), and what kind of class you take it for (is the edge on the face's own carrier, or beside it? does the reading run out of cuts, or is it too loose?). Stop there and send it: another lane traces it.

**Send a message as soon as a class is found, and do not save it for the end.** The first line is `HUNT: <class>` for each, and `HUNT DONE <head>` for the last, with one table: family, asked, refused only with the ask, dearest on against off. Say plainly what you did not ask.

Rules: `_common-1222.md` beside this file, without its Verification section, since you change no kernel code. Your machine has few cores and little memory: one build at a time.
