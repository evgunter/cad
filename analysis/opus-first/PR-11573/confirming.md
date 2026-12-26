## Verdict: APPROVE-WITH-FIXES' in o and 'serious faults are gone' in o: out=o
  elif isinstance(o,dict): [walk(v) for v in o.values()]
  elif isinstance(o,list): [walk(v) for v in o]
for l in open(sys.argv[1]):
  if 'serious faults are gone' in l: walk(json.loads(l))
i=out.index('## Verdict'); j=out.find('
