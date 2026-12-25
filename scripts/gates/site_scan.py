"""The scan the gates over a call or a shape share: every production file
a glob names, less its test-only modules, and each site in it as
`site_markers.py` reads one.

`without_test_mods(text)` is for a gate with a scan of its own. Both take
text `rust_strip.strip` has been over, so no bracket or attribute in it is
a literal's or a comment's.
"""
import glob
import os
import re

import rust_strip

CFG_TEST = r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*"
PATH_MOD = r'#\[path\s*=\s*"([^"]+)"\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+%s\s*;'
TEST_NAME = re.compile(r"(?:_rows|_fuzz)\.rs$|^test_support")


def without_test_mods(text):
    """The text with every `#[cfg(test)] mod NAME { .. }` blanked, its
    newlines kept, so a line keeps its number."""
    out, at = [], 0
    for m in re.finditer(CFG_TEST + r"\{", text):
        if m.start() < at:
            continue
        out.append(text[at:m.start()])
        end = rust_strip.matching(text, m.end() - 1) + 1
        out.append("\n" * text.count("\n", m.start(), end))
        at = end
    out.append(text[at:])
    return "".join(out)


def test_only(code, raw):
    """The files and the directories a `#[cfg(test)] mod NAME;` of `code`
    (each file's stripped text) mounts, at its `#[path]` where it has one,
    which `raw` (the same files as they stand) still spells."""
    files, dirs = set(), set()
    for path, text in code.items():
        d, stem = os.path.dirname(path), os.path.basename(path)[:-3]
        base = d if stem in ("lib", "mod", "main") else os.path.join(d, stem)
        for m in re.finditer(CFG_TEST + ";", text):
            if "[path" in m.group(0):
                at = re.search(PATH_MOD % m.group(1), raw[path])
                if at:
                    files.add(os.path.normpath(os.path.join(d, at.group(1))))
                continue
            files.add(os.path.join(base, m.group(1) + ".rs"))
            dirs.add(os.path.join(base, m.group(1)) + os.sep)
    return files, tuple(dirs)


def scan(out, sources, sites, exempt=lambda path, text: False):
    """Writes the three files `site_markers.py` reads, `out` (SITES, LINES
    and FILES), over the files the glob `sources` names, and prints how
    many sites they hold. `sites(text)` yields a file's own: the line, the
    word, its ordinal among that word's matches on the line, and any
    payload columns. A file `exempt(path, text)` holds is not read."""
    sites_path, lines_path, files_path = out
    code, raw = {}, {}
    for path in sorted(glob.glob(sources, recursive=True)):
        with open(path, encoding="utf-8") as fh:
            raw[path] = fh.read()
        code[path] = rust_strip.strip(raw[path], literal_newlines=True)
    test_files, test_dirs = test_only(code, raw)
    total, read = 0, []
    with open(sites_path, "w", encoding="utf-8") as listed, open(lines_path, "w", encoding="utf-8") as view:
        for path, whole in code.items():
            if (path in test_files or path.startswith(test_dirs)
                    or TEST_NAME.search(os.path.basename(path)) or exempt(path, whole)):
                continue
            read.append(path)
            text = without_test_mods(whole)
            rows = text.split("\n")
            before = total
            for line, word, ordinal, *payload in sites(text):
                listed.write("\t".join([path, str(line), word, str(ordinal), *payload,
                                        rows[line - 1].replace("\t", " ")]) + "\n")
                total += 1
            if total > before:
                view.write(rust_strip.records(path, rows))
    with open(files_path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(read) + "\n")
    print(total)
