Corner readings, round 24 — report from B' in o and '— B' in o: t=o
elif isinstance(o,dict): [w(v) for v in o.values()]
elif isinstance(o,list): [w(v) for v in o]
for l in open(f):
if 'Corner readings, round 24' in l: w(json.loads(l))
m=re.search(r'Corner readings, round 24 — report from B.*?(?=\n?
