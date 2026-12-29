"""Each census site's marker: the class and reason written where it stands.

Read by every census gate in this directory that calls it
(`git grep -l site_markers.py scripts/gates`).

    site_markers.py NAME SITES LINES FILES

NAME is the marker's word, which the calling gate names. A marker is an
ordinary `//` comment line

    // NAME: CLASS — REASON

on the site's own line or above it in the same statement. The walk up
from a site passes comment-only lines and the lines of its own
statement, and stops at the first line that ends another one: a blank
line, a `fn` or an attribute, or code ending in `;`, `{` or `}`, or a
match arm ending in `,` (`measure_door_census.py`'s walk; a marker
trailing a line that ends a statement belongs to that statement). The
NEAREST marker the walk meets is the site's, so one marker covers every
site of its statement below it up to the next marker.

SITES holds one site per line, tab-separated: the file, the line its
statement record starts at, the word the site matched, the site's
ordinal among that word's matches in the record, the payload columns
the gate reads, and last the record's text. LINES is the code-line view
of the files the sites stand in (`FILE:LINE:CODE`, comments and
literals stripped); records of other files are passed over.
FILES lists the files read for markers.

Prints, per site, its file and payload columns, then `FILE:LINE` of the site, its
marker's CLASS (`-` for none) and its REASON. Then `STALE FILE:LINE: …`
for a marker no site's walk meets, and `MALFORMED FILE:LINE: …` for a
`// NAME:` comment that does not parse as `CLASS — REASON`.
"""
import re
import sys

name, sites_path, lines_path, files_path = sys.argv[1:5]
# A `//` after a backtick is a marker quoted in prose, not one.
marker_re = re.compile(r'(^|[^/`])//[ \t]+' + re.escape(name) + r':(.*)$')
grammar = re.compile(r'^[ \t]*(\S+)(?:[ \t]+—[ \t]*(.*?))?[ \t]*$')
stop = re.compile(r'^\s*($|(pub(\([^)]*\))?\s+)?((const|async|unsafe|extern\s+"[^"]*")\s+)*fn\s|#!?\[)')

with open(sites_path, encoding='utf-8') as fh:
    sites = [rec.rstrip('\n').split('\t') for rec in fh if rec.rstrip('\n')]

# The code lines of the files a site stands in: no walk asks for another's.
code = {col[0]: [] for col in sites}
with open(lines_path, encoding='utf-8') as fh:
    passed = '\n'  # the prefix of the records of the file being passed over
    for rec in fh:
        if rec.startswith(passed):
            continue
        parts = rec.rstrip('\n').split(':', 2)
        if parts[0] not in code:
            passed = parts[0] + ':'
        elif len(parts) == 3 and parts[1].isdigit():
            code[parts[0]].append((int(parts[1]), parts[2]))

texts, sources = {}, {}


def text_of(path):
    if path not in texts:
        with open(path, encoding='utf-8') as fh:
            texts[path] = fh.read()
    return texts[path]


def source(path):
    if path not in sources:
        sources[path] = text_of(path).split('\n')
    return sources[path]


def collapse(s):
    return ' '.join(s.split())


def site_line(path, start, word, ordinal, text):
    """The line holding the ORDINAL-th match of WORD in the record that
    starts at line START. A record can start mid-line (after a `{`, `}`
    or `;`), so the matches on START before the record's own text are
    not its own."""
    hit = re.compile(r'(?<![A-Za-z0-9_])' + re.escape(word) + r'(?![A-Za-z0-9_])')
    lines = [(ln, c) for ln, c in code.get(path, []) if ln >= start]
    if not lines:
        return start
    first = lines[0][1]
    head = collapse(text)
    cuts = [0] + [i + 1 for i, ch in enumerate(first) if ch in '{};']
    skip = None
    for cut in cuts:
        rest = collapse(first[cut:])
        if rest and (head.startswith(rest) or rest.startswith(head)):
            skip = len(hit.findall(first[:cut]))
            break
    # Nothing follows START's last cut but blanked text (a trailing
    # comment after a `}`): the record's text begins on a later line,
    # and every match on START is the statement before it.
    if skip is None:
        skip = len(hit.findall(first)) if not collapse(first[cuts[-1]:]) else 0
    seen = -skip
    for ln, c in lines:
        seen += len(hit.findall(c))
        if seen >= ordinal:
            return ln
    return start


def ends_a_statement(raw):
    c = raw.split('//', 1)[0].rstrip()
    return bool(c) and (c[-1] in ';{}' or (c[-1] == ',' and '=>' in c))


def marker_of(path, ln):
    lines = source(path)
    if marker_re.search(lines[ln - 1]):
        return ln
    k = ln - 2
    while k >= 0 and not stop.match(lines[k]) and not ends_a_statement(lines[k]):
        if marker_re.search(lines[k]):
            return k + 1
        k -= 1
    return None


def parse(path, ln):
    m = grammar.match(marker_re.search(source(path)[ln - 1]).group(2))
    return (m.group(1), m.group(2) or '') if m else None


used = set()
for col in sites:
    path, start, word, ordinal = col[0], int(col[1]), col[2], int(col[3])
    payload, text = col[4:-1], col[-1]
    ln = site_line(path, start, word, ordinal, text)
    at = marker_of(path, ln)
    cls, why = '-', ''
    if at is not None:
        used.add((path, at))
        parsed = parse(path, at)
        cls, why = parsed if parsed else ('<malformed>', '')
    print('\t'.join([path, *payload, f'{path}:{ln}', cls, why]))

with open(files_path, encoding='utf-8') as fh:
    files = [f for f in fh.read().split('\n') if f]
for path in files:
    if f'{name}:' not in text_of(path):
        continue
    for i, raw in enumerate(source(path), 1):
        if f'{name}:' not in raw or not marker_re.search(raw):
            continue
        if parse(path, i) is None:
            print(f'MALFORMED {path}:{i}: {raw.strip()}')
        if (path, i) not in used:
            print(f'STALE {path}:{i}: {raw.strip()}')
