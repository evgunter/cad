"""The Python gates' Rust lexer: where the comments and the string and
char literals of a Rust text are, and the two views built from that.

`spans(text)` yields `(kind, start, end)` for each comment (`line`,
`block`), string literal (`string`) and char literal (`char`), in order.
A `/* … */` comment nests to any depth; a string is `"…"` with `\\`
escapes or a raw `r#…"…"#…` without them, either one with its `b` or
`c` prefix; a quote that opens no char literal (a lifetime, a label) is
code. A prefix counts only where nothing identifier-shaped precedes it.
An unterminated comment or literal runs to the end of the text, which
`rustc` refuses.

`strip(text, literal_newlines)` drops each comment (a block comment
leaves the newlines it spanned), writes each string as `""` — followed
by the newlines it spanned when `literal_newlines` — and each char
literal as `' '`. `blank(text)` writes every character of every span
but a newline as a space, so an offset still names its line and column.
`matching(text, at)` is where the bracket opened at `at` closes, and
`records(path, rows)` a file's code lines as `site_markers.py` reads them.
`whole_word(name)` is a regex for a name that starts a word.

The scan takes one token a match: the code up to the next place a span
can open is stepped over together with that span, so no character is
looked at from Python.

`python3 rust_strip.py --selftest` checks both views against a table;
`scripts/run-gates.sh --selftest` runs it.
"""
import re
import sys

# One match steps over the code before a token and takes the token, whole
# where a pattern can hold it: a line comment (1), a string no prefix or
# `#` could make raw (3), a char literal (5). The rest are only opened: a
# block comment (2), any other quote (4), and a lone `'` or `/`, which is
# code.
_TOKEN = re.compile(
    r"""[^"'/]*+(?:"""
    r"""(//[^\n]*+)|(/\*)"""
    r"""|(?<![r#])("[^"\\]*+(?:\\(?s:.)[^"\\]*+)*+")|(")"""
    r"""|('(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^'\\\n])')"""
    r"""|['/]|\Z)"""
)
_COMMENT = re.compile(r"/\*|\*/")
_STRING_REST = re.compile(r'[^"\\]*+(?:\\(?s:.)[^"\\]*+)*+"')
_NOT_NEWLINE = re.compile(r"[^\n]+")


def _wordish(text, k):
    return k >= 0 and (text[k].isalnum() or text[k] == "_")


def _string_start(text, q, low):
    """`(start, hashes)` of the string whose quote is at `q`: where its
    prefix starts, not before `low`, and the `#`s of a raw one, None for
    one with escapes."""
    r = q - 1
    while r >= low and text[r] == "#":
        r -= 1
    if r >= low and text[r] == "r":
        k = r - 1 if r > low and text[r - 1] in "bc" else r
        if not _wordish(text, k - 1):
            return k, text[r + 1:q]
    k = q - 1
    if k >= low and text[k] in "bc" and not _wordish(text, k - 1):
        return k, None
    return q, None


def spans(text):
    i, n, token = 0, len(text), _TOKEN.match
    while i < n:
        m = token(text, i)
        which = m.lastindex
        if which is None:
            i = m.end()
            continue
        k, j = m.span(which)
        if which == 1:
            kind = "line"
        elif which == 5:
            kind = "char"
        elif which == 2:
            depth, kind = 1, "block"
            while depth:
                t = _COMMENT.search(text, j)
                if not t:
                    j = n
                    break
                depth += 1 if t.group() == "/*" else -1
                j = t.end()
        else:
            kind = "string"
            if which == 3 and text[k - 1:k] not in ("b", "c"):
                hashes = None
            else:
                low, q = i, k
                k, hashes = _string_start(text, q, low)
                if hashes is not None:
                    j = text.find('"' + hashes, q + 1)
                    j = n if j < 0 else j + 1 + len(hashes)
                elif which == 4:
                    t = _STRING_REST.match(text, q + 1)
                    j = t.end() if t else n
        yield kind, k, j
        i = j


def strip(text, literal_newlines):
    out, i = [], 0
    for kind, k, j in spans(text):
        out.append(text[i:k])
        if kind == "block":
            out.append("\n" * text.count("\n", k, j))
        elif kind == "string":
            out.append('""')
            if literal_newlines:
                out.append("\n" * text.count("\n", k, j))
        elif kind == "char":
            out.append("' '")
        i = j
    out.append(text[i:])
    return "".join(out)


def _spaces(m):
    return " " * (m.end() - m.start())


def blank(text):
    out, i = [], 0
    for kind, k, j in spans(text):
        out.append(text[i:k])
        if kind == "line" or text.find("\n", k, j) < 0:
            out.append(" " * (j - k))
        else:
            out.append(_NOT_NEWLINE.sub(_spaces, text[k:j]))
        i = j
    out.append(text[i:])
    return "".join(out)


def records(path, rows):
    """`path:line:code` for each of a file's `rows` that holds code: the
    LINES `site_markers.py` reads, which asks only for the files a site
    stands in."""
    return "".join(f"{path}:{n}:{row}\n" for n, row in enumerate(rows, 1) if row and not row.isspace())


def whole_word(name):
    """A regex for `name`, a word or a path, that starts a word. The name
    is found first and its start tested after (`fn(?<!\\wfn)` is `\\bfn`),
    so a search jumps from one to the next where a leading `\\b` stops at
    every character."""
    return name + r"(?<!\w" + name + ")"


_BRACKETS = {pair: re.compile(f"[{re.escape(pair)}]") for pair in ("{}", "()", "[]", "<>")}


def matching(text, at, open_ch="{", close_ch="}"):
    """Where the bracket opened at `at` closes, in text whose literals
    are gone; the text's last index where it never does."""
    depth = 0
    for m in _BRACKETS[open_ch + close_ch].finditer(text, at):
        if m.group() == open_ch:
            depth += 1
        else:
            depth -= 1
            if depth == 0:
                return m.start()
    return len(text) - 1


# (text, strip(text, False), strip(text, True) where it differs). Each
# blank(text) is checked to keep every offset and newline and to leave
# nothing strip would take out.
_ROWS = [
    ('let p = br"\\"; x.atan2(y); let q = "";', 'let p = ""; x.atan2(y); let q = "";', None),
    ('let p = cr#"a"b"#; f();', 'let p = ""; f();', None),
    ('let p = b"\\""; g();', 'let p = ""; g();', None),
    ('let p = c"x"; g();', 'let p = ""; g();', None),
    ('r#######"a"#######; h()', '""; h()', None),
    ('xbr"q" k', 'xbr"" k', None),
    ('_r"x" k', '_r"" k', None),
    ('a "b\nc" d', 'a "" d', 'a ""\n d'),
    ('/* a /* b */ c */ d', ' d', None),
    ('/*/ x */ y', ' y', None),
    ('/**/x', 'x', None),
    ('/* a\n b */ c', '\n c', None),
    ('x // c { \ny', 'x \ny', None),
    ("'\\'' x", "' ' x", None),
    ("'\\x41' '\\u{1F}' 'ab' 'a'", "' ' ' ' 'ab' 'a'", None),
    ("fn f<'a>(s: &'a str) {}", "fn f<'a>(s: &'a str) {}", None),
    ('"a\\', '""', None),
    ('"abc', '""', None),
    ('a/b', 'a/b', None),
    ('/* open', '', None),
]


def _selftest():
    bad = []
    for text, want, want_nl in _ROWS:
        for nl, w in ((False, want), (True, want if want_nl is None else want_nl)):
            got = strip(text, nl)
            if got != w:
                bad.append(f"strip({text!r}, {nl}) = {got!r}, wanted {w!r}")
        b = blank(text)
        if len(b) != len(text) or [i for i, c in enumerate(b) if c == "\n"] != [i for i, c in enumerate(text) if c == "\n"]:
            bad.append(f"blank({text!r}) = {b!r} moved a character or a newline")
        elif list(spans(b)):
            bad.append(f"blank({text!r}) = {b!r} left a span behind")
    nested = "x { a { b } c { d } } y } z ( ( ) )"
    for at, pair, w in ((2, "{}", 20), (6, "{}", 10), (28, "()", 34), (30, "()", 32), (0, "[]", len(nested) - 1), (24, "{}", len(nested) - 1)):
        got = matching(nested, at, *pair)
        if got != w:
            bad.append(f"matching({nested!r}, {at}, {pair}) = {got}, wanted {w}")
    for line in bad:
        print(line, file=sys.stderr)
    if bad:
        sys.exit(1)
    print(f"rust_strip selftest OK: {len(_ROWS)} rows, both views, and the bracket walk")


if __name__ == "__main__":
    if sys.argv[1:] != ["--selftest"]:
        sys.exit("usage: rust_strip.py --selftest")
    _selftest()
