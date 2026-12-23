Ev asked two more things on the text PR (read its comments from 23:17 on: `gh api repos/evgunter/cad/issues/10202/comments --jq '.[].body'`). First: could the document pin the font library's version, and would that be fully safe? I said not alone, since a build holds one version. Then, verbatim:

> hm, this kind of suggests that the version should be independent of the kernel, so that we don't have to commit to bundling every version forever, and can instead let the user pick the version they want. is there a sane way to do that?

I proposed a *font reader*: the font library compiled to a WebAssembly file with no imports, run by the wasmi interpreter, named by its hash in the document. The experiment and its numbers are at https://github.com/evgunter/cad/tree/189f08165347aeb0331217af1c0f0171942b46fb/analysis/font-reader (also /tmp/claude-0/s/247852690265/scratchpad/fontwasm). My last comment on the PR has the proposal in full.

Look for holes, and say what final state you recommend. In a page:
1. Is this better than the alternatives, among them: the comparison of versions before each update (in the PR's body now), a fingerprint of the letters in the document, a reader carried in the part? Does it earn its cost, and from the start or only once an update moves a letter?
2. Where is a reader held, and what happens with a lone part, a shared font document, an older program meeting a newer reader, and a program that has dropped an old one? Does a font name its reader, or does the text, or the document?
3. Safety and determinism: a document that makes the kernel run a program, the list of hashes, limits on time and memory, floating point, the viewer in a browser (itself WebAssembly).
4. Does it break or repeat a ratified clause ([pure-model], [one-way], [determinism], [assemblies.pins], the crate landscape)?
5. PR 10202's first question is to be widened: a document may read a named value from another document that it pins, with fonts and rows of a thread table ("M6") as the first two kinds, and the program ships some such documents so that they always resolve. Both thread designers proposed this. Say whether you agree, what it should admit and refuse, and how the reader fits beside it.
6. The questions to Ev that are left, each as one plain sentence, and your confidence.

No builds beyond a throwaway one in your scratchpad if it settles something, no model names, one final hand-back.
