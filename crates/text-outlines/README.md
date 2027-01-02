# text-outlines

One function, from a font's bytes and a string to the outlines of its
letters: `outlines(reader, font, text)`. The design is `docs/DESIGN.md`
`[variables.text]`: a string means what its font says it means, and goes
on meaning that. So the font library is part of what a document says. It
is a **reader**, one WebAssembly file named by the SHA-256 of its bytes,
and this crate carries the published ones and runs them.

- `readers/` holds the published readers, each with the licence notices of
  what is in it. One is added and none is ever changed or taken away.
- `font-readers/`, at the top of the repository, holds their sources, and
  `CALL.md` there defines what a reader is asked and what it answers.
- `fonts/` holds the font that ships with the program, whose letters are
  straight strokes (`STRAIGHT`), and the script that draws it. The script
  refuses a letter whose outlines cross or come near each other, since a
  word is drawn from outlines that do not meet.

## What a reader may do

Read what it is handed, and answer. It imports nothing, so it cannot reach
a file, a clock or another reader. Each string gets a fresh instance, so
no string can change what the next one gets. Only a file listed in
`src/readers.rs` runs, and nothing hands this crate a program of its own.

The interpreter is `wasmi`, with no SIMD and no threads, and with every
NaN one bit pattern. So an answer is the same on every machine.

There are caps on steps, on memory, on tables, on calls within calls and
on the length of an answer (`src/run.rs`, which holds what real fonts
took beside them). Reaching one is a refusal. A short string is stopped
after 2 to 12 seconds, and a longer one is given more steps for each of its
bytes. Steps are counted by the interpreter, so a later version of it
could stop a font at the very edge elsewhere. It could never change an
answer.

## What is refused

`Refusal` has a case for each, with the letters or the character that it
is about. Two are told apart on purpose: a fault of the *font* (it is
damaged, it lacks the character, it draws nothing for a letter) and a
fault of the *reader* (`Broken`: it departed from the call). Every answer
is held to the form that `CALL.md` gives it: the record, the numbers, the
closed contours, the letters that the glyphs cover and their order. What
only the font can tell, such as whether an outline is the right one, is
the reader's word.

A line has what the font says of each letter. A letter whose glyph in the
font's character map has no shape refuses (`LeavesNothing`). A letter that
the font's own rules take out, or leave blank, is what the font says, and
is no refusal. In a damaged font that can be a letter lost: `CALL.md` says
what a reader cannot see.

## What is kept

A reader's file is translated for the interpreter once in a process, which
took 45 ms (optimised) on the machine that this was written on. No answer is kept: a
short string took 1 to 3 ms there (and a line of Urdu in Noto Nastaliq
240 ms), and whoever asks again for the same one has a better place to
keep it.
