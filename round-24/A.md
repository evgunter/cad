A — corner readings, round 24 (82e2c7c80f)' in l:
    def w(o):
        global t
        if isinstance(o,str):
            if 'A — corner readings, round 24 (82e2c7c80f)' in o and '4. What would falsify' in o: t=o
        elif isinstance(o,dict): [w(v) for v in o.values()]
        elif isinstance(o,list): [w(v) for v in o]
    w(json.loads(l))
m=re.search(r'A — corner readings, round 24 \(82e2c7c80f\).*?(?=\n?
