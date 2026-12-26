"""Sample sketches from one raw SketchGraphs shard (Onshape JSON) to a compact JSONL.

usage: python3 -I extract_onshape.py SHARD.tar.zst OUT.jsonl [SEED]
Streams the archive (nothing is unpacked to disk, only json.loads is used) and
keeps at most 2 random non-empty sketches of each document file, with probability 1/4
for each file.  The seed is fixed (default 1) because it names the sample.
"""
import json, random, sys, tarfile, zstandard

KEEP = ('halfSpace', 'alignment', 'direction', 'clockwise', 'aligned', 'flipped')


def compact(s):
    es, cs = [], []
    for e in s['entities']:
        m = e['message']
        g = m.get('geometry') or {}
        es.append(dict(t=g.get('typeName', e['typeName']).replace('BTCurveGeometry', '').replace('BTMSketch', ''),
                       id=m['entityId'], s=m.get('startPointId', ''), e=m.get('endPointId', ''),
                       c=m.get('centerId', ''), i=m.get('internalIds', []), g=g.get('message'),
                       a=m.get('startParam'), b=m.get('endParam'), x=m.get('x'), y=m.get('y'),
                       k=m.get('isConstruction', False)))
    for c in s['constraints']:
        m = c['message']
        p = {}
        for q in m['parameters']:
            qm = q['message']
            n = qm.get('parameterId', '')
            if n.startswith('label'):
                continue
            if q['typeName'] == 'BTMParameterQueryList':
                p[n] = ['ext']
            elif 'expression' in qm:
                p[n] = qm['expression']
            else:
                p[n] = qm.get('value')
        cs.append(dict(t=m['constraintType'], p=p, h=[h if isinstance(h, (int, float)) else 0
                                                     for h in m['helpParameters']]))
    return dict(e=es, c=cs)


def main():
    rng = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    files = bad = allsk = empty = kept = 0
    with open(sys.argv[1], 'rb') as fh, open(sys.argv[2], 'w') as out:
        t = tarfile.open(fileobj=zstandard.ZstdDecompressor().stream_reader(fh), mode='r|')
        for m in t:
            if not m.isfile():
                continue
            files += 1
            if rng.random() > 0.25:
                continue
            b = t.extractfile(m).read()
            if not b.strip().startswith(b'['):
                bad += 1
                continue
            sk = json.loads(b)
            allsk += len(sk)
            full = [s for s in sk if s['entities']]
            empty += len(sk) - len(full)
            for s in rng.sample(full, min(2, len(full))):
                kept += 1
                out.write(json.dumps(compact(s)) + '\n')
    print(json.dumps(dict(files=files, unreadable=bad, sketches_in_read_files=allsk, empty=empty, kept=kept)))


main()
