import sys, os, collections
def load(d):
    out = collections.defaultdict(list)
    for fn in os.listdir(d):
        for line in open(os.path.join(d, fn), errors="replace"):
            parts = line.rstrip("\n").split("\t", 3)
            if len(parts) < 4: continue
            b, t, k, x = parts
            out[(b, t)].append((k, x))
    return out
head = load(sys.argv[1]); cnt = collections.Counter(); ex = collections.defaultdict(set)
for key, ev in sorted(head.items()):
    idx = [i for i,(k,_) in enumerate(ev) if k == "split-begin"] + [len(ev)]
    for a, b in zip(idx, idx[1:]):
        seg = ev[a:b]
        dropped = sum(1 for k,_ in seg if k == "copy-dropped")
        if not dropped: continue
        acc = [x for k,x in seg if k == "accounted"]
        if any(k == "slit-refused" for k,_ in seg): res = "slit-refused"
        elif not acc: res = "no-accounted"
        elif acc[0] == "ok": res = "ACCEPTED"
        elif "CellUnstated" in acc[0]: res = "CellUnstated"
        else: res = acc[0]
        cnt[res] += 1; ex[res].add(key[1])
print(dict(cnt))
for r, ks in ex.items():
    if r != "CellUnstated" or "-v" in sys.argv: print(r, len(ks), sorted(ks))
