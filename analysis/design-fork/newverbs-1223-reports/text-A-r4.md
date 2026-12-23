# Text fork, round 3: designer A on the font reader

## Recommendation

**Yes, and from the start: each font names the reader that interprets it, and the reader is run by an interpreter in our program.** (likely)

I would change the proposal in three ways:
1. The **font** names the reader.
2. The **program** holds readers. Folders and parts do not.
3. We ship **every reader we ever publish**, because a reader is data and not code to maintain.

A *reader* here is the font library compiled to one WebAssembly file, named by its hash.

## 1. Does it earn its cost?

| Alternative | Final state |
|---|---|
| **Comparing versions before each update** | Workable, and enough if letters moving rarely is acceptable. It misses anything outside our set. "A document that says nothing gets the old version" also stops being clear after two updates that looked harmless: which one did it mean? |
| **Building old versions in** | The program links every old library for good, with its bugs |
| **A fingerprint of the letters** | Reports a move and cannot undo it. Unneeded once the reader is fixed |
| **A reader inside the part** | 0.4 to 0.5 MB compressed in every labelled part, and it lets a part bring its own program (see 3) |
| **A named reader** | Letters move only by an edit |

- **Why from the start:** there is one way that text is read, every font names its reader, and no update needs a judgement about old parts.
- **A second benefit:** a font is foreign input. If the library panics on one, that becomes a typed refusal and not a crash of ours.
- **Honest limit:** one Arabic word in four files moved between the oldest and newest versions tried. On that evidence alone I would not have built this. It is worth it because Ev wants the independence and it costs little.

## 2. Where it is held, and who names it

**A `Font` is the font's bytes plus its reader's hash.** Only the pair says what a string looks like. Naming the reader on each text entry repeats it. Naming it once per document leaves a shared font with no meaning of its own. Moving to a newer reader is one edit to the font, shown before it is accepted.

| Case | What happens |
|---|---|
| Lone part holding its font | Builds in any program that has the reader |
| Shared font document | It fixes the reader for all its users. They move by the pin update that they already have |
| Older program, newer reader | Refuses by name: update the program. It is what an older program does with any newer document |
| Program that dropped a reader | Refuses by name, and offers to install that reader or move the font to the current one |

**Keep them all.** We decide when to publish one, perhaps yearly, so twenty readers are about 10 MB. Dropping one later stays possible. A browser can fetch one by its hash. This also removes any need for folders to keep readers.

**The hole to design for: the call between kernel and reader is permanent.** Every published reader must keep working with every later kernel. So the first version should take a tagged record (font, text, and later direction, language, features). It should return glyphs, clusters, outlines, the capital height and typed failures.

## 3. Safety and determinism

I built a small host to test this, on 27 fonts.

- **In a browser it fails as normally configured.** The interpreter compiled to WebAssembly overflowed the stack in Node. With its `portable-dispatch` and `deterministic` features on, it gave the same 81 results as the native one, including the count of steps used. A string took 13 ms there, and about 3 ms natively. Use those features everywhere.
- **Use a fresh instance for each string**, so that no string can affect the next. The experiment reused one. Fresh costs about 3 ms in all; the compiled module can be kept, and results memoized.
- **Limits work, and must be generous.** The largest run took 12 million steps and 14 MB. Too few steps and too little memory both came back as errors. How steps are counted may change with the interpreter's version, so set the limit hundreds of times higher, and report it as a cap reached (`[loud-failure]`).
- **A defect in the prototype reader:** it drops outline failures. All 300 damaged fonts that I tried, some of them cut short, "drew something". A real reader must report a glyph that it cannot outline, or letters vanish silently.
- **Floating point:** WebAssembly fixes every result except the bits of a NaN, which `deterministic` makes canonical. Refuse any output that is not finite. ARM is untested.
- **The list of hashes is needed, but mainly for another reason than security.** A sandboxed reader can only return wrong shapes or run out of steps. But a part that brings its own reader brings an arbitrary program that makes geometry, which `[recipe]` forbids: anything Turing-complete lives outside the document. So only published readers run.
- **What moves to the interpreter:** its updates could still change a result, but only by breaking a small, fixed specification with a public test suite. Its 2.0 line is new, with six patch releases listed since mid-November, and the audits it lists cover 0.31 to 0.38. Pin it, and rerun the comparison when it changes.
- **Publishing needs care:** a pinned toolchain, a build that CI can reproduce to the same hash, and the libraries' licence notices.

## 4. Ratified clauses

- **`[pure-model]`**: strengthened. What a string looks like is now stated by the document.
- **`[determinism]`**: kept, and exceeded for text. The rest of a part can still change with our kernel.
- **`[one-way]`**: holds if the kernel never also calls the library natively. The viewer's own copy, for its menus, draws no part. Trimming a font at the door may use native code, because its result is stored bytes.
- **`[assemblies.pins]`**: not repeated. A reader has no document id and no head. It is named by content alone.
- **`[recipe]`**: respected only with the list of published readers. The text should say so.
- **Crate landscape**: gains `wasmi` (MIT or Apache-2.0). It pulls in about eight small crates with its text-format feature off. `harfrust` and `skrifa` leave the kernel's graph and are built apart.

## 5. Reading a named value from a pinned document

**I agree**, and withdraw "fonts and nothing else": a thread row is a second real need. State the rule generally and admit kinds one at a time.

- **Admit** a variable that is *named* and *free* in the pinned document, of a kind that is complete in itself. Today that is a font and a thread row. The reference holds the variable's id, so renaming it breaks nothing.
- **Refuse**, by kind:
  - bodies, which an instance already serves;
  - poses and selections, which mean something only in their own space or body;
  - anything defined there by a formula or by another read.
- **Leave plain lengths and angles for later.** They can carry a tolerance, and two parts reading one toleranced length are correlated. That needs its own answer.
- **ε is not compared**, since reading decides nothing. A thread row carrying tolerance classes must hold them as plain data for this to stay true.

**Shipped documents:** agreed, with one condition. A pin names an exact version, so "always resolve" means that the program keeps every version it has ever shipped. That is cheap for thread tables. For fonts, ship few.

**How the reader fits:** the program ships two sets of things that it only ever adds to, documents and readers, both found by hash. A shipped font document names a shipped reader. A reader is not itself a document, since it is part of our program and nobody authors it.

## 6. Questions for Ev

1. May a document read a named value from another document that it pins, starting with fonts and rows of a thread table, with a few such documents shipped in the program?
2. May a font name the exact version of the library that reads it, so that its letters move only when someone edits the part, with the program running only versions that we published?

The rest of the old question 1 (a part holds its font or shares it) goes in the body of the first.

**Plain:** shipping every reader, the limits, the interpreter's settings, the shape of the call, how a reader is built.

## Confidence, and what would change my mind

- Sure that it is sane and works, in Node as well as natively.
- Sure that the font should name the reader. Likely on building it from the start, and on holding readers only in the program.
- I would fall back to comparing versions if results differ on ARM, or if CI cannot reproduce a reader's hash.
- I would let folders hold readers if we ever really drop one.

**Not checked:** ARM, a real browser, reproducing a reader's build, and very large fonts. Damaged fonts were tried on one font only. My test code is in `/tmp/claude-0/s/247852690265/scratchpad/designerA-r3/`. The tree is untouched.
