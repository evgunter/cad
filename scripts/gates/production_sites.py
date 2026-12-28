"""Where production code under a `src` names a word: `test_utils::source::
production_sites`, made over `rust_strip`'s views for the Python gates.

    production_sites.sites(src, words) -> [(rel, line, word, column)]

Each whole-word occurrence of a word in code (comments and literals
blanked), outside a file a test-only `mod NAME;` mounts (with everything
under it, at its `#[path]` where it carries one) and outside an item
under a test-only `#[cfg(..)]`: `test`, an `all(..)` with a test-only
part, an `any(..)` of nothing else, or `feature = "test-support"` / a
feature ending `-testing`. The item is the attribute through the end of
the item it heads: a body's closing brace, or a declaration's `;`.
`rel` is relative to `src`; a word may hold punctuation
(`SessionOp::Select`, `status.badge`), and is whole where no identifier
character stands on either side of it.
"""
import functools
import glob
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rust_strip

# One text is read under several word lists, so each view of it is kept.
kept = functools.lru_cache(maxsize=None)
blank = kept(rust_strip.blank)

ITEM_KEYWORDS = {"fn", "impl", "mod", "struct", "enum", "union", "trait", "type", "const",
                 "static", "use", "extern", "unsafe", "async", "let", "macro_rules"}


def identish(c):
    return c.isalnum() or c == "_"


def word_at(s, at, word):
    before = at == 0 or not identish(s[at - 1]) or not identish(word[0])
    end = at + len(word)
    after = end >= len(s) or not identish(s[end]) or not identish(word[-1])
    return before and after


BRACKET = re.compile(r"[()\[\]{}]")


def balanced_end(s, open_):
    depth = 0
    for m in BRACKET.finditer(s, open_):
        if m.group() in "([{":
            depth += 1
        else:
            depth -= 1
            if depth < 0:
                return None
            if depth == 0:
                return m.start()
    return None


def skip_ws(s, i):
    while i < len(s) and s[i].isspace():
        i += 1
    return i


def top_level_split(args):
    out, depth, start = [], 0, 0
    for i, c in enumerate(args):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and depth == 0:
            out.append(args[start:i])
            start = i + 1
    out.append(args[start:])
    return out


def test_only_cfg(pred):
    pred = pred.strip()
    if pred == "test":
        return True
    m = re.match(r"(all|any)\s*\((.*)\)$", pred, re.S)
    if m:
        parts = [p for p in top_level_split(m.group(2)) if p.strip()]
        if m.group(1) == "all":
            return any(test_only_cfg(p) for p in parts)
        return bool(parts) and all(test_only_cfg(p) for p in parts)
    m = re.match(r'feature\s*=\s*"([^"\\]*)"$', pred)
    return bool(m) and (m.group(1) == "test-support" or m.group(1).endswith("-testing"))


def item_end(s, frm):
    paren = bracket = 0
    for i in range(frm, len(s)):
        c = s[i]
        if c == "(":
            paren += 1
        elif c == ")":
            paren = max(paren - 1, 0)
        elif c == "[":
            bracket += 1
        elif c == "]":
            bracket = max(bracket - 1, 0)
        elif c == ";" and paren == 0 and bracket == 0:
            return i + 1
        elif c == "{" and paren == 0 and bracket == 0:
            end = balanced_end(s, i)
            return None if end is None else end + 1
    return None


def attributed_extent(bare, at):
    head = at
    while bare.startswith("#[", head):
        close = balanced_end(bare, head + 1)
        if close is None:
            return None
        head = skip_ws(bare, close + 1)
    word = head
    if bare.startswith("pub", word) and word_at(bare, word, "pub"):
        word = skip_ws(bare, word + 3)
        if bare.startswith("(", word):
            close = balanced_end(bare, word)
            if close is None:
                return None
            word = skip_ws(bare, close + 1)
    m = re.compile(r"[A-Za-z_][A-Za-z0-9_]*").match(bare, word)
    if m and m.group(0) in ITEM_KEYWORDS:
        end = item_end(bare, head)
        return None if end is None else (at, end, head)
    # An expression or statement: to the `;` or `,` at its own depth, or
    # its enclosing close.
    depth = 0
    for i in range(head, len(bare)):
        c = bare[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            if depth == 0:
                return (at, i, head)
            depth -= 1
            if depth == 0 and c == "}":
                nxt = skip_ws(bare, i + 1)
                if nxt >= len(bare) or bare[nxt] != ".":
                    return (at, i + 1, head)
        elif c in ";," and depth == 0:
            return (at, i + 1, head)
    return None


@kept
def literal_view(text):
    """Comments blanked, literals kept: where a `#[path = ".."]` and a
    feature name are read."""
    out, i = [], 0
    for kind, a, b in rust_strip.spans(text):
        if kind in ("line", "block"):
            out += [text[i:a], re.sub(r"[^\n]", " ", text[a:b])]
            i = b
    return "".join(out) + text[i:]


@kept
def test_only_extents(text):
    bare = blank(text)
    code = literal_view(text)
    out = []
    at = 0
    while True:
        start = bare.find("#[cfg(", at)
        if start == -1:
            return out
        at = start + 6
        open_ = start + 5
        close = balanced_end(bare, open_)
        if close is None:
            continue
        if test_only_cfg(code[open_ + 1:close]):
            ext = attributed_extent(bare, start)
            if ext:
                out.append(ext)


def test_mounted(files):
    out = []
    for rel, text in files:
        bare = blank(text)
        code = literal_view(text)
        d, _, f = rel.rpartition("/")
        stem = f[:-3]
        base = d if stem in ("lib", "main", "mod") else (f"{d}/{stem}" if d else stem)
        for start, end, _head in test_only_extents(text):
            path = None
            item = start
            while bare.startswith("#[", item) and item < end:
                close = balanced_end(bare, item + 1)
                if close is None:
                    break
                m = re.match(r'#\[\s*path\s*=\s*"([^"]*)"\s*\]$', code[item:close + 1])
                if m:
                    path = m.group(1)
                item = skip_ws(bare, close + 1)
            decl = bare[item:end].strip()
            decl = re.sub(r"^pub(\s*\([^)]*\))?\s+", "", decl)
            m = re.match(r"mod\s+([A-Za-z0-9_]+)\s*;$", decl)
            if m:
                if path:
                    out.append(os.path.normpath(os.path.join(d, path)).removesuffix(".rs"))
                else:
                    out.append(f"{base}/{m.group(1)}" if base else m.group(1))
    return out


def under_module(rel, module):
    path = rel[:-3] if rel.endswith(".rs") else rel
    return path == module or path.startswith(module + "/")


def sites(src, words):
    files = []
    for path in sorted(glob.glob(os.path.join(src, "**/*.rs"), recursive=True)):
        files.append((os.path.relpath(path, src), open(path, encoding="utf-8").read()))
    mounted = test_mounted(files)
    out = []
    for rel, text in files:
        if not any(w in text for w in words) or any(under_module(rel, m) for m in mounted):
            continue
        seen = blank(text)
        extents = test_only_extents(text)
        for w in words:
            at = seen.find(w)
            while at != -1:
                if word_at(seen, at, w) and not any(a <= at < b for a, b, _ in extents):
                    line = text.count("\n", 0, at) + 1
                    col = at - (text.rfind("\n", 0, at) + 1)
                    out.append((rel, line, w, col))
                at = seen.find(w, at + 1)
    return out


if __name__ == "__main__":
    for rel, line, w, _ in sites(sys.argv[1], sys.argv[2:]):
        print(f"{rel}:{line}\t{w}")
