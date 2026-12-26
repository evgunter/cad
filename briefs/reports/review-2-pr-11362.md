# Second review of PR 11362 at 60db10ae3f1' in o and 'Silent: main' in o: yield o
  elif isinstance(o,dict):
      for v in o.values(): yield from walk(v)
  elif isinstance(o,list):
      for v in o: yield from walk(v)
for l in open(p):
  if 'Second review of PR 11362 at 60db10ae3f1' in l:
      for s in walk(json.loads(l)): best=s
s=best[best.index('# Second review of PR 11362'):]
s=s[:s.index('
