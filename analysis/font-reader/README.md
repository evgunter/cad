# A font library as a versioned WebAssembly file

`old` is harfrust 0.12.0 with skrifa 0.44.0, `new` is harfrust 0.16.2
with skrifa 0.50.0. Each exports one function from a font's bytes and a
string to glyphs, places and outlines, and imports nothing. `host` runs
both in the `wasmi` 2 interpreter and compares with the native build.

2026-12-23, 108 font files on one machine, 14 strings each (1,512):
interpreted equals native, bit for bit, on all of them for both versions.
A file is 1.5 / 1.7 MB (0.41 / 0.52 MB with gzip). Loading one takes
13.5 ms; a string takes 1.7 ms interpreted and 0.13 ms native. The two
versions differ on 4 strings, one Arabic word in four files of the
Unifont family. One x86-64 machine only.
