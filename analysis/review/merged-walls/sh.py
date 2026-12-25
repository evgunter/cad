import json,sys,collections
d=json.load(open(sys.argv[1])); g=collections.defaultdict(lambda:collections.defaultdict(list))
for k,v in d.items():
    q,_,o=k.partition('@'); 
    key=('ERR',v['ERR'][-150:]) if 'ERR' in v else ('empty',) if 'empty' in v else (tuple(v['fev']),v['nh'],round(float(v['v']),6),v['ok'] is True and v['wt'],sum(v['ties']))
    g[q][key].append(o)
for q,s in g.items():
    if len(s)>1 or any(k[0]=='ERR' or (len(k)>3 and not k[3]) for k in s): print(q,{str(k):v[:7] for k,v in s.items()})
print(len(d),len(g))
