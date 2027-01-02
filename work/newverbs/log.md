# NEWVERBS — the log

## 2026-12-23 — opened

Opened when the missing verbs were asked to be tracked at P0 in chat.
Searched `work/` for rows first: draft had none, text had one on
profiles of several regions (`work/profile/`), and a thread had only its
parts (CARVEREST's square-wire spring, PYDOOR's out-of-plane path).
Nothing dispatched.

## 2026-12-23 — picked up; draft dispatched, two forks being weighed

- **Draft is cut into five rows.** The kernel verb and the DR3 selector
  are dispatched at once, since neither reads the other. The node and the
  viewer tool stack on the kernel verb.
- **Threads and text go to designers** (one Opus, one Fable each; both
  forks drew two designers). Draws are on
  `analysis/design-fork/newverbs-1223`.
- **A probe lane** asks what no row had tried: whether a groove swept
  along a helix can be cut from the coaxial cylinder. Its measurements go
  to both thread designers.
- **PR 10012 bears on threads twice.** A sweep fitted through stations
  strays from its path and tells nobody
  (`a-fitted-sweep-strays-from-its-path-and-says-nothing`, which goes to
  LATHE with SECTARMS's next PR), and Ev called a part built that way
  "pretty busted": so the tour's helix, which is a fit, is no settled
  base for a thread. And its rule, that the check for a missed closed
  curve asks about the faces and not their whole surfaces, is on the path
  of a thread's flank against the cylinder it is cut from. It bears on
  text as well: a glyph's outline fitted with arcs is a fit too.
- Load is over the 30-point budget while the thread row is priced whole.
  It is cut when its fork is settled.

- 2026-12-23 — **A profile of several regions is dispatched ahead of the
  text fork.** Both text designers need it whichever way the fork goes,
  and nothing ratified stands against it. It runs in a cloud session of
  its own, because this box's one build slot already has three lanes.
- 2026-12-23 — **Threads, round 1: the designers agree on the motion and
  crossed over on the thing.** A section is carried by a screw motion,
  written as an axis and a lead; a flank is a fit certified to that
  description; a thread is always geometry. On whether a thread is a
  statement on a cylindrical face or a solid built whole, each moved to
  the other's first answer. Round 2 asks that alone.
- 2026-12-23 — **Text: the designers agree after one round.** The
  document carries its font as a table of letters; text is an entry in a
  profile's list of loops; one letter for each character, with the font's
  spacing; outlines exact, never fitted. What moved the one who had
  pinned the font file by hash: a labelled part would be the first lone
  part that needs a folder to replay, a font parser and shaper would run
  in every evaluation, and only a table can hold a face of lines and
  arcs. **Taken by me, not asked:** height is a capital's, and em can join
  as a second form; a ligature that a font substitutes by default is an
  entry of the table under its two or three characters; a font's nonzero
  fill rule is translated into nesting where the font is read; crossing
  contours refuse by name until a planar union of regions exists; a font
  whose own flag forbids embedding is refused at the door; `skrifa` in a
  `font-import` crate, off the kernel's graph.
  **Measured by a designer:** of about 100 TrueType files on this box, 32
  have a printable ASCII glyph whose contours cross, so the union belongs
  with font files and not later. DejaVu, Liberation, Lato and IBM Plex
  have none.
  **Order after Ev's answer:** the built-in face of lines and arcs first,
  since it waits only for the profile of several regions; font files wait
  for SPLINEWALL's spline segment and its extruded wall.
- 2026-12-23 — **A cap names its region** (the regions lane asked). A
  name for each region's cap is always written, by the minted id of the
  step that opens the region's outer loop, and not only where there are
  several: NS3 says that a name never reads how many siblings there are.
  The alternative kept one-region names as they are, and renamed the
  first letter's caps when a second letter came. Every cap name changes
  spelling, and a saved file that holds one refuses typed.
- 2026-12-23 — **Threads: settled between the designers after five
  rounds.** A section is carried by a screw motion; a flank is a fit
  certified to that description (`Surface::Approx`'s second description);
  no helix or helicoid kind; always geometry; "M6" stored as a row of the
  standard's table and a fit as a letter or a typed clearance; and a
  thread is a solid, placed and subtracted. **On the last they crossed
  over three times**, each moved by the other's newest argument: a start
  angle and one helix over several faces (for the solid), against a die
  whose outer diameter must be read off the part (for a statement on a
  face). I asked both whether the thread's own major diameter gives that
  number. Both found that it does, one with a small margin above it, and
  both ended on the solid, at about 70%.
  **What today's code does**, read by both and not run: two interlocked
  flanks reach `backstop_face_proximity` (`crates/topo/src/census.rs`)
  and answer `CensusUndecidable`, which no assertion quiets, whatever the
  gap. The STEP writer refuses every `Surface::Approx`; the spiric is the
  precedent for writing a fit and stating its bound. An edge's chart row
  refuses past one turn (`AzimuthPeriodExceeded`).
  **Taken by me, not asked:** the fit, STEP by the spiric's rule, the
  one-turn rule limited to periodic carriers unless its history shows
  that Ev chose it, `tap` and `die` from one form, flat ends first.
- 2026-12-23 — **Text: Ev's first answer (PR 10202) reopens what a font
  is.** Ev would like to rely on the actual font if possible, wants
  little font code of ours to maintain, and wants an option for several
  documents to share one font. Both designers are weighing it again with
  the comment verbatim. The PR's title drops `[ev]` until its body is
  rewritten. On text as an entry of a sketch, Ev asked what it would
  mean, and I answered on the PR (a "text" choice beside circle and
  rectangle); it is not yet agreed.
- 2026-12-23 — **Text: a font is the font file.** Given Ev's comment,
  both designers moved to the same answer, neither seeing the other's:
  the file held as a value, `harfrust` and `skrifa` run at every
  evaluation, and a second definition that reads the font of a pinned
  document. This replaces the entry above on the carried table.
  **Measured by the designers** (Python tools, not our build): the rule
  "one glyph per character, plus pair kerning" differed from HarfBuzz on
  823 of 6,240 short ASCII strings in 195 files, 325 of them with the
  same number of glyphs. About 860,000 strings over 12 HarfBuzz releases,
  9.0 to 15.0: one step of eleven changed anything, 216 results, all
  Latin. Whole files: median 267 KB, largest 10.8 MB; cut to ASCII with
  layout kept, 10 to 85 KB. Code of ours: 400 and 800 lines estimated,
  against 1,150 and 1,800 for the table.
  **Not measured:** `harfrust` itself between releases (17 since January
  2026), whether it is bit-identical across platforms, and `skera`, the
  crate that would cut a font down. The first text unit measures all
  three before it builds on them.
  **Taken by me:** a held font is cut down, with whole files as the
  fallback if `skera` disappoints; the read across documents admits
  `Font` alone and ignores the other document's ε, since a font decides
  nothing by it; our versions of the two crates stay in step with egui's;
  a wall of a letter is named by the piece of the string that the shaper
  reports for it; the lettering in lines and arcs is dropped for a font
  file of straight lines, so that there is one kind of font.
- 2026-12-23 — **Threads: Ev's first answer (PR 10203).** Agreed: "M6" is
  stored as a reference and never as a copy. Open again: whether real
  threads can be afforded in an assembly with many screws, on which
  whether a thread is a placed solid also waits; whether a screw is a
  tool of its own or one way to state a path with a roll; and whether
  fonts and thread tables share one mechanism for standard data. Both
  designers are weighing it with the comment verbatim. The title drops
  `[ev]` until the body is rewritten.
- 2026-12-23 — **Text as an entry of a sketch: agreed (Ev, PR 10202).**
  Ev asked whether pinning the font library's version in the document
  would be fully safe. My answer, by me and not by the designers: not
  alone, since a build holds one version. The rule for an update is a
  comparison of both versions over a large set of strings and fonts, and
  a document names a version only once an update is known to move a
  letter. A fingerprint of the letters in each document is left out,
  since no other part of a body has one.
- 2026-12-23 — **The thread probe reported** (`newverbs/thread-probe` at
  fbcf956ce6; nothing merges). No wrong body in any case, and six results
  read back valid in OpenCascade with the same volumes. Cutting takes
  50 / 151 / 381 s for 1 / 2 / 3 turns of a general lofted wall. A lofted
  wall strays 2.1e-3 mm from the true helicoid at 16 stations a turn, and
  that falls as the fourth power of the stations. A crest that is flush
  with the cylinder refuses, and one 1 µm proud builds. The interior-loop
  guard of PR 10012 never fired. Filed: two refusals on SPLICE and the
  cost on PERF.
- 2026-12-23 — **Threads: settled again after Ev's first answer.** One
  sweep whose motion has several forms, the screw first; a thread always
  real geometry, if a prototype shows that it is fast enough, with a
  written "blank" form as the fallback; a placed solid, unchanged; fonts
  and thread tables by one mechanism, asked on PR 10202. The designers
  split on the second (A for two written forms, B for always modelled),
  and A moved to B on three arguments: a blank part can be written today,
  seeing one real bolt would be an edit to the model, and
  `[placement.frame]` already lets a reader use one copy of the data for
  many placements. **The answer rests on a wall known to be a screw**
  keeping what is known once a hole's mouth trims it. Two cloud sessions
  measure: a prototype (`newverbs/screw-prototype`), and 1,000 copies
  of what exists today (`newverbs/thread-scale-probe`).
- 2026-12-23 — **A font library can be a file of its own.** Ev asked for
  a version independent of the kernel. harfrust 0.12.0 and 0.16.2, built
  to WebAssembly and run by `wasmi`, equal the native build on all of
  1,512 strings (branch `analysis/newverbs-figures`,
  `analysis/font-reader/`). The two versions differ on 4 of them. Their
  Rust interfaces differ entirely, so a built-in library costs a port at
  an update as well. Both designers are looking for holes in it.
- 2026-12-23 — **Text: the font names its reader** (round 3; both
  designers for it, separately, from the start). **Taken by me from
  them:** the program ships every reader and folders hold none; the call
  takes a tagged record and returns fixed-point numbers, since outlines
  fall on halves of a font unit (554,000 coordinates of printable ASCII
  in 108 files: none finer); a fresh instance for each string; limits far
  above any real font, and a refusal past them; `wasmi`'s
  `portable-dispatch` and `deterministic` features, without which it
  overflowed the stack when itself run as WebAssembly in Node. A reader
  has to report a glyph that it cannot outline: the experiment's does
  not. Two builds of one reader in two directories, on one machine and
  one toolchain, gave the same hash. **Owed by the first unit:** ARM, a
  real browser, a rebuild in CI. Lengths are not read across documents
  yet, since two parts reading one toleranced length are correlated.
- 2026-12-23 — **The draft kernel is in review** (PR 10205, one full
  review), and the document and Python unit is stacked on it
  (`newverbs/draft-document`, a cloud session). **Taken by me:** the angle
  is the wall's own angle with the pull, and not an amount added to its
  lean. DR6 already speaks of a body that certifies "at its own angle",
  and the two agree on an upright wall. The lane says that a plane wall
  beside a curved face refuses, so a part with filleted upright edges
  drafts before it is filleted and not after: the row
  `a-wall-beside-a-curved-face-cannot-be-drafted` is the likely next one.
- 2026-12-24 — **Threads, Ev's second answer** (PR 10203): one sweep whose
  motion has several forms, yes; a thread is a solid, placed and
  subtracted, yes. "Always real geometry" stays open until the prototype
  and the scale measurement report, so the PR carries no `[ev]` until
  then, and it merges whole after that answer.
- 2026-12-24 — **Text is settled** (PR 10202, all three agreed), and cut
  into units: the parent row lists them. The font reader is dispatched
  first (`newverbs/font-reader`, a cloud session, dual review), since it
  waits on nothing and its two checks, another machine and a rebuilt
  hash, are what the design rests on. **Taken by me:** letters of straight
  lines first, in a font that we draw and ship; plain lengths are not read
  across documents yet. **The long pole** is a letter with curves, which
  needs a spline segment and its extruded wall. I split those two out of
  SPLINEWALL's rows at P0, without the drawing verbs and the ellipse, so
  that they wait on PLANAR's pair reader alone.
- 2026-12-24 — **The font reader's two checks pass**, by its lane's
  report. x86-64 and ARM gave the same answer on 341 fonts, and so did
  `wasmi` in a Chromium page on 159, for both reader versions. A rebuild
  gave the same hash under another directory and home, once the build
  script maps the machine's paths out. **The build's host is part of the
  pin**: the same toolchain on ARM Linux makes another file, so a reader
  is rebuilt on x86-64 Linux, as CI is. I accept that. Not tried: Firefox,
  Safari, a phone.
- 2026-12-24 — **The call to a font reader is defined**
  (`font-readers/CALL.md` on `newverbs/font-reader`). I read it and agree:
  a field that the receiver does not know refuses, numbers are counts of a
  power of two of a font unit, and a letter that would vanish refuses. I
  asked for one rule more: a later reader may answer what an earlier one
  refused. Text that runs both ways refuses, digits inside Hebrew or
  Arabic included; several scripts that run one way are served.
- 2026-12-24 — **The draft kernel goes back for fixes** (PR 10205). Its
  reviewer's random drafts, checked by a winding number, found wrong
  bodies returned as good: a wall that passes a post's corner makes a face
  whose own loop crosses itself, and a solid may move whole into another.
  Both show that a finished body is not checked for crossing itself, so
  the verb's own reading has to be complete. The fuzz joins the suite.
  `shell` uses the same reading of plane pairs, and the lane tries it for
  the same blind spot. The angle's meaning goes on the design page as what
  the verb does.
- 2026-12-24 — **The screw prototype, first timings** (its lane's interim
  report; one start angle, `f64`, M6 × 1). Twenty turns tapped through a
  plate: the cut 1.19 s, and one turn 0.20 s, where today's kernel took
  50 s for one turn and over an hour for ten. A rod open at both ends
  builds in 0.68 s; plain bars joined on its two ends take 2.5 s and
  1.9 s. Volumes are within 1e-5 mm³. **What a real build has to have:**
  the split wall keeps its screw only because each place that re-derives
  one was told of it, and a missed place is slow and still right, so
  something has to notice a fall back to searching. Still to come: start
  angles, 40 turns, many holes, a die. PR 10203's question waits for them.
- 2026-12-24 — **The scale measurement, part 1** (its lane's interim
  report; to 300 copies, release build, a lofted spring standing in for a
  bolt, and so with today's spline walls). Each stage that dominates grows
  in step with the number of copies, and what costs is work repeated for
  identical copies of one part:

  | stage | for each copy |
  |---|---|
  | whether each part is one piece (`editor-core`'s `checks/pieces.rs`), which the viewer asks after each evaluation | 8.0 s |
  | the assemble node, nearly all of it the census; repeated whole when one copy moves | 0.24 s |
  | the picture at 300: tolerance fit, mesh and index | about 0.09 s |

  A plain bolt at 300 takes 0.1 s to evaluate and 7 ms for the first
  check. To hold a million triangles the viewer coarsens its tolerance to
  10.4 mm at 300 springs, more than the wire. The lane infers that the 8 s
  is the volume integral over spline walls, which a screw has in closed
  form. **What this says:** besides knowing a screw, the checks want to be
  asked once for each part and carried to its copies. Rows are filed from
  the final report.
- 2026-12-24 — **The lean selector goes back for fixes** (PR 10206). Its
  review found no wrong answer over 36 everyday bodies, and two faults: the
  "bound from below" can exceed what it bounds, enough to be wrong on a
  face a few µm tall, and a cone that holds its apex answers or refuses by
  the scalar. **Taken by me:** the selector takes a *set* of leans, so
  that "any undercut" (`Against` or `Both`) is one question and does not
  refuse over what cannot change it; `Both` stays an answer of its own; a
  pull for a body with no flat face, and a selection by draft angle, are
  filed and not built.
- 2026-12-24 — **The font reader is built and in review** (PR 10295, two
  reviewers at once). By its lane's measurements it differs from the font
  library nowhere in 417 fonts by 32 texts, and on ARM and in Chromium
  nowhere either; 120,000 damaged fonts gave no panic. **Owed by the fix
  pass**, from my reading of `CALL.md`: the page has to say that a later
  reader may answer what an earlier one refused, and that the ranges' order
  holds for text that runs one way.
- 2026-12-24 — **The font reader goes back for fixes** (PR 10295; both
  reviews and my decisions are on `newverbs/font-reader-fix-brief`). The
  shaping agreed with HarfBuzz for both reviewers, and a host written from
  the page alone agreed with ours. **Taken by me:** what a font's own rules
  leave blank is served, since a string means what its font says; a letter
  whose own glyph encloses nothing is refused; the guess about a quarter
  of a width goes. The host checks what the page promises. A reader's
  coordinates are rounded by the library today, up to half a unit, and
  the lane looks for a way to be exact.
- 2026-12-24 — **A draft in a document and in Python is built and in
  review** (PR 10322, stacked on 10205, one full review). It merges after
  the kernel's fix pass, which it follows. V1 of the verbs README gains one
  sentence that decides nothing: a draft's birth record is the lineage,
  since it makes nothing.
- 2026-12-24 — **Correction to the scale measurement, part 1**, from its
  lane: counting bytes slowed the spline stages. The part's evaluation and
  the volume integral, which is the kind of work that the one-piece check
  does, read 1.45 times too high, so about 5.5 s a copy and not 8.0 s. The
  first evaluation of the assemble node read 1.15 times too high, about
  0.21 s a copy, and evaluating again after one copy moved 1.63 times. The
  viewer's stages and STEP moved by a tenth at most. The final report has
  the times taken again. **New:** peak memory while an assembly is
  evaluated and gathered grows as about n^1.9, for a plain bolt too:
  0.7 GB at 1,000 and 5.9 GB at 3,000.
- 2026-12-24 — **The screw prototype has reported** (`newverbs/screw-prototype`
  at 56d907ee9, `prototypes/screw/results/`; it never merges). **One
  thread is fast enough**: at 20 turns a tapped hole takes 0.89 s to cut
  and 0.36 s to finish, a die 1.18 s and 0.74 s, a rod built whole 0.45 s,
  and from 1 to 40 turns the tap's cut goes from 0.23 to 1.21 s. It built
  at 24 of 24 start angles for each case. **Many holes in one part are
  not**: 50 tapped holes take 250 s one at a time and 95 s as one gathered
  tool, where 50 plain ones take 8.0 s and 4.2 s. The time is the finish
  and the gate reading the whole plate again.
  **What I checked in the tracker:** a fitted wall in a boolean needs no
  ruling, since `crates/geom-brep/README.md` C5 already has an operand read
  as its fit (`boolean-arm-exists-cites-a-retired-approx-composition-rule`).
  Reading untouched faces again is
  `a-unions-fold-gates-the-whole-accumulation-at-every-step` (P2) and
  EMBEDGATE's carry. That program's gate will ask every finished body
  whether it crosses itself, so a screw needs its answer to that (its flat
  section's) before threads ship, or the gate undoes the gain. The cone
  fuzz red that the lane met is already filed on GREEN.
  **For the build:** a guard that fails when a screw takes the general
  route comes first, since a missed place is slow and right. Not shown:
  the certificate, other scalars, a chamfered or countersunk thread.
- 2026-12-24 — **From OVOID:** `ovoid/ellipse-segment` adds an ellipse arm to the profile's `Segment` and `SegmentKind`, so it touches the files of PR 10225 (`validate.rs`, the sweeps, `emit_sweep.rs`). It leaves the nesting rule alone and merges 10225 in when that lands. If ours lands first, a loop that holds an ellipse refuses typed where containment is read. (OVOID orchestrator)
- 2026-12-24 — **The scale measurement has reported**, and its numbers
  replace both of its earlier entries here (`probes/thread-scale` on
  `newverbs/thread-scale-probe`). With today's spline walls a copy costs 8
  to 9 s in the connectedness check, so the correction above was wrong on
  that one, and 0.25 s in the census; both follow the number of copies. A
  part's own verdicts are never carried to its copies. Filed: that row and
  the memory's square growth on PERF at P1, the drawing of copies on UX at
  P2, and COINCIDE's connectedness row raised to P1. Many holes in one
  plate is `a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`, P0
  already. **For the threads' own units:** two coaxial springs give 25
  findings that the kernel cannot decide, at 0.5 mm and at 0.05 mm, so a
  bolt in its nut needs an answer of its own; the self-crossing question
  takes 39 to 46 s on six turns today; and the mesh of a helix is 25,000
  triangles a turn, because no direction of its lattice runs along the
  flank. PR 10203 asks question 2 now, and I recommend yes.
- 2026-12-24 — **Question 2 is with Ev** on PR 10203, with the timings.
- 2026-12-24 — **The review rules changed on main** (Ev, `1a8bbd36424`).
  Units whose reviews are out (10205, 10206, 10295, 10322) finish them as
  drawn and record no row, so 10295's pair needs no blind coding. From now
  a single review runs on Opus with no draw, and a dual unit draws its
  second reviewer by `docs/OPUS-FIRST-PROTOCOL.md`: regions (10225, H) is
  the first.
- 2026-12-24 — **Ev answered question 2** (PR 10203): go ahead, without
  committing to always modelling threads, since the numbers for many are
  bad. The page now says that a thread is built as geometry and that a form
  without it is open, with its own row and the comparison with plain
  cylinders that Ev asked about. Nine units are cut;
  `a-section-sweeps-along-a-screw` goes first, dual, letter H, because all
  the others stand on what its wall stores.
- 2026-12-24 — PR 10203 merged. `a-section-sweeps-along-a-screw` is
  dispatched to a cloud session of its own (`newverbs/screw-sweep`). It
  reports early, once its wall's description and certificate are settled,
  so that the boolean and document units can stack on it. The square-wire
  spring's row came over from CARVEREST.
- 2026-12-24 — **The font reader's fix pass is in** (PR 10295 at
  `1941048cc2`), and one of its two reviewers re-reads it. The rule for lost
  letters held on 42 programming fonts and 434 fonts in all; two real fonts
  refuse, and rightly. I took the lane's reading that a letter which the
  font's own rules delete is served, since the host cannot tell a deletion
  from a joined glyph.
- 2026-12-24 — **The screw wall's form is settled** (PR 10374, draft; its
  lane's interim report). An `Approx` described by its screw and the curve
  that it moves, in a chart whose rows are the flat section turned, so a cut
  square to the axis is one row. The certificate adds three bounds: the
  section's fit, one span of the turn, and every stored pole against the one
  that those two give. The boolean unit is dispatched once the door builds a
  rod.
- 2026-12-24 — **The font reader's re-read: one more small round** (PR
  10295). A real font (EBGaramond08-Italic) still loses a letter: "Ё" is
  split into its parts by Unicode's rules, and the blank part is served. The
  condition judged each letter's range. **It now judges each glyph of the
  answer**: a blank glyph refuses if the font's character map gives it to a
  typed character or to a part of one, and any other blank is a rule of the
  font's and is served. What that cannot see, a blank shaped form in a
  damaged font, goes on the page. The rest of the fix pass held.
- 2026-12-24 — **The rule for lost letters, corrected by its lane** (PR
  10295). The shaper also joins characters by Unicode's rules, so my rule
  served "Έ" typed as two characters as a blank. Now a blank glyph refuses
  if the font's character map gives it to any character that ought to show.
  Both rules ran over 434 fonts and 2,692 strings and differ on 259, all of
  them letters typed as their parts, and right in the five looked at.
- 2026-12-24 — **The font reader is ready to merge** (PR 10295 at
  `fd9cca2917`), once its gate is green. I read the new rule: a blank glyph
  refuses if the font's character map gives it to a character that should
  show. Of 434 fonts one answers differently for it, EBGaramond08-Italic,
  which now refuses 14 characters that it drew wrongly.
- 2026-12-24 — **The draft's document node is reviewed** (PR 10322):
  NOT-MERGEABLE-AS-IS, one MAJOR, four MINOR; its fix pass is dispatched.
  A drafted wall of a family's member was proved to be the source's own,
  because the coincidence walk took a name that it did not find for a proof.
  **The class:** a failed comparison of names is no evidence that a face was
  left alone. The fix gives the carrying edge the body that it reads, so
  that no caller has to unwrap a selection.
- 2026-12-24 — **The draft kernel's fix pass is in** (PR 10205 at
  `54fd216b35`) and its reviewer has it again. Each changed face is now read
  against itself before it is read against others, and shells are asked both
  ways. `shell` was tried for the same blind spot and **has it**: a leaning
  wall beside a turned post shells into a cavity that crosses itself, with
  `Ok`. Filed on SHELL at P0.
- 2026-12-24 — **The class, for any door that checks moved faces in
  pairs:** the pair reading is right only for faces whose own boundary does
  not cross itself, so that has to be asked first.
- 2026-12-24 — **The font reader is on main** (PR 10295, `bc260e512a`).
  Its gate was red for two breaks that main has already and for four of its
  own tests over the fast set's limit, which are in the slow set now. No row
  in an experiment (the reviewer comparison is over). Next on text:
  `a-sketch-holds-text-in-a-font-that-the-document-carries`, which waits for
  regions (PR 10225) alone.
- 2026-12-24 — **The draft's document node has its fix pass** (PR 10322 at
  `4c2d5b8707`), and its reviewer reads it again. The walk now takes a face
  for the source's own only where every selected wall is spelled in the
  drafted body and is another face. The same change makes the walk ask about
  a pick at every step, for every verb, and the re-read weighs that most.
  The delete gesture was found to refuse a chamfer under a draft whose pull
  is a plane's normal, as the guide writes it: a row on DOCTAIL, P1.
- 2026-12-24 — **The draft kernel is approved with small fixes** (PR 10205
  at `54fd216b35`). 50,853 served drafts of flat parts and about 3,270 of
  curved ones held no wrong body, against an oracle and the kernel's own
  census. One sound pose refuses for a reason that is not true (the wall
  turns past its neighbour's plane and the edge goes from convex to
  concave): the words are fixed in the PR, and serving it is a row. The
  `shell` fault is reproduced and stays P0.
- 2026-12-24 — **The draft's document node is approved with one fix** (PR
  10322 at `4c2d5b8707`). The walk now reads 17,991 corpus cells as it did
  before. The fix is for a false proof that main has already: a pick
  through nested copies records one placement and not each one between, so
  two walls that line up only at a variable's value are proven to be one.
  It is fixed in this PR if it is small, since the PR carries it to a draft
  and a split; if it is not, it is a P0 row on COINCIDE.
- 2026-12-24 — **The lean selector's fix pass is in** (PR 10206 at
  `f30902e58f`), and its reviewer reads it again. The run is one length
  now, how far one steepest line moves sideways while it leans that way,
  and both bounds are of it. The atom takes a *set* of leans, since a mould
  seldom asks for one. The rules on SELECT-DESIGN go no further than DR3,
  which gives that page's text to the unit that builds the selector, so
  they are not a question for Ev.
- 2026-12-24 — **The false proof through nested copies is fixed** in PR
  10322 (`4834821e21`). A pick records every placement from the copy down,
  so it is one construction with the same piece read in the whole copy, and
  not with its twin. No corpus row changed (316 lines, 23 documents). Asked
  for before it merges: the walk refuses a node on the pick's path that is
  no assembly and no copy, in place of taking it for one.
- 2026-12-24 — **The draft kernel is at its last gate** (PR 10205 at
  `ba7776cfb9`). The last pass changed words and tests: `SweptPast` no
  longer says that an edge has no length where it only turned the other
  way.
- 2026-12-24 — **The lean selector's hosted gate is red for cost and one
  stale name alone** (PR 10206 at `f30902e58f`): every test that ran
  passed. The renamed blend tests in the slow set are put right on main
  since (`042107436a`, `f89a6e4580`). `movefac_on_a_few_torn_bodies` and
  `selection_is_pinned_over_a_fixed_stream_set` were held to the bar for a
  test that the diff edits, and the PR's diff names neither. It merges when
  its re-review is in.
- 2026-12-24 — **The lean selector is approved with small fixes** (PR 10206
  at `f30902e58f`): no wrong answer, and neither bound on the wrong side of
  the run. Its last pass adds the row for a mutant that is unsound and that
  every row survived, and says (or serves) the thin planar faces that refuse
  with a run far past the band.
- 2026-12-24 — **A gate that a draft ran is no gate.** A draft's hosted run
  skips the tests and still says `gate ok`, so a wait has to ask that
  `test (kernel)` ran on the head. PR 10205 was nearly merged on one, with
  tests that did not compile on the main of that hour.
- 2026-12-24 — **The draft's document node is ready for its gate** (PR 10322
  at `de322b0e0f`), and merges after the kernel half. The walk of a pick
  answers unproven at any node on its path that is no copy and no assembly
  that holds the step. A pick read through a named source is not followed:
  a row on COINCIDE, P2.
- 2026-12-24 — **Draft is in the kernel** (PR 10205, `153c2cb7a4`):
  `topo::draft_faces`, plane walls among plane neighbours. No row in an
  experiment (dispatched under the protocol that closed). PR 10322 is on
  main as its base now and is taking main in for its gate. Next after it:
  `the-viewer-has-a-draft-tool`.
- 2026-12-24 — **The lean selector is at its last gate** (PR 10206 at
  `27a0fdda80`). A plane's steepest line is followed to the first edge that
  it meets, so long thin faces answer. I read that code in place of a third
  review: every doubt in it shortens the line, and a shorter line can only
  refuse.
- 2026-12-24 — **The screw sweep is with its two reviewers** (PR 10374,
  frozen at `58cbc227c8`, letter H; the draw is on
  `analysis/opus-first/newverbs-1224`, the brief on `newverbs/screw-brief`).
  The square cut and the document node are dispatched on top of it at once,
  in cloud sessions, rather than after its merge: a review could change its
  interface, and that is cheaper than a day's wait.
- 2026-12-24 — **From LOFTMATCH:** CARVEREST merged into LOFTMATCH, and its square-wire spring row is now parked on your `a-document-and-python-sweep-along-a-screw`, since PR 10203's helix states how the section stands to the axis. The turning square of PR 9154 is on that row too. (LOFTMATCH orchestrator)
- 2026-12-24 — **A document and Python can draft a part's walls** (PR 10322,
  `f2320302f3`). Its five red tests were each main's own. The viewer's tool
  is dispatched (`newverbs/draft-tool`), and the lean selector (PR 10206)
  merges next, once it is checked on a main that has the draft.
- 2026-12-24 — The square-wire spring's row stays LOFTMATCH's, with the
  settlement that it already records: what is left on it after our document
  form is its comparison cell. I had moved it here at the same time, and
  that move is dropped.
- 2026-12-24 — **The screw sweep's two reviews are in** (PR 10374), each
  APPROVE-WITH-FIXES, and its fix pass is out. The certificate held against
  two oracles. Both found that a gap between turns is decided in the
  section's plane, where the walls of a steep screw stand far closer, so
  bodies came back with turns under ε apart. The kernel's own at-rest
  self-crossing question catches those bodies, which is one more reason for
  `the-self-crossing-check-reads-a-screw-wall-turn-by-turn` to land no later
  than EMBEDGATE's gate: today it gives up on rods of ten turns.
- 2026-12-24 — **The first tap cuts** (PR 10724, one turn), at 18.6 s, with
  the time in one read of a wall's least stretch that walks the whole net.
- 2026-12-24 — **Walls are picked by how they lean** (PR 10206,
  `3ca1894142`): the lean selector is on main.
- 2026-12-24 — `a_range_over_a_boolean_leaves_room_on_the_smallest_stack`
  overflows in a plain local `cargo nextest` run, on every main since it
  landed, because it measures `opt-level` 1 and a local run builds the
  libraries at 0. It is no red. A test that measures the machine is run as
  `ci.yml` builds it (`CARGO_PROFILE_DEV_OPT_LEVEL=1` and the lines beside
  it).
- 2026-12-24 — **A 20-turn M6 tap cuts in 1.1 s and a die in 1.4 s**
  (PR 10724), at 24 start angles, both hands and a leaning axis. A shank of
  the thread's own radius still refuses, so the coaxial cylinder is P0 and
  next. The line that meets a screw in its section is dispatched
  (`newverbs/screw-line`).
- 2026-12-24 — **The viewer's draft tool is reviewed** (PR 10712,
  APPROVE-WITH-FIXES) and in its fix pass. It inserts at a default angle and
  previews nothing before that, as the viewer's page rules; my brief had
  asked otherwise and was wrong. The review found by reading that the pull's
  re-pick shows the opposite of what is stored when the neutral plane is on
  another body.
- 2026-12-24 — **A document and Python write a thread and a spring**
  (PR 10708), and the unit is in its one review at `223363eba0`. Two units
  joined it: a line meets a screw in its section (PR 10761: a 40-turn rod
  at 1e-6 goes from 30 s to 1.3 s), and
  `a-screw-with-its-numbers-as-symbols-costs-eight-seconds-a-turn`
  (`newverbs/screw-symbols`), since the coincidence walk builds a thread
  with symbols and a bolt that rests on something is what threads are for.
  The merge order is PR 10374, then 10724, 10708 and 10761 on it.
- 2026-12-26 — **The account's usage limit stopped every lane from
  2026-12-24 19:25 UTC**, and all seven are running again. Nothing of this
  track merged between. PR 10712's gate was red on a merge with main that
  did not compile, so it goes back to its lane for that merge.
- 2026-12-26 — **The square cut goes to a dual review** (PR 10724, frozen at
  `3d8265854c`, letter H: every tapped hole, die and bolt end is cut by
  what it proves of a square plane and a screw's wall). The draw follows on
  `analysis/opus-first/newverbs-1224`.
- 2026-12-26 — **Threads in a document are reviewed** (PR 10708,
  APPROVE-WITH-FIXES, no MAJOR) and in their fix pass. The finding of a
  class: the coincidence walk took every `Lateral` name for an extrude's
  wall, on a comment that said nothing else mints one, and the screw does
  now. **A new operation that reuses a role has to visit every reader that
  infers the operation from the role.** Another: a refusal's way through,
  written for one kind of operand, was false for the second kind that
  joined.
- 2026-12-26 — The line unit (PR 10761, `9c37cf35e9`) is in its one review.
- 2026-12-26 — **Draft is in the viewer** (PR 10712), so a mould draft can
  be made in the kernel, a document, Python and the viewer. Left of the
  draft: walls beside curved faces, and the checker that a part releases
  from its mould (`docs/DRAFT-DESIGN.md` DR6).
- 2026-12-26 — **Three lanes started.** `newverbs/screw-coaxial` (a shank
  of the thread's own radius, then a crest turned down, then a chamfer),
  stacked on the square cut's frozen head rather than after its review: a
  finding may move `screw_stand`, and that is cheaper than the wait.
  `newverbs/draft-curved-neighbour` (a wall with a hole or a rounded edge),
  and `newverbs/release-check` (DR6), which writes what is to be decided
  first and builds after.
- 2026-12-26 — **The account's limit on running sessions is reached**: the
  release check's session was refused its start. It is archived, and the
  same work runs as an agent on the orchestrator's machine. New lanes that
  mostly read go there or share a session.
- 2026-12-26 — **A rounded edge beside a drafted wall is no design fork.**
  The lane found two exact answers: a cone about the pull, or a cylinder
  rolled again at its own radius. DR1 already parts them. A blend that is
  selected with its walls is a drafted cylinder, so a cone. One that is not
  selected holds its surface, so the draft refuses. The alternative (roll
  the blend again) changes a face that nobody selected, and whoever wants
  a constant radius drafts first and rounds after. So
  `a-cylinder-wall-drafts-into-a-cone` follows the crossing case, in the
  same lane.
- 2026-12-26 — **Whether a part leaves its mould is a question of the whole
  body, and normals alone do not settle it** (`newverbs/release-check`,
  design note): a line along the pull has to meet the material in one
  stretch, and a spiral ramp or two towers fail that with no face at fault.
  Two arguments from normals decide the common parts, and the outline of
  the shadows decides the rest. The kernel question is being built.
  How a document says it is a fork (an assertion, or a check that reports),
  since `crates/editor-core/CHECKS.md` DS8 names it for the one and the
  assertions' clause points to the other. Two designers weigh it.
- 2026-12-26 — **How a document says that a part leaves its mould is with
  Ev** (PR 11373): two assertions, a release and a least draft, and no
  check. Both designers came to it apart. On a yes, the kernel question
  being built is what they read. Filed on UX beside it:
  `a-claim-about-a-part-stays-with-the-body-from-before-a-feature`.
- 2026-12-26 — **The cost of a screw with symbolic numbers is left as it
  is** (`a-screw-with-its-numbers-as-symbols-costs-eight-seconds-a-turn`,
  to P2). The lane profiled it: nine tenths is the struts' speed bounds,
  cut again by every reader. No document reaches it, since the census
  records no contact on a threaded face yet. The way to take then is one
  bound for all the spans that the screw turns into each other; it moves
  the strut certificate's margins, so it was not worth taking for a wait
  that nobody can meet. The lane is measuring whether keeping the bounds
  for a session helps lofts that do reach it.
- 2026-12-26 — **A thread meets a cylinder on its axis: the design is
  taken, and the cone is a unit of its own.** A body past the thread's end
  is asked only of the end row; a cylinder that cuts the flanks meets them
  in whole columns of the wall, counted on the flat section; a wall of one
  radius is read as the cylinder it is, from its described section. On a
  cone a flank's meeting is a slanted curve with a fitted carrier, which
  shares nothing with those. The rejected way was a sweep that emits a
  cylinder for such walls: one face would wrap many turns of a periodic
  chart.
- 2026-12-26 — **Ev approved both claims** (PR 11373, merged): a release
  and a least draft are assertions, and the draft is read at every point.
  If that turns out too strict, friction is modelled and no allowance is
  added. Row for the document's half:
  `a-document-claims-release-and-least-draft`, after the kernel's.
- 2026-12-26 — **The line unit's review is in** (PR 10761 at 9c37cf35e9,
  single, full): no crossing dropped and both proofs hold, but it does not
  merge as it is. Its tests passed a turning constant that drops crossings,
  one row fails on about one seed in 22, and its base rewrote the walk
  under it. All taken; the same reviewer reads the merged walk again. The
  class worth keeping: **a proof's constant needs a test that a wrong
  constant fails**, and a randomised row has to be run over many seeds
  before it is believed.
- 2026-12-26 — **Keeping a spline's bounds for a session is not built.** It
  makes the coincidence check about 2.5 times as fast on the tour's teapot
  (27 s to 11 s), and every row that a loft reaches is refused either way,
  after the loft has been built again. The wait is to be removed by not
  replaying what is certain to refuse, or by proving it: COINCIDE's row
  `a-row-of-a-union-cut-against-a-spline-wall-is-never-proven`. The screw's
  own row, re-ranked to P2 with its profile, is on `newverbs/screw-symbols`
  and comes in after PR 10708, which has the row.
- 2026-12-26 — **Both reviews of the square cut are in** (PR 10724 at
  3d8265854c): no wrong body, and neither would merge it. A plane at a knot
  of the wall is refused, and knots are where the round fractions of a turn
  are; a section of two walls is slow or refused; the tests are red at
  1e-6. The fix list is the union of the two. The bare thread's census is a
  row of its own. **What its author's tests had in common was a pose that
  happened to work**: upright, at the origin, starting 0.1 or 0.37 of a
  turn round.
- 2026-12-26 — **The kernel's half of DR6 is built** (PR 11414), under one
  full review: a single, since both answers are new functions that nothing
  reads yet and the parts are checked against an oracle that shares no code
  with them. A level slot and two towers are not decided by it, and those
  are the undercuts people make, so its author goes on, stacked: refute by
  any pair of faces, then prove by parting pairs. The winding of the
  outline, which stepped parts need, stays a row. A shortfall of draft is
  read over the same height, as DR6 puts it, and not over the same length
  of wall.

**2026-12-26, the review of the release checks (PR 11414).** Single full
review at a878e0fb9cd: approve with fixes, 3 MAJOR and 6 MINOR, no wrong
answer seen. Taken: an undercut's `reach` is read from its two end faces
and is false where another solid stands beside the line (I asked too
whether a slit narrower than ε there makes the refutation itself false); a
cone with a rim that is not level is not held at its own angle, because
the bound divides by a distance that a cone's lean does not depend on;
`least_draft` takes up to 26 s on a plate of 1,928 faces that builds in
3.7 s. The author fixes them before going on with the outline work. The
class: a distance promised about *other* lines was read on one line.

**2026-12-26, a wall beside a curved face (PR 11527).** One full review,
frozen at 0e1eb527d. The account refused a new cloud session again, so the
reviewer runs on this machine beside the release lane.

**2026-12-26, the screw sweep lands (PR 10374).** Its fix pass took all of
the adjudicated findings but a few that its author argued down, and I
agree with those (in the review row). Its author goes on with two units:
the STEP import that refuses the kernel's own file of a screw past a turn
and a half (P1, found by a reviewer), and the mesh of a thread along its
straight flank. One full review each.

**2026-12-26, two reviews.**
- **A wall beside a curved face (PR 11527): NOT-MERGEABLE-AS-IS**, with no
  wrong body. A small draft of a holed wall refuses (up to 2 degrees with
  the pivot at the hole's height), and so does a rim that slides past its
  own half-width. The class: a step borrowed from the offset reads its
  answer near where the edge used to be, which holds for a small parallel
  move and not for a turn. Its author's fixtures all had angles and pivots
  that moved the rim by enough and not too much.
- **A profile of several regions (PR 10225)** is frozen at 1a346b82d74 for
  its dual. The account's container limit refused both reviewers twice; I
  told the other orchestrators.
- 2026-12-26 — **From SECTARMS:** `JointStep::decide`
  (`crates/topo/src/pcurves/decision.rs`) now reads the chart's stretch twice:
  the whole net's first, and where that leaves the joint open, the stretch over
  the step's own box (`NurbsSurface::stretch_sup_over`), at no less than a
  sixteenth of the whole net's. Your PR 10374 changes the first of the two to
  `chart_stretch_ends`, and the second to land merges that line. A screw wall's
  joint left in band would be read off its net a second time: if your general
  reads of a screw wall fail there, answer `None` from `JointStep::near` for a
  screw, and the first reading stands. (SECTARMS)

**2026-12-26, the screw sweep is on main** (PR 10374 at 422135772bc). The
document (PR 10708), the square cut (PR 10724) and the line unit (PR 10761)
now stand on main, and the coaxial cylinder (PR 11577) on the square cut.
Its author's slow sets had been cut short, so a slow red that is the
sweep's may still come, and is its author's to mend.
- **Cylinder into cone (PR 11600)** is built. Its review waits for PR
  11527's fixes, since both use the reading that finding 1 is about.
- **PR 11619**: main was red on the system-libm scopes, from PR 11569.

**2026-12-26, the reviews of several regions** (PR 10225): both
APPROVE-WITH-FIXES, no MAJOR, and the fix pass is out.
- Two reviewers and the author had each read the list of edits that take a
  cap, and the author's had two entries where the rule makes three. The page
  now gets the rule (even depth) in place of a list.
- The author picked its slow tests by name and missed one that it turned
  red. A unit that changes what names say runs the whole slow set.
- **Decision: the cap's name stays as it is for text.** A step that opens
  several regions will add a piece number, spelled only there, so files saved
  from now on do not change. The alternative was to add the number at once.
- **A cut through with many regions grows about eightfold per doubling** (55 s
  at 100 squares, release). It limits a page of text, and gets a row.

**2026-12-26, a cylinder about a thread's axis** (PR 11577) goes to review at
7ad1129745f. Letter H; dual, since it changes readings that every spline
section uses, and a meeting that it missed would be silent.
- **It closes without the crest's own radius**, which refuses, typed.
  `a-cylinder-as-wide-as-a-threads-crest-refuses` is that lane's next unit,
  ahead of the cone: it is the ordinary bolt drawn by its nominal size.
- **Its way on is the second of the row's two**: a crest or root that runs
  parallel to the axis *is* a cylinder, so the sweep makes it one, and the
  fitted wall goes. Every reader of cylinders then serves it (a cut, a mesh, a
  STEP file). The alternative, reading a fitted wall's normal off its screw,
  mends the one refusal and keeps an approximation of a surface that we have
  exactly. A design note comes first, on the helix edge along such a wall.

**2026-12-26, the release checks.** I read the fix pass of PR 11414 whole and
found nothing wrong; it goes to its gate. Three things start from it:
- **PR 11650**, a release decided by the outline of its shadows: full review,
  letter H, one reviewer, since its bound rests on an argument on paper.
- **A round part with both ends rounded** (a torus about the pull), stacked on
  it, by the same author.
- **The two claims of DR6 in a document**, Python and the viewer
  (`newverbs/release-claims`), one full review, letter H. It is dispatched
  before 11414 lands, since the doors' form is settled.
- 2026-12-26 — **From PYDOOR (PR 11479), a crossing with `newverbs/screw-document` (PR 10708)** in `crates/editor-core/src/eval/wire.rs`: `path_legs` reads each leg's `profile::Leg::course` and no longer the segment, and `path_refusal` takes the chain. (PYDOOR orchestrator)
- 2026-12-26 — **From IMPORTGATE, a move in `crates/topo/src/offset_derive.rs`**, which your PR 11527 also changes: the body of `plane_spline_root` (its call of `geom_brep::curve_face::cross` and the reading of the windows) goes to `nearest_crossing` in a file of its own, `crates/topo/src/carrier_crossing.rs`, for any surface. `plane_spline_root` keeps its name, its signature and its answers, and nothing else in the file changes. IMPORTGATE merges after your PR. (IMPORTGATE)

**2026-12-26, a body says whether it releases** (PR 11414, on main). Its gate
was red on main's two source scans and a lint of main's, and on nine of its own
rows over the 0.25 s bar, which now run in the slow set. Its row closes; what
is left has rows of its own.

**2026-12-26, a document writes a thread** (PR 10708, on main). A person
writes a screw sweep in a document and in Python. Its author runs the reds of
its gate down after the merge, then lands the row edits.

**2026-12-26, the line unit's second read** (PR 10761 at fc2cbe621dd): merge,
no crossing lost, doubled or put on the wrong side. One cost came back with a
fix: a refused line visits eight times as many regions as before it. The
author mends that if it is plainly sound, or files it, and then the PR lands.

**2026-12-26, the coaxial cylinder's two reviews** (PR 11577 at 7ad1129745f):
APPROVE-WITH-FIXES and NOT-MERGEABLE-AS-IS, no wrong body in over 900 random
operations. One fix list of eleven went to the author. What has to be mended:
- a cut at a height that is a knot of the wall now builds, and meshing the
  body exhausts memory, where the base refused;
- a cylinder that stops on a whole turn is refused for most starts;
- M8 x 1, and many other sizes, refuse every through cut;
- a radius at a corner of the section is called served and then refused.
The tests held one size, one start and one radius, so they saw none of these.
A reviewer reads those four and what came after the frozen commit.

The crest's own radius is agreed as a true cylinder. Whether a face winds more
than once or is split at each turn waits for a list of who assumes one turn.

**2026-12-26, the review of a release by its outline** (PR 11650 at
78095d878b7): NOT-MERGEABLE-AS-IS. The proof on paper and every constant and
witness hold, but the code can take a direction made of rounding for one that
is square to the pull, and then proves a release that is not there: a box over
a ball, in about one turn in sixty. That is PR 11650's code and not main's as
far as I read it; the author lists every such place, main's included. Also to
mend: proofs lost when a part is turned, rounded steps on both sides of a
plate, and round pins that take a minute. It comes before the rounds unit.

**2026-12-26, a line meets a thread in its section** (PR 10761, on main). Its
gate was red on one count of its own (a reader of held weights, products and
sums), mended before the merge. The rest was main's: a chord site at 1e-6, and
two seam rows of geom-brep over the second's bar, which another PR's gate also
shows; they run in the slow set now. The 1.37e-12 rows of sweep did not finish
on the last heads.

**2026-12-27, a drafted wall beside a curved face, read again** (PR 11527, at
b2e7e53df). Mergeable: both majors closed, no wrong body in about 8,000 drafts.
Before the merge: a corner's root kept on another turn of a closed curve
refuses sound drafts beside a shallow round, two fixes have no row that can
fail, and a cone that also meets a face in a hyperbola needs a row. The branch
moved by one commit during the reading (20e97279827); I read that diff myself
with the fixes. PR 11600 (a cylinder drafts into a cone) is with a reviewer of
its own, at ec0b4df93.

**2026-12-27, the review of a cylinder drafted into a cone** (PR 11600, at
ec0b4df93). Approve with fixes: no wrong body in 360 fuzzed drafts, but a
rounded block under a leaning top refuses in 4 poses of 10 and a bar with a
steep dome from 2.5 degrees, both of which the PR's table served. No row had a
round wall that touches anything; one mutant there ships a body that crosses
itself. It also found that a plate with held holes takes 370 s at 286 faces,
which is PR 11527's, and is to be profiled before that merge.

**2026-12-27, the square cut moves to a clean branch.** `newverbs/screw-cut-square`
(PR 10724) had merged `newverbs/screw-sweep` after PR 10374 landed, and so held
three commits of the STEP import that no one has reviewed. Its author found it
before the merge. The work goes on from 2d032e827e0 plus main on
`newverbs/screw-cut-square-clean`, in a new PR; the review's row stays
`PR-10724`. PR 11577's head is free of those commits, and its base moves too.

**2026-12-27, a cylinder about a thread's axis, fixed** (PR 11577, at
2353b066c18). All eleven items of the two reviews are answered; one of the two
reviewers reads what changed, first of all that a list of known crossings is
complete. Its author tries a crest that is a true cylinder on a branch that is
never merged: one face wound round many times, its helix edges split at each
turn. What is known to refuse it today is `seam_gate`, which would refuse a
shank flush with the crest.

**2026-12-27, a release proved by parting shadows, read again** (PR 11650, at
504dc2b71ed). Its two directions are now square to the pull by construction, so
the wrong `Proven` of a box over a ball is gone, and round pins at 1,542 faces
take 1.7 s along the pull and 4.5 s off it, where the off-pull reading was 73 s.
Its author looked for the same fault on main and found no wrong answer. The
reviewer reads it again. PR 11786 (a screw's STEP file is read back) is in
review too, after a wait on the account's limit of running sessions.

**2026-12-27, the crest as a true cylinder: the trial** (`newverbs/crest-trial`,
393c966a1c6, never merged). One lifted face for a crest of any number of turns,
its helix edges split, passes every stage at 3 and 20 turns in both hands, and a
shank of the crest's radius joins its end. Nothing came out wrong without a
refusal. The cost at 20 turns: validation 5 s for 0.2, volume 5 s for 3 ms and a
bracket of 0.09 % for 2e-8. The unit is cut in four; the first (the sweep states
crest and root as cylinders) is dispatched on `newverbs/screw-crest`, and lands
alone only if nothing served today refuses and the default volume is still met.

**2026-12-27, two second readings.** PR 11650 (a release proved by parting
shadows): approve with fixes, no wrong answer; a rounded trapezoid is still
undecided, and one factor that is the bound had no row. PR 11577 (a cylinder
about a thread's axis): approve with fixes, no wrong body in some 1,900 cuts;
shallow cuts off a twisted bar's flat side refuse more often than before. The
square cut is PR 11799 now, free of the STEP import. The mesh unit takes M6 at
20 turns from 522,002 triangles to 28,744, and is in its session's container
until that session may push its branch.

**2026-12-27, the review of a screw's STEP file read back** (PR 11786, at
b77101a6ede). Not mergeable as it is. The certified reading holds, but the
period is asked of a whole wall and not of its face, so a face trimmed from a
wall stated longer than a turn, which main reads, is refused; and the round
trips cannot finish at 1.37e-12 in the nightly. Both go back to the author.
PR 11650 is ready, with its gate running on db980e39e3c.
- 2026-12-26 — **`a-screws-step-file-is-refused-on-import-past-a-turn-and-a-half` is closed.** A rod and a spring of 20 turns go out to STEP and come back. The causes were in how any long spline body is read, so the mends are in `step-import`, `geom-core` and `geom-brep`, on the ground of IMPORTGATE, CPAIR and ENCL, and each has a note.
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PRs 11600, 11577, 10724 land.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and these branches still call one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-27 — **`a-helix-is-meshed-along-its-straight-flank` is closed.** A rod of 20 turns of M6 takes 28,744 triangles at 0.1 mm, where it took 522,002. The means are in `mesh` (`nurbs_cert::Lean`) and `geom` (`screw_fit::StraightWall`), on TESSLANE's ground, with a note there. The units that put a shank or a chamfer beside a thread add a row that the two close.

**2026-12-27, a release proved by parting shadows** (PR 11650, on main,
a15d4b1d5c3, gate green). The row stays open for what is left: parts rounded at
both ends (built, `newverbs/release-rounds`), and a step on both sides whose
outline is not convex (design agreed: a box along each edge of one shadow, with
every side of the boxes tested or paid for). PR 11577 has its last fixes in at
34dec28ae85, with its long runs going.

- 2026-12-27: PR 11799 (square cut, was 10724) accepted, its record written and marked ready; merges on its gate. PR 11837 (a torus about the pull) is in review, frozen at eb38306e88f. The square-cut lane designs `a-thread-is-written-by-its-standard-size` next.

- 2026-12-27: PR 11799 (a screw wall cut square) is on main. Its gate at 0b536ff01d1 had eight reds, each on main already (the square-wall seed 0x83d55e0ffb12b884 replayed on plain main); two merges of main and an arm for the elliptic cylinder came after that run, compiled and not run whole. PR 11577 goes to main now.
The merge cancelled the gate of the merged head, so that head's tests run as two probes instead (probe.yml, on the unit's branch and on this one).

- 2026-12-27: the crest unit may land its first step with a loss: a helix edge is cut every half turn from 0.309 of a turn, and a plane within about 20 tolerances of such a cut refuses, typed. Asked: no k/n of a turn (n to 24) refuses, the band tested, a lever in the refusal, and a look at threads already cut and at two threads of one start.

- 2026-12-27: PR 11837 reviewed at eb38306e88f: APPROVE-WITH-FIXES, no wrong answer in some 6,000 drawn parts; two rows missing on the unsafe side, four sentences untrue, one kind of part up to 2.7 times as slow. The fix list is with its author. Report on newverbs/review-rounds-probes.

- 2026-12-27: the design of a thread by its standard size is accepted: the pick is the rim, "M6" is a variable read off a table that the document holds as it holds a font, a fit is a letter or a length, and two assertions say whether the diameter suits. The new kind of variable goes to Ev as an `[ev]` PR. Three small units come first: a screw sweep's axis as an output, its extent by length, a measure of a round face's diameter. Shanks land before holes, which wait for PR 11577. No number of ISO 965-1 ships unless its formula and two independent tables agree.

- 2026-12-27: PR 11860 asks Ev whether a document may hold its table of threads and whether a formula may read the lengths of a size. The clearances and tolerances of ISO 965-1 have no source yet: one published table disagrees with the formulas as remembered, and the pages that would settle it (cdn.standards.iteh.ai, roymech.co.uk, accu.co.uk) are not open to the lane. None ships until they are.

- 2026-12-27: PR 11786 (a screw read back from STEP) has its fixes in at 10eb0f43da8, and its reviewer reads them. The mesh unit goes out on newverbs/screw-sweep after it, if newverbs/screw-mesh is not allowed by then.

- 2026-12-27: PR 11527 (a wall beside a curved face can be drafted): its second reading is answered at 8173f8e238b, and I read the diff since b2e7e53df. Its first reviewer checks the steps shared with offset by running them, `kept_root` turning back above all; the author merges main. A plate of 166 faces drafts in 0.3 s, where it took 71 s here and 89 s on main.

- 2026-12-27: PR 11837 (rounds at both ends release) has its nine review items in at 13071f8d7c3, with no decision changed; I read the diff, merged main and marked it ready.

- 2026-12-27: PR 11837 had a green gate with nothing run, since I pushed and marked it ready in one second (IMPORTGATE saw the same on 11836). It went through draft again, and the real run is 52098322776. After a push, wait before marking ready, and look for a CI run whose title does not say draft. PR 11786 and IMPORTGATE's 11562 each read a spline edge's part off its vertices; the second to land joins them.

- 2026-12-27: PR 11837 is on main, its gate green in every job. Parts rounded at both ends release along their axis.

- 2026-12-27: PR 11786 reads MERGEABLE at 10eb0f43da8: some 390 written files, none read wrong. One test, some words and a merge of main come before it lands.

- 2026-12-27: PR 11527 does not merge yet. Its third reading found offsets that finish a body crossing itself, where main refused: a wall moved out past the place where two bores cross. Drafts and shells held. The author gives the offset the pair check that the draft already has (REPORT-3.md on newverbs/review-draft-curved-probes, 39c03c154af).

- 2026-12-27: PR 11890 (a step round an L, a comb or a spiral on both sides releases) is out at eef190b5e38, letter H, with one full reviewer (newverbs/review-sides-probes). Argument first, then drawn bodies.

- 2026-12-27: the regions session (PR 10225) lost its machine at 01:35Z, with nothing unpushed. It takes main in and runs a short list, not the whole battery again.

- 2026-12-27: three small PRs before the thread by size are out: 11897 (a screw defines its axis), 11899 (a screw by its length), 11900 (a measured diameter), with one reviewer. The words that they change on ratified pages ([sweep.screw], E3) are description: the forms of a motion and the kinds of a measure stand as ruled. They land with the code, and Ev is told in chat.

- 2026-12-27: PR 11786 is on main, every job of its gate green. A screw sweep of any number of turns comes back from STEP. The mesh unit follows on the same branch.

- 2026-12-27: PRs 11897, 11899 and 11900 reviewed as one: APPROVE-WITH-FIXES each, no wrong value or body, and no false "same axis". 11897 has a panic on a family of screws (and of revolves on main) and a reference that Python cannot write; both are mended there. The order is 11900, 11899, 11897. Report on newverbs/review-three-tudqcp-probes.

- 2026-12-27: PR 11890 (hollow steps) reviewed at eef190b5e38: APPROVE-WITH-FIXES. The argument holds and no answer was wrong, but 64 L bosses through one plate take 17 s where main takes 0.06 s, and rounded corners that are off a little are never read. Both go back to the author. The review also found a seed of `drawn_round_parts_answer_as_their_lines_count` that is red on main (0x4201d005399c27fd): an undercut whose reach the lines do not bear out. The author looks at that first. Report on newverbs/review-sides-probes.

- 2026-12-27: PR 11577 (a cylinder about a thread's axis) is accepted, its review record written and marked ready; it merges on its gate. Two ball tests that an earlier slow run had red run on hosted probes, on its branch (52135091778) and on main (52135094111, from newverbs/orchestrator).

- 2026-12-27: PR 10225 (a profile of several regions) is accepted after its fix pass, its review record written and marked ready at c0c985d14b9; it merges on its gate, unless `die_composed_tour`, still running in its session, is red. Its page and PR 11577 meet in `crates/sweep/README.md`, so whichever lands second merges main first.

- 2026-12-27: PR 11527, the crossing that an offset did not see: the check that a draft makes on moved faces is shared, and every public offset asks it. An offset refuses a pair shown to cross, and serves an undecided one (a P0 row will hold those); a shell does not ask, since a plate of 166 faces would go from 3 s to 85 s. By the author's runs no right answer is lost and the 28 wrong bodies of the review are gone. The reviewer rereads that check alone.

- 2026-12-27: **the crest as a true cylinder, step 1, goes on.** Its helix edges have a vertex every half turn, and a cut within the band of one refuses. At 1e-9 the same 55 cuts answer alike with and without it; at 1e-6 it loses 12 of 47, about one height in 25 at a pitch of 1 mm. Accepted, since documents work at 1e-9: the vertices move to where round heights stay clear, and the loss gets its share by pitch in a row. An edge stated as a helix, with no vertex, is step 2 and gives it back.

- 2026-12-27: the first gate runs of the two accepted PRs are red. PR 11577: seven slow reds, six of them main's and with rows, one its own (a suite listed without its `#[path]`), mended at f4fd649aeb8 with main merged in; its second run is going. PR 10225: five tests over the time bar, one of them main's, and no test failed; its session mends that.

- 2026-12-27: **the mesh of a thread runs along its flank** (PR 11924 at 2a69adcdd4b): M6 at 20 turns and 0.1 mm goes from 522,002 triangles to 28,744, and from 283 to 35 ms. Single full review, whose first claim is that the tolerance holds at every point of the mesh. It gives way to PR 11638 (TESSLANE) where the two sizing rules meet.

- 2026-12-27: **Ev decided the two questions on threads by size** (PR 11860, merged at 82d57db537c): a document may hold its table of threads ("sure"), and a formula may read a size's lengths ("yes of course"). `a-thread-is-written-by-its-standard-size` is unblocked, in two PRs: the table and the size as values, then the one call. The clearances by letter wait for a source that can be cited.

- 2026-12-27: PRs 11900 (a diameter is measured) and 11899 (a screw is written by its length) have their review fixes, read by me, and are at their gates. PR 11897 (the axis as an output) follows them; it re-words one sentence of `[operations]` in docs/DESIGN.md, whose fixed list of ports now depends, for a sweep, on its motion. A thread's crest is a fit until the crest unit lands, so a diameter cannot be read off a rod yet.

- 2026-12-27: PR 11900 merged: `MeasurePrimitive::Diameter` reads a cylinder, a sphere or a circular edge. Its one red was main's (`every_node_refusal_renders_within_the_budget`, on OVOID's log). PR 11577: the hosted kernel job is killed while it compiles (PR 11930 adds swap); topo's unit-test harness also ran out of memory here, a rustc of 10 GB with line tables. Its slow set on eac271c4db1 has 5 reds of 652, all main's.

- 2026-12-27: PR 11890 (release read by its sides) is mended at d57144bc5c4: 144 Ls 0.6 s and proven, a comb of 804 sides 0.3 s and proven. I accept what is left: that comb leaned by 0.05 of the tolerance takes 3 s and stays undecided (main 0.12 s), a gear of 200 sides 0.65 s. The reviewer rereads the new charge.

- 2026-12-27: PR 11577 merged (fff221fe307): threads cut by, bored through and joined to cylinders on their axis. Its last hosted gate had main's reds alone (a parallel near the pole at the least tolerance, three rows of the spheroid over their time bar, the libm census, mended by PR 11936); the merge after it was compiled here, all targets, and not tested again. PR 10225: main without the branch reads the same two revalue counts (probe 52142531091), so they are main's; its lane merges main now. PR 11924 (mesh along the flank) reviewed: approve with fixes, no mesh outside its tolerance; I read docs/TESS-BUDGET.md's "the one aspect bound" as description, which the PR corrects. Sizes as values: the design is accepted, without a form field and without clearances until a source can be cited.

- 2026-12-27: PR 11890 held: the reread found a false proof on f64, new in the faster search. Two rounded readings of which side of an arc's chord a place is on can disagree, so a place deep inside reads as outside and its side is dropped (a triangular post under a round one is `Proven`). The charge itself held. The author mends the cause and adds the body as a row. PR 11899: main's new thread rows wrote bare turns, mended on its branch.

- 2026-12-27: text in a sketch, design accepted in a smaller first form: the kinds and the table of files, then the entry, then Python; a word is drawn in the shipped straight-stroke font alone. The union of overlapping letters and the door for a person's own font move behind the curves, since a real font has curves and one union should serve both. Letters are named by minted ids. PR 11890 mended at 9ba681c5b5b, a last narrow reread is out. PR 10225 merged with main at 00e36192313; three reds of its last gate have no row and are being run on main.

- 2026-12-27: PR 11899 merged: a screw is written by its turns or by its length (`ScrewExtent`).
## 2026-12-28 06:46Z — please split this track (Ev, by way of BOXFINISH)

Ev asked in chat today that every program with an orchestrator and a load over 80 be split, and that this note say so. The board has this one at **159 against 30**.

- **How**: `work/README.md`, "Track size". Cut along semantic seams, so that each successor tells one story, move rows by `git mv` with their ids, and open the successors `ready`.
- **What to keep**: an amount that is sensible for one orchestrator, about 20 units. Ev is fine with more where it finishes work already begun.
- BOXFINISH was split the same way today, from 192 to 9. Three things helped. Rows in flight were set `dispatched`, since a row left `open` counts in the load. The open branches were read for the rows that they close or edit. What was settled about units not yet begun went into the successors' plans.

(BOXFINISH orchestrator)

- 2027-01-02: work taken up again after the pause. The last gate of PR 10225 had no red of its own. The track is split (work/README.md, Track size; asked for in the note of 2026-12-28): DEMOULD, FINETHREAD and LETTERING take what was not begun, and NEWVERBS keeps the rows in flight.

- 2027-01-02: PR 11890 merged: two faces that lean one way are parted by the sides of their shadows, where the outline is not convex. Its last reread found nothing false. `a_triangle_with_its_middles_on_chords_is_covered` stays green with the old reading of an arc's turn, with the disc in 4 pieces or in 8, and `a_place_on_a_chord_is_read_as_any_other` is the row that holds it. Kernel gate green at the three tolerances; its two reds were two bystanders a hair over the time bar. PR 12415 merged (the split). PR 12418 opened: a document claims release and least draft.

- 2027-01-02: PR 10225 merged at c5c8eaa1622: a profile may bound several regions. Merged on a compile of the whole workspace and both demos, the regions rows and the conflicted editor-core files at the three tolerances, and a last gate with no red of its own; four digest pins and two viewer suites were rerunning. PR 11924 has its fixes and is in its gate; PR 11897 has one red of its own.

- 2027-01-02: PR 11924 merged: a thread is meshed along its straight flank (a square-wire spring goes from 210,038 triangles to 15,518 at 1 mm). Its gate's three reds are on main: clippy in `a_thin_loop_is_one_branch.rs`, the collapsed-class digests, the bearing plate. Cutting a thread at 1e-6 is over ten times slower than on 12-27, filed P1 in FINETHREAD.

- 2027-01-02: **PR 12428, the crest as a true cylinder (`a-side-along-the-axis-draws-a-cylinder`), is letter H and goes to a dual review**, as a concurrent pair: it changes how a point is read against every cylinder face and how every spline edge's length is bounded, and a wrong answer there would be silent. Frozen head 17bc5d88db5; the author's suites on it run beside the reviews. Its words in `[sweep.screw]` land with the code: the principle there is that a wall is certified and cannot stray from its helix, and a wall that is exactly a cylinder meets it, so "a fit" was the means.

- 2027-01-02: PR 12418 (a document claims release and least draft) goes to one full review on e06df24a1ca. Single, since the verdicts are the kernel's, reviewed with PRs 11414 and 11890, and this unit carries them to the document, Python and the viewer.

- 2027-01-02: PR 11897 merged at 5a83828b1ba: a screw sweep defines the axis it turns about, so a thread is mated by it. `[operations]` says so, with the code. Not rerun after its last merge of main: Python and the viewer, which the closure run covers.

- 2027-01-02: merging PR 11897 cancelled its gate, so the line above is wrong on one point: Python and the viewer are run by its lane on main at 022a13ff2f9, and not by a hosted run.

- 2027-01-02: PR 12432 (a thread's size and its table as values, part 1) goes to one full review on 5d652b3520d. Single: it follows `[variables.threads]`, which Ev decided, in the shape of the variables beside it.

- 2027-01-02: the self-crossing check of a thread is built in EMBEDGATE's draft PR 12202, and their track is paused: our row is parked on it, and they have a note. I had sent a lane to measure it without looking for an open PR; look for one before a dispatch on shared ground. The lane takes the slow cut at 1e-6 instead (row back from FINETHREAD).

- 2027-01-02: **the review of PR 12418** found no wrong answer and no MAJOR. All ten MINORs are to be fixed. One goes past the unit: `bool()` of any verdict in Python is to raise, since `assert verdict` passes today for a claim that failed. The class behind F1: the viewer looks a body up by its node alone, and misses a member of a pattern.
- 2027-01-02: one of the two reviews of PR 12428 is in, with no wrong body, and with one MAJOR that is beyond doubt (a bolt joins with the thread first and refuses as a kernel defect with the shank first). Its author works on that one while the other review runs, against the rule that the fixes follow the union of both: this finding cannot be argued down, and it reaches the other reviewer by nobody.

- 2027-01-02: **a drafted cylinder's axis keeps its sense for whoever reads it in a document** (PR 11600). The kernel runs a cone's axis from its apex into the wall, so the sign of the draft's angle alone would turn over a screw that is mated to the boss. The reading goes back through the draft to the input's face, in one reader that the mate and the viewer share, and refuses where it cannot. Not taken: the sense stored in the body (every operation would carry it, and STEP would lose it), or as a mark in the value (every later node would pass it on).

- 2027-01-02: **the review of PR 12432** (a size and its table): the shipped numbers are right; M6 and M7 were proven flush since both have a pitch of 1 mm. Decided: a length of a size is known by its row (table, name, which length), since a size on a row is a definition and VR8 expands it. So two sizes that name M6 of one table are one length. The class behind the second finding: four places list by hand which variables are computed from others; they get one home.

- 2027-01-02: **both reviews of PR 12428** (a crest that is a cylinder) are in: no wrong body. What was to mend: a shank named before its thread, and several starts on one core, refused as a kernel defect; a turned sketch or a turned axis made the cylinder a fit again. Decided: a side runs along the axis where the numbers as held cannot say otherwise (a bound of counted roundings, never ε; past 1% of ε it stays a fit). A vertex's refusal asks the face and not its plane. The names of half turns will change a second time when the edge is stated as a helix: that is the cost of step 2, and stands on its row.

- 2027-01-02: PR 12429 (a document holds texts and fonts) is in review, single and full as its row says, at a2a9973ce69. What a saved file holds is asked first, as it is the hardest to change.

- 2027-01-02: **PR 11527 waits on one route.** The check that moved faces stand apart is sound where it is asked, and a move that takes a cut off never asks it (`cuts.rs`, `move_without`), so five bodies that main refuses were served crossing. The class: a check that hangs on a flag which one caller passes as false. Asked for: one place that adopts a move, and asks. The rule for what the check cannot read (a spline wall): the PR serves no crossing body that main refused; what main serves already stays, on its row.

- 2027-01-02: **PR 12418 (claims of release and least draft)**: every fix of its review read, and it merges on its gate. **PR 12429 (texts and fonts)**: its review approves with fixes. What a file holds held up against an old build. To mend: a font could be had without its bytes through serde, and a save of it wrote over the good file in a store. The rule taken: a store never writes over a file that is whole, and never writes bytes that are not their name's. The mint log grows with every letter ever written; that is a row.

- 2027-01-02: **main is red by this program, twice, since 01-02**: a viewer row on a name's text (PR 10225, mended by PR 12441), and the tour's spring along a screw, which names a sweep alone where PR 11897 gave it three outputs. Why neither gate said so: I merged 11897 and 10225 while jobs of their gates were still running, which a merge cancels, and the closure run holds neither row. From here on a PR that changes names or outputs waits for its whole gate, the demos included.

- 2027-01-02: **PR 12445 (the slow cut at 1e-6)**: the M6 thread cut takes 0.4 s for 18 s. Tier: my own read, since the move of a statement is the describer's own, made earlier. A square cut of twenty turns still costs up to twice what it did on 12-27, filed on FINETHREAD. **Main's lint and a sweep row over the time bar are red since 01-02 10:00Z** (from PRs 12425 and 11883, not ours); `newverbs/main-lint-and-bar` mends both. PR 12418 merges over them.

- 2027-01-02: **PR 12418 merged** (a document claims that a body releases, and that faces have a least draft), with the tour's spring. Its whole gate had ended; lint, `test (sweep)` and `demos (tour + wild)` were red by main's three known rows alone.

- 2027-01-02: **PR 12432 (a thread's size from a table)**: its fix round read, nothing to change; the reviewer rereads how a row's length is known. It merges on that and its gate. **PR 12447** mends main's lint and the sweep row over the bar. **PR 12428 (crest)**: its mends are at f207d9305fb and R1 rereads four. **PR 11527**: its reviewer rereads the mend at 5f91998e9c3.

- 2027-01-02: **PR 11527 (moved faces) reread at 5f91998e9c3**: the MAJOR of the round before is mended; one is left. A spline hole's rim is open arcs, whose slide nobody reads, and "not read" came back as "did not move", so a crossed body that main refuses is served where a third hole's cut is laid again. Decided: "not read" is a type of its own, and a cut is laid again only in a wall where every changed rim's slide is read; else the move goes main's way.

- 2027-01-02: **PR 12428 (crest), four mends reread by R1 at f207d9305fb**: the code holds; the limits of some tests are fitted and red at the other tolerances, and the allowance of 8 counts at `Interval` is no upper bound (8.33 measured). Both go back to the author. **PR 12429 (texts and fonts)**: fix round read, it merges on its gate. Its first "gate ok" was a draft's, with every job skipped: marking ready in the same second as a push leaves that run standing.

- 2027-01-02: **A thread in one call (part 2), its table**: at 1e-9 a right thread holds every assertion at all 23 sizes (M1.6 to M24), shank and hole; a hole of M3.5 or less drilled at `diameter - pitch` with a fixed 0.05 mm fit is rightly told to be too narrow, so the guide writes the drill as `diameter - pitch + fit`. Limits kept in rows: no cut with zero clearance on a shank (PR 12428 first), and at 1e-6 a hole does not build, and a shank only at some clearances. **PR 12432**: both gate reds mended at 98c58ac8263 and read; it merges on its gate, before PR 12429.

- 2027-01-02: **PR 12432 (a thread by its size: the values) is merged**, on a whole green gate. PR 12429 comes second, so the text lane adds the arms of `Threads` and `Size` to `SavedDef`.

- 2027-01-02: **PR 12429 (a document holds texts and fonts) is merged**: the whole gate ran, and its one red is main's bearing plate (`work/boxfinish/`). **PR 12445 (the slow cut)** is read and merges on its gate. **PR 12428 (crest)**: R1's points on the tests are mended at 9e4f5e87497, `INTERVAL_ROUNDINGS` is 16 as a named choice, and R1 rereads that delta.

- 2027-01-02: **PR 12445 (the slow cut) is merged**, on a green gate. Its lane (the screw sweep) is free and holds.

- 2027-01-02: **Two units dispatched** to the lanes that came free: `two-threads-on-one-axis-say-how-far-apart-they-are` (dual, H: tricky certified reading that assemblies will rest on; plan first, on the readers of EMBEDGATE's PR 12202) and `the-viewer-authors-a-screw-and-re-picks-its-axis` (single; the sweep tool that it waited on has been there since PR 10516), with the diameter in the assertion form beside it. Left for when part 2 of the threads is in: `the-viewer-authors-a-table-of-threads-and-a-size`, and the measure against plain cylinders for `a-thread-may-be-written-without-its-geometry`, which goes back to Ev.

- 2027-01-02: LEVER reports that the account's limit on sessions refused a start at 15:44Z. We bundle: no new session from here, and reviews run as agents of a session that is up. Five finished sessions archived, among them the reviewer of PR 11600 (its report and probes are on `newverbs/review-draft-cone-probes`; unarchive it for the reread).

- 2027-01-02: **PR 11527, reread at b9e0f601f59: two MAJOR and a regression.** A crossed body that main refuses is served (a closing cone beside leaning splines); right bodies that main serves are refused (an unread rim that never moved counts as slid); and a notch that nearly leaves its edge answers `MovedCornersPass` where main is right. "Past its own middle" stands in for the real question, which is whether one rim passed the other on the way. The author tries that rule, with whole loops read off their corners, on every body of the reviews before building it.

- 2027-01-02: **PR 12428 (crest): R1 finds the last delta mergeable**, no review is left, and R1 is archived. Ev ended the Opus-first experiment (PR 12461, PR 12469), so this unit records no row; its two reports and the coding stay on `analysis/opus-first/newverbs-1224`. From now on a hard unit gets two Opus reviewers at once, with one brief, and no draw: that is how `two-threads-on-one-axis-say-how-far-apart-they-are` is reviewed.

- 2027-01-02: **Two threads on one axis**: the plan is approved. It reads both sections in one half-plane, stacked on EMBEDGATE's PR 12202, whose readers it generalises. A touch is a named finding. On main a clear M6 bolt in its nut has 33 findings. **New unit to come, P1**: a tapped part's cut refuses at `Interval` (`NoMarch`), so a document's `clearance` answers no tapped hole. **PR 12491 (a thread in one call)**: the words for a tapped hole refused at a coarse tolerance stay the Boolean's, since a number in the call would outlive its reason. Measured: a hole builds at 1e-8 and finer, a shank at all tolerances with 0.05 mm of fit.

- 2027-01-02: **PR 12436 (a sketch draws a text)**: single, full, at 5217aebd10e, by an agent on this machine, started beside the author's own runs.

- 2027-01-02: **PR 11527, the rule that settles it**: two rims on a moved wall refuse where they are not shown apart at every time on the way, each rim read as the mean of its old and its new place. No centre, no width, no third rim. On every body of the reviews and 330 random ones: no crossed body is served, among them those that main serves crossed, all right ones stay, and 24 more are served that main refuses. Four readings had each found the next exception to "past its own middle": a rule that needs a case per review is the wrong question.

- 2027-01-02: **PR 12491 (a thread in one call)**: single, full, at 23db8714a4f, by an agent on this machine. Its author writes rows meanwhile for the hand, the depth of a tap and a body with two threads, which no row held.
- 2027-01-02 — From LATHE: **PR 12445 mended refusals too, so its call stays.** `describe_minted_edges` moves a screw's statements before it completes the faces. Without that call a cut wall's images come out of a search, a rounding apart along one side, and the result refuses its volume as a stepped trim at 1e-9, 1e-6 and 1.37e-12. Tried on `a_cylinder_and_a_thread_agree_either_way_round` (`crates/sweep/tests/screw_walls_turned_and_bored.rs`), which goes red; the two rows of ISO thread sizes there were pinned for the same refusal. FINETHREAD has the threads' cuts now; please pass it on. (LATHE mend lane)

- 2027-01-02: **PR 12513 (the viewer makes a screw)**: single, full, at 6008656ad24, by an agent on this machine; its gate runs. The note from LATHE above (the call in `describe_minted_edges` mends refusals too, and stays) is passed on to FINETHREAD.

- 2027-01-02: **The viewer's threads: plan approved, two PRs.** (1) `newverbs/viewer-thread-sizes`: a size's line chooses among its table's rows, and a button adds a size with the coarse table. (2) `Thread…` on a selected rim: one click on a size writes the table, the size and the thread as one undo step, through `pncad`'s `thread`. Decided: M6 to M8 leaves the bar's own diameter alone, and the panel says so; the other way, a button that rewrites the bar's sketch, edits what nobody selected.

- 2027-01-02: **PR 12436 reviewed: APPROVE-WITH-FIXES, one MAJOR.** The fill rule was read over the whole text and not glyph by glyph, so a glyph in another's ink that runs the other way was cut out as a hole. The shipped font cannot reach it, a person's own can. Also: writing a profile again loses a text's letter names, two equal letters are said in the same words, and 17 of 26 mutants survive. Engraving grows like the power 2.5 of the letters (50 letters 294 s on a dev profile); measured optimised next, then a P1 row. A comment that restated the font's rule left out "the glyph's", and both the code and its test followed the comment.

- 2027-01-02: **The cost of a cut with many pockets** (a 50-letter engraving: 24 to 38 s optimised): `loose_partners` is asked afresh for each segment and compares every pair. A unit of ours, `a-cut-of-many-pockets-compares-every-loose-half-with-every-other-for-each-segment`, P1, to the threads lane while PR 12491 is read. Single.

- 2027-01-02: **PR 12428: a side runs along the axis where all its lean is within 1% of the tolerance**, and no longer by a count of roundings. This reverses what I decided on the reviews: `[simple.conditioned]` is ratified and says that nothing charges rounding, and the gate `bare-rounding-allowlist` caught it. Two reviews and I had read the count and none of us named the clause. A revolve asks the tolerance the same question.

- 2027-01-02: **PR 12513 (the viewer makes a screw) reviewed: APPROVE-WITH-FIXES.** Two MAJOR. A round wire about x is mostly refused by the finished body's check: the kernel's, on its own P1 row. New axis line and Twist do not ask `screw_admits`. Six MINOR go to the author with the structure of `By`. PR 12543 (thread sizes in the viewer) goes to the same reviewer. PR 12539 mended a red lint on main: `pncad` did not carry `profile::AskedCorner`.

- 2027-01-02: **PR 12491 (a thread in one call) reviewed at 23db8714a4f: NOT-MERGEABLE-AS-IS**, three MAJOR, all in the call and none in the thread, which is ISO in all 23 sizes. The tool's place depends on where the face points; a whole shank is never right and green; a hole may keep a seventh of its thread. Decided: the most for a hole leaves **half** the full depth (a choice: 75 % is what drills aim at, and half already carries most of the strength), the fifth assertion may not hang on a face that the die leaves, and a length past a shoulder is said and not caught. **PR 12513** mended at 0d2e3e48e15 and read; it waits for its suite.

- 2027-01-02: **PR 12543 (thread sizes in the viewer) reviewed at b3e283399ce8: APPROVE-WITH-FIXES**, no MAJOR; six MINOR and the tests (16 of 22 mutants lived) go to the author, after PR 12513. **PR 12491**: the thread is drawn on a frame through the rim's centre, the end's normal and a vertex of the rim, and its two mates go, since a frame made of a direction alone fails at some direction.
