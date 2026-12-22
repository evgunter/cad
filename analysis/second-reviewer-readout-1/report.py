"""results.json + rows.json + template.html -> report.html"""
import json
R=json.load(open('results.json')); rows=json.load(open('rows.json')); m=R['main']
fair=[r for r in rows if r['mode']=='concurrent' and r['counted']]
sq={'OF':[],'FF':[],'FO':[]}; L=[]
for r in fair:
    for v in r['reviews'][:2]:
        s=v['slot']; op='Opus' in v['model']; k='FF' if r['arm']=='FF' else ('OF' if op else 'FO')
        sq[k].append([r['pr'],r['pair']['uni_'+s.lower()+'_major']])
    for x in r['uni_majors']:
        who=next('Opus' if 'Opus' in v['model'] else 'Fable' for v in r['reviews'] if v['slot']==x['slot'])
        L.append(dict(pr=r['pr'],who=who,over='Fable' if (r['arm']=='FF' or who=='Opus') else 'Opus',kind=x['kind'],text=x['text']))
for k in sq: sq[k].sort(key=lambda x:(-x[1],x[0]))
L.sort(key=lambda x:({'OpusFable':0,'FableFable':1,'FableOpus':2}[x['who']+x['over']],x['pr']))
bars=[]
for key,lab in (('major','Serious findings (MAJOR)'),('major_shipped','MAJORs about what the shipped code does'),('minor','MINOR findings'),('demo','Findings of any grade proved by running something')):
    bars.append(dict(label=lab,rows=[dict(k=k,**{a:m[key][n][a]*10 for a in('mean','lo','hi')}) for k,n in(('OF','opus_adds_to_fable'),('FF','fable_adds_to_fable'),('FO','fable_adds_to_opus'))]))
open('report.html','w').write(open('template.html').read().replace('/*DATA*/null',json.dumps(dict(sq=sq,list=L,bars=bars)).replace('</','<\\/')))
