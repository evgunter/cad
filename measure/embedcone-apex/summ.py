import re, sys
# Condense a cleaned probe log: per test, Embedded-ask counts, and each
# refusal with its trace (curved zeros and Along payloads collapsed).
def collapse(s, key):
    out, i = [], 0
    while True:
        j = s.find(key, i)
        if j < 0:
            out.append(s[i:]); break
        out.append(s[i:j] + key.rstrip('({') + '(..)')
        k, depth = j + len(key) - 1, 0
        while k < len(s):
            if s[k] in '({[': depth += 1
            elif s[k] in ')}]':
                depth -= 1
                if depth == 0: break
            k += 1
        i = k + 1
    return ''.join(out)
def tidy(s):
    for key in ['Curved {', 'Along {', 'Psi::', 'Carrier(', 'Plane {', 'Graph(']:
        s = collapse(s, key) if key.endswith(('{', '(')) else s
    s = re.sub(r'Interval\(DInterval \{ lo: ([^,]+), hi: ([^,]+), dec: \w+ \}\)', r'[\1,\2]', s)
    return s
emb = 0
for line in open(sys.argv[1], errors='replace'):
    line = line.rstrip('\n')
    if 'TMPGATE' in line and 'verdict=Embedded' in line:
        emb += 1; continue
    if re.match(r'^\s*(START|TMPGATE|TMPREFUSE|  PRES|  ZL|  PLANES|ROW1|SHAPE|\s*(PASS|FAIL) \[)', line) or 'panicked' in line:
        if emb:
            print(f'   [{emb} Embedded asks]'); emb = 0
        line = re.sub(r'receipt=CellReceipt \{ candidates: (\d+), discharged: (\d+), violated: \d+, within: \d+, refused: (\d+), splits: (\d+).*', r'd/r/s=\2/\3/\4', line)
        print(tidy(line)[:int(sys.argv[2]) if len(sys.argv) > 2 else 700])
if emb: print(f'   [{emb} Embedded asks]')
