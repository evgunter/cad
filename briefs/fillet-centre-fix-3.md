# PR 9017 (fillet-centre) — fix pass 3, after the delta read

The delta read of head `b98d73433a` is NOT-MERGEABLE-AS-IS in both states, on two demonstrated MAJORs. The report is `review/PR-9017/delta-report.md` on `oneround/review-fillet-centre-01744600` @ `080c0b4c5f2ee9abefa5bf8173d8e3bd793b4397`, and its batteries are under `review/PR-9017/battery/`. Read the whole report, and lift its bodies as rows.

What the read confirms: the window formula K·ε·R/(ρ·s) (5,518 of 5,638 verdicts at 1e-9 agree with exact arithmetic); the half-turn class boundary; one verdict in all six frames on the small-sweep rows and MAJOR 3; the lens refusing typed in all six frames under "yes"; nothing in fit or reach reading a joint's place; no rounding bound at `f64`. Nine of the downstream reds at 1e-12 are on main, and the reviewer ran them on main's tree.

Keep the half-turn refusal ONE separable commit, and say whether the "no" state's tree still exists after this pass. Merge main first. Push once.

Keep reading `docs/prompts/implementer-discipline.md` (by path) as binding. Never arm waiters or background chains for your own builds or tests. Launch anything that outlives a 600 s foreground call `setsid`-detached, and poll it in the foreground. Use private scratch and target directories only.

## Items

1. **MAJOR 1. The clearance's domain.** `arc_fillet_trims` reads the landed centre's clearance from the other offset curve for every run within min(r, the crossings' distance). That clearance is zero again at the other crossing P′. So a leg ending near P′ reads a margin near zero, although ending there would move the arc by nearly the whole spread. This refuses decided runs of 0.12 m to 3 m, and it builds the other crossing's fillet on a Zero reading. That second failure is a wrong answer: the centre lands 1.9 mm to 0.60 m off, and the loop is non-simple. It also splits frames.
   - The reviewer's bound reads to half the crossings' distance, and with it all 108 bodies build the asked fillet. Do not land a bare 0.5. Derive the domain from fit's own principle, how far the arc would move: where P_A is decidedly nearer P′ than P, the arc moves by at least |P_A − P|, and that is the margin there.
   - State the rule at the code in one or two lines.
   - Rows:
     - the reviewer's battery M bodies, as (a) and (b);
     - group 2520's six frames, as (c);
     - B1 **as authored**, with its leg not lengthened. The body's "the s factor" reason is withdrawn.
     - one row that goes red if the domain's upper half comes back. Today a mutant there survives.
2. **MAJOR 2. The pair's other corner.** A corner-side candidate at the pair's OTHER crossing still aborts the resolve when its fit is in band. That is 16 structured bodies at 1e-6, and 2, 5 and 4 random ones, all of which main builds.
   - It is the first read's MAJOR 1 again: a candidate that is not the fillet asked for does not decide it.
   - Make the rule one statement: which corner a call asks is decided once, and only that corner's candidates' readings can refuse.
   - Then look at NOTE 5 (random 1e-6 body 1097), where the pick now prefers the other corner's sliver over the asked fillet. Say what the one rule gives there and pin it.
   - Rows: body 536, and the random bodies.
   - Fix list 1's item 2 said "anything else is 0". Report the built→refused split again, by cause.
3. **MINOR 3. The half-turn recourse must build when followed** (`[tolerance.recourse]`).
   - Today `largest_fitting_radius` names a radius larger than the asked one (1.00674 for 1), and 400 of 400 refuse `AnchorOutsideTrimmedExtent` when it is followed.
   - The radius named is the largest that fits both the offset curves and the legs' extents.
   - The sentence's recourse follows the radius actually named.
   - Print the two radii so they can be told apart (the lens prints "30 m" twice).
   - Row: follow the named radius on a sample of the reviewer's 400 bodies, and every one builds.
4. **MINOR 4. Rows for the surviving mutants:** `Leg::turned` on the unsigned sweep; a Zero fit on the INCOMING side keeping the crossing's centre (the row must read the centre); the domain's upper half (item 1).
5. **Fix list 1's items 1, 2 and 5, which were fixed only in part.** Finish them, or say for each what is left and why.
6. **NOTE 6.** "Within ε of the asked one" fails beside ρ's band (up to 3.3ε). The README's sentence says where it holds.
7. **Downstream.** Nine of the named reds at 1e-12 are on main. Say in the body which are, by name, citing the reviewer's run on `7effffffc7`. Run `a_cell_off_a_face` and match the six unnamed time-outs on the head and on main, or state plainly that they are unmatched.
8. **Style:** the nine findings. Take each, or decline it with a reason.

Then rewrite the PR body: its tallies against main by cause, in both states, and anything that changes PR 9013's class statement (class 1's window or class 2's tally). Push once, poll the run until `gate ok` concludes, and report:
- the head sha and the "no" state's sha;
- the run, read step by step;
- what you did with each item;
- the new tallies.

Then stop. A second delta read by the same reviewer follows.
