Designer A — loop fixture (analysis/graze-loopfix @ d134d772fc3), my prototype (the reach window + rim departure stage; the design I dropped in round two, but it is what I have built). Partner face z in [-1, 0], cylinder r=1, cover bound stated on z. Loops first; twins follow.

RESULT: no loop cleared. All 19 tangent loop poses REFUSED; all 3 control loops LISTED.

Tangent poses, loop variant (cases 0,2,...,36 — every eps 1e-6 / 1e-9 / 1e-12, every d/a/depth):
- stage: rim row found on V-low; "no departure" in every pose (the wall goes down from the rim into the face's range, so no strip leaves the cover and nothing at the rim is excused). 40 jet reads.
- cull: the only cells dropped are v > 0.508, where the wall's box is off the cylinder by more than 10 eps in x; window = v in [0, 0.508], rim included.
- read of the window: Unaccounted, "exhaustiveness subdivision exceeded its 200000-cell budget" — the same refusal main gives on the whole rectangle.
- time: stage 5.5–7.8 s, read 47–63 s (3 at a time on 4 cores; 100–110 s when 6 at a time). The stage time is my naive 512-row box cull on a degree-5 net, not the jet reads.

Controls (tilt 0.1), loop variant (cases 38, 40, 42; eps 1e-6, 1e-9, 1e-12): no departure, window v in [0, 0.643]; LISTED — Counted, a Loop with witness (0.99995, 0.009915, -0.09845), pads 1.1e-8 / 4.2e-11 / 7.4e-14. Stage 3.9–4.5 s, read 4.3–7.5 s.

Twins so far: case 37 (1e-12 tangent twin) REFUSED, same cell budget, 55 s; case 39 (1e-6 control twin) LISTED as an Open component, no loop, 3.0 s read. I expect every tangent twin to refuse the same way (the stage does nothing on this fixture, so the answer is main's); the rest are running and I will send them.

What this says about the design: on this fixture the window prototype is safe only because it does nothing — it never excuses a rim the wall does not leave, and so it clears no twin either. It has no answer for a tangent rim approached from inside the face other than today's read. That is one more reason I hold the set-aside sweep rather than the window.

Limits: the rim is identified by sampling (65 points, |phi| <= eps) and trusted as a record; the bound is z only; nothing here exercises the in-band (eps..10 eps) branch.
