# Text fork, the font reader: designer B

## Recommendation

**Do it, from the start: a font is read by a font reader named by hash, the font names its reader, and the kernel holds an interpreter and no font library.** Confidence: likely. It is better than the alternatives for a reason beyond the one Ev asked for, and it has six holes, all closable, listed under 3.

## 1. Is it better, and from when

| Alternative | What it gives | Where it falls short |
|---|---|---|
| Compare versions before each update | Catches a moved letter in our set of fonts and strings | Misses a user's own font. When a difference appears, the only way to keep old letters is to build the old library in, which is the "bundle forever" Ev objected to |
| A fingerprint of the letters in the document | Reports a move by name | Detects and cannot restore: without the old library there is nothing to run. It is also a derived value stored beside its source |
| A reader carried in each part | A lone part always builds | 0.5 MB compressed per part. This is not a different design, only one answer to "where is the reader held" (see 2) |
| **The reader** | Old letters stay, on any machine, with no old library in the program | One interface of ours to keep stable, and the holes below |

**From the start, for three reasons:**

- **It settles something I could not last round.** I said my answer would change if the font libraries proved non-deterministic across platforms, and nine `harfrust` files use `f32`. WebAssembly fixes floating-point rounding by its specification, so this stops depending on the libraries.
- **The dependence moves onto a standard.** A reader's result is fixed by its bytes and the WebAssembly specification. An interpreter update then cannot move a letter, short of a bug.
- **Deferring leaves two ways for a time.** It loses nothing in the final state, since the first reader can be compiled later from whatever version was built in. But until then the kernel side depends on the font libraries, and that code is then removed.

The trade in code, by line count of the registry sources: about 116,000 lines of font library leave the kernel's dependency graph, and about 105,000 of interpreter enter it (`wasmi` 2.0.6 with its three companion crates 67,000, `wasmparser` 38,000). Not a saving; a swap for something with fixed semantics.

## 2. Where a reader is held, and who names it

**The font names its reader.** What a font means is its bytes as read under one version of the font rules, so the pair is one value.

- A shared font document then fixes the reader for every part that reads it. Moving to a newer reader is one edit there, and each part takes it by moving its pin.
- If the text named it, two labels in one font could disagree. If the document named it, two parts reading one font document could.

**It is held like any pinned content**: shipped with the program, or kept in the folder's store.

| Case | What happens |
|---|---|
| Lone part, reader still shipped | Builds |
| Lone part, program has dropped that reader | Refuses by name. It can offer the current reader and show the new letters. **It cannot show what changed**, since that needs the old reader to run; the PR comment promises this and should not |
| Shared font document | The folder's store holds the reader, as it holds the font |
| Older program, newer reader | Refuses: the hash is not on its list. This is the same as any document made by a newer program |

**On dropping readers.** Because the reader no longer follows the kernel's lock file, a new one is published only when wanted, not at every library release. Ten of eleven upstream updates changed nothing, so few would be published. At 0.5 MB each, keeping all of them is cheap, and I would not drop any.

## 3. Safety and determinism: the holes

1. **A reader is a binary, and its hash depends on the compiler that built it.** It must be published as a file, not rebuilt by each user. CI should rebuild it with a pinned toolchain and compare the hash, or the blob is unreviewable. Whether the build reproduces is unverified.
2. **The interpreter uses `unsafe` in its executor.** So the sandbox rests on `wasmi` being correct. That is the real argument for the list of published hashes: without the list, a document could hand the kernel a hostile program. Keep the list at first; opening it later is easy.
3. **Not-a-number bit patterns are the one thing WebAssembly leaves open.** The interface should return integers only (font units), so no float crosses to the kernel. Whether `wasmi` canonicalises them is unverified.
4. **Limits must be part of the meaning.** Memory in pages is deterministic. A fuel count can change between interpreter versions, so set the limit far above any real font and make exceeding it a typed refusal.
5. **The module is checked at load**: no imports, the exact exports, no threads or SIMD extensions (relaxed SIMD is non-deterministic).
6. **The interface is ours forever.** It should carry a version, and take options (features, variable-font axes) from the start even if the host passes none, so that old readers stay runnable without adapters.

**The browser.** The viewer there is itself WebAssembly, running `wasmi`, running the reader. That works, since `wasmi` is a plain interpreter; expect a few times the 2 ms per string. Do not use the browser's own engine for readers: it would be a second way, with hole 3 open.

**A gain.** A shaped string is a function of three hashes (reader, font, string), so it can be cached by them (`[determinism]`: "a bit-key is a proof").

## 4. Ratified clauses

- **`[pure-model]`**: strengthened. Letters become a function of the document and what it pins, and no longer of our build.
- **`[determinism]`**: goes beyond its "same build and same inputs", for this one step. Say plainly that the walls built from the outlines are still the kernel's and can still change.
- **`[recipe]`**, the charter that anything Turing-complete stays out of evaluation: a reader is such a program. The charter's stated reason is interval and dual replay, and a reader touches no scalar: it maps bytes and a string to integers. The fuel limit makes it total, and the list keeps it from being user code. Worth one sentence to Ev, since it reads as a conflict.
- **`[assemblies.pins]`**: repeated, unless a reader is held by the same mechanism as question 5's shared values. I recommend that: one way to pin content.
- **Crate landscape**: adds `wasmi`. The font libraries become inputs to the readers, in a workspace of their own. `interval-transcendentals` is the precedent ("a separate workspace on purpose").
- **`[one-way]`**: kept only if it is done from the start.

## 5. Reading a named value from a pinned document

**I agree**; it is what I proposed last round for fonts.

- **Admit** values that live in no space and are fixed by the source document alone: `Length`, `Angle`, `Scalar`, `Count`, `Text`, `Font`. A thread row is then several lengths read by name, unless the thread designers need a record kind.
- **Refuse** bodies (they come through an instance), poses, spaces and selections (each belongs to a space or a body), and observed values, which only an assertion may read.
- **The read states its kind when written.** `[recipe.doors]` has the door judge the document without the source in hand; a mismatch found on resolving is that definition's typed error.
- **Open detail**: a read value whose source has a distribution. I would have it carry the distribution, since it is the same variable, but this needs deciding.
- **Shipped documents** resolve from a store built into the program. They meet the same question as readers: once shipped, keep them.
- **The reader beside it**: one more shipped, pinned thing, resolved the same way, named by the font.

## 6. What is left for Ev

1. May a part's letters be read by a small published program, named by the font and run in a sandbox, so that they never move until someone moves the font to a newer one?
2. May the kernel run only those readers whose hashes we have published, so that an older program refuses a newer reader?
3. May a document read a named value from another document that it pins, for values that belong to no space, with some such documents shipped in the program?
4. Is it acceptable that a lone part whose reader the program no longer has refuses by name, given that we intend to keep every reader?

Plain: the font names the reader; integers only across the interface; the limits; the CI rebuild check; where the subsetter runs.

**What would change my mind:** the reader build not reproducing under a pinned toolchain; the interface proving too narrow to stay fixed (vertical text, variable fonts); or `wasmi` in the browser being too slow for typing in the sketch editor.

I ran no builds and read the experiment's files only. Nothing here came from memory notes.