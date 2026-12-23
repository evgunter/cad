Ev answered the text PR (evgunter/cad#10202), and the answer reopens the fork. Verbatim:

> 1. hmm, i see the logic here; it's a bit weird but i think it makes sense if the font-copying step is easy? hopefully there'd also be the *option* to have a shared font in the directory, assembly style (even if it's just a normal document in our format that has the font info in it) so that we don't need to have everything with text contain a copy of all the font data, which could conceivably make a a lot larger than we want. also, hm, how much copying of the font's logic would this require? i don't want it to require lots of code on our end to maintain
> 2. ah, i guess this implies that we would need to reimplement some amount of font logic... hm. i'd really like to be able to rely on the actual font if possible.
> 3. i'm not quite sure what the impact of this would be. would it mean that whenever you make a profile, there's a 'text' option, or something?

The PR's text is in the worktree /root/.local/share/cad-work/evtext (branch newverbs/ev-text), and its body on GitHub (`gh api repos/evgunter/cad/pulls/10202 --jq .body`). It is the design you both agreed on: a font is a carried table, laid out one glyph per character by our own rule.

These are questions and preferences, not a ruling, but they are weight that your last round did not have: use the font itself if possible, keep our own font code small, and let several documents share one font. Question 3 I am answering myself (yes, beside Circle and Rectangle). Weigh 1 and 2 afresh and say what final state you now recommend. Address:

(a) What a `Font` is, and what runs at a rebuild. Which readings of "rely on the actual font" are coherent, and which is best? What does each make true of a saved part when our font library is updated, and is that worse than any other update of our own code?
(b) How a font is shared between documents. Is "a document that holds the font" sayable with what the kernel has (`DocRef`, `[assemblies.pins]`), or what does it need? Both options, carried and shared, without breaking [one-way].
(c) How much code is ours to write and keep in each state, by item, estimated from the libraries' actual API (skrifa and harfrust are in the cargo registry or can be fetched from crates.io). Measure what you can: file sizes of common fonts whole and subset, table sizes, how often a shaper changed output between releases. Say what is measured and what is estimated. Throwaway scripts in your scratchpad only; the tree stays untouched.
(d) What becomes of the built-in line-and-arc lettering, and of what can be shipped before a sketch can hold a spline.
(e) What still needs Ev, each as one plain question, and what is plain.

Give your answer, a confidence, and what would change your mind. Aim for a page or two. No model names in the report. The other designer has the same message; you will see each other's answers next.
