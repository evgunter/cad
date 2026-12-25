"""The verdicts of `any-climb-pins.sh`: reads `site_markers.py any-climb`'s
report on stdin and prints one problem per line (nothing when every
ladder is marked and every marker names something).

A site's marker is `// any-climb: CLASS — REF ...`: `pin` names a
`#[test]`/`#[rstest]` fn under `crates/`, `row` a `work/**/REF.md`, and
`proof` a slug with its reason. Run from the repository root."""
import glob
import os
import re
import sys

FN = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:async\s+)?fn\s+([A-Za-z_0-9]+)")
# A pin names a test: a fn under a `#[test]` or `#[rstest]` attribute,
# with any other attributes and doc comments between them.
TEST_ATTR = re.compile(r"#\[(?:test|rstest)\b")
SKIP = re.compile(r"^\s*(?:#\[|///|//)")


def tests():
    out = set()
    for p in glob.glob("crates/**/*.rs", recursive=True):
        with open(p, errors="replace") as fh:
            text = fh.read()
        for attr in TEST_ATTR.finditer(text):
            if text[text.rfind("\n", 0, attr.start()) + 1 : attr.start()].strip():
                continue
            at = text.find("\n", attr.end())
            while at != -1:
                end = text.find("\n", at + 1)
                line = text[at + 1 : end if end != -1 else len(text)]
                m = FN.match(line)
                if m:
                    out.add(m.group(1))
                if m or (line.strip() and not SKIP.match(line)):
                    break
                at = end
    return out


def main():
    rows = {os.path.basename(p)[:-3] for p in glob.glob("work/**/*.md", recursive=True)}
    known = None
    problems = []
    for rec in sys.stdin:
        rec = rec.rstrip("\n")
        if rec.startswith("STALE "):
            problems.append(f"{rec[6:]}: a marker no Any ladder's walk reaches")
            continue
        if rec.startswith("MALFORMED "):
            problems.append(f"{rec[10:]}: not // any-climb: CLASS — REF")
            continue
        col = rec.split("\t")
        if len(col) < 4:
            continue
        at, cls, why = col[1], col[2], col[3]
        ref = (why.split() or [""])[0].rstrip(":;,.")
        if cls == "-":
            problems.append(f"{at}: an Any ladder with no marker")
        elif cls == "pin":
            if known is None:
                known = tests()
            if ref not in known:
                problems.append(f"{at}: pin `{ref}` names no #[test] or #[rstest] fn under crates/")
        elif cls == "row":
            if ref not in rows:
                problems.append(f"{at}: row `{ref}` names no work/**/{ref}.md")
        elif cls == "proof":
            if not ref:
                problems.append(f"{at}: a proof with no slug or reason")
        else:
            problems.append(f"{at}: class `{cls}` (pin, row or proof)")
    print("\n".join(problems))


if __name__ == "__main__":
    main()
