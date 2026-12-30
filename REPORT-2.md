# PR 12242, the delta b9e278b6f87..7394a53cf2b

**Verdict: APPROVE-WITH-FIXES.** The code stands: nothing in the wider rule built something wrong or refused
what the old head or main builds. The fixes are words: the title table's taper line covers one end of the taper
only (D1), and a rule about which refusal returns that no row I ran holds and that is wrong half the time (D2).
Read: the eight non-merge commits, each of the three merges against its automatic merge (`--remerge-diff` empty
for all three: none was edited by hand), the new title and body. No comments on the PR. Probes and mutants are
on this branch.

"As main" below is the new head with `MUT=as-main`: the axial door returns its first refusal, and both doors
have the old `may_turn_on`. Main itself was not rebuilt; against real main at the old merge base, over 665
bodies, no body builds on one side alone, and one refusal differs in kind, of a body I redrew in between. ε is
1e-9 unless said.

## Findings
**D1 (minor; confidence high). "84 of 90" tapered leaves out a keyway that runs out of the taper's wide end,
where more poses refuse and mostly for another cause.** The body says "keyway between two ends or out of an
end"; the rows' `run_out` is the top end, the narrow one. Same cone 12 to 9, same keyway, span −60..12 mm (`S
cone low`): 37 of 45. Refused at 15, 16, 17 (`ArcsUnjoined`, the known cause) and at 22 to 26, as
`MovedEdgesMeet`. At 22 to 26 the first refusal does blame the seam, and what comes back is still the first one.
By the geometry the seam then crosses the moved keyway's side and cuts a corner of the wall off as a face of its
own, so the wall is in two (`Unlaid::PartLost`). That last step is my inference: my trace shows that no later
refusal was met, and has no line of its own for `PartLost`. The README's *Not yet* about a face "parted" covers
it. What does not:
- the body's "The 11 that refuse are a cone's seam that crosses the keyway's side" and its table, which read as
  all of the taper;
- `offset_axial.rs`'s module doc, whose *Not yet* names the hyperbola alone;
- `work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md`, which has drilled rods only. This pose
  is a plainer part than any on it.
Mend: say "out of its narrow end", add the pose to that row, name both rows in the doc. A stepped shaft with its
keyway out of the wide end shells, 45 of 45.

**D2 (minor; high). The rule "a first refusal that names a used-up face is kept" is held by no row I ran, and says the
wrong thing as often as the right one.** `cuts.rs`, `let stands = if used_up { first } else { last }`. With
`last` always (`MUT=usedup-last`) all 12 `shell_keyed_shaft` rows and the 86 of `shell_rounded_box`,
`verbs_shell` and `sf2b_r2_probes` pass (`refusal_concision_chains` and `viewer` not run). Of 1110 bodies drawn to use a face up, 16 change words:
- 8 are right: a 0.3 mm chamfer, truly used up at every seam;
- 8 are not: chamfers of 0.8, 1.2 and 1.3 mm, seam 19° (1.3 also at 20°). "A wall this thick leaves the conical
  face, 0.0808 mm across, no width … use a thinner wall". The face is the seam's own sliver; at 25° and at 90°
  the same shaft shells.
The comment's reason, that a thinner wall is the way through, is of no use at 0.08 mm. Main says the same words,
so this is no step back but what is left of m1. So the body's "The chamfers' still say that two edges meet" is
true of the 2 mm chamfer only. Mend: a row for the true case, and where a cut ends at that edge, "or turn the
wall so that its seam stands clear".

**D3 (nit; high).** The new P1 row says "with the keyway out of an end, 17° to 19°". That was for my keyway from
z = 0; the PR's own, from −12 mm, refuses at 16 to 19, as its test says.
**D4 (nit; high).** The cost row's "The time grows with the number of lines and not faster" now follows a table
where 4, 8, 16 steps take 0.07, 0.50, 5.3 s. The body grows there too, so say "at one size of body".

## What was tried
**1. The wider rule.** New families: a collar and a groove 1.2 to 3 mm wide, chamfers of 0.3 to 1.3, steps of
0.2 to 1.5, a web of 1.7 to 2.5 mm between keyway and bore, ribs between two keyways, a keyway 1.2 to 3 mm from
the end, a collar on a taper; ten seams each; shelled, moved in, moved out. Rounded pockets do the same for the
chart-by-chart door (120).

| | bodies | main builds: same bits | newly built | both refuse, same words | other words |
|---|---|---|---|---|---|
| used up, arcs | 1770 | 662 | 291 | 725 | 92 |
| phase 1's cases | 665 | 343 | 228 | 47 | 47 |
| the same, ε 1e-6 | 665 | 264 | 182 | 177 | 42 |
| the same, ε 1.37e-12 | 665 | 351 | 232 | 39 | 43 |

No built body has a wrong volume, a tier 3 finding, an open mesh, an edge off the drawing or an origin that
`origins_stand` refuses; no panic. My stricter map check flags some (18 at 1e-9 of phase 1's); those I read are
my labels, where two drawn surfaces share an edge (a seam on the keyway's side, a collar's neck as wide as the
cone's rim).
- *Hiding a true refusal*: not found. A collar truly used up with a seam near it now says `UsedUp` where main
  said that two corners pass: better. A web or a rib too thin says "two edges meet" for "two corners pass"; both
  offer the thinner wall that helps.
- *Less true than main*: not found. The 9 `UsedUp` that become `ArcsUnjoined` at 1e-9 are cones where turning
  helps. Where a taper's seam and a used-up collar both stand in the way, only the seam is named; main named
  neither.
- *Time*: 817 refusing bodies, 486 s in all on either side; worst 7.5 s for 3.7 s, on a loaded machine. Steps as
  before: 0.53 for 0.08 s at 8, 5.3 for 0.37 at 16.

**2. The widening at the corners is gone.** `refused_on` and `corners_named` are the old head's but for a doc
comment. What stays, the `Edges` arm in `TakenOff::unjoined`, only changes words and does so rightly. The reason
holds: the part with the seam at 20° has the hyperbola as two edges that meet at radius 8.771, z 29.229, azimuth
20.000, and no seam on that chamfer; at 30° it is one edge. Planted again (`MUT=ends`), it changed no byte of
360 stepped, tapered and chamfered cases.

**3. The counts, on my drawing.** Stepped 45 + 45. Tapered 43 (16, 17 refuse) + 41 (16 to 19). Chamfered 40 (18
to 22 refuse). All as claimed. The 11: the 6 tapers refuse `ArcsUnjoined`; the 5 chamfers `MovedEdgesMeet` about
the two arcs of the hyperbola. So yes, all the hyperbola, for the keyways drawn (D1).

**4. m5.** `a_tapered_shaft_shells_with_its_seam_in_the_keyways_way` fails under `no-turn` and under
`nappe-opening`, alone of the 12. `no-usedup` fails the stepped and chamfered rows, `no-dis` the seam on the
side. Unplanted, 12 of 12 at 1e-9, 1e-6 and 1.37e-12.

**5. What the docs say.** The README's "Cuts of a round wall", the module doc, the new P1 row, the closed row and
the body's account of which refusal returns say what the code does, but for D1 to D4. `work.py lint` passes.

**6. With PR 12174's corner.** Keyed shafts with a corner between two arcs, five keyways, nine seams, three
moves each, held to my drawing. Two hollows that meet in a ridge, on a cylinder: 135 of 135, 55 of which main
refuses. The same on a taper: 116 of 135, 44 new; the 19 are its cone's seam, D1's pose, and one sliver of the
hollow's own wall, whose seam is an arc and so no straight cut. A fillet under a dome: 81 of 135, 33 new; a
keyway into the dome refuses as main does. Two beads that meet in a valley: 45, 5 new; inset, the beads part,
and it refuses as main does. The two rules stand together.

## Earlier findings
| | |
|---|---|
| m1 used up beside a seam | closed for shelling; the words are D2 |
| m2 seam on the keyway's side | closed: every such pose that is drawn builds |
| m3 cone's seam, wrong words | closed for tapers; chamfers keep the words, said so on the row |
| m4 no row, no *Not yet* | closed for the hyperbola; D1 for the wide end |
| m5 nappe untested | closed |
| n1 looser oracle | closed: the doc says what it misses, and that is what mine missed (seam at 5°) |
| n2 cost, n3 slow controls, n4 stale body | closed (D4) |
| Style 1 to 5 | closed: one `as_minted`, the constructor's doc and `moved`, the public doc, the refusal passed on, "72 places"; 6 and 7 not looked at again |

## Not run
Topo's own unit tests (the machine's note); no claim here needs one. `refusal_concision_chains`, `step-import`'s
row, `viewer`, `pncad-py`, clippy, the wide suites. The merge with main at 6cf49422fb7 (PR 12197, same door): it
merges without a text conflict, and I did not build it. It should be built and `shell_keyed_shaft` run before
landing.

Tokens (phase 2, by message): input 96, cache write 2.22 M, cache read 7.67 M, output 42 k, before this report.
