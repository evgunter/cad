from trip_base import *
from tool import half_block
doc=Doc(); b=PARTS['bore'][0](doc,2,1.4); A=doc.insert(Node.subtract(b,half_block(doc,b,(0,0),1,0,.3,.4,1))); 
t=doc.insert(Node.split(b,knife(doc,b,(0,0),1,0,.3,.4))); up=doc.insert(Node.union([doc.output(t,0)])); 
far=doc.insert(Node.split(b,knife(doc,b,(0,0),.9,0,.3,.4))); fu=doc.insert(Node.union([doc.output(far,1)])); ev=evaluate(doc)
for tag,n in(('minus a block, pinched',A),('the other half',up),('plane further in',fu)):
    try: B=ev.value(n).body(); s=ev.step_string(n); print(tag,'exported'); R=import_step(s); chk('back',R.body)
    except Exception as e: print('  REF',str(e)[:240])
# unions of the pinched half with things away from the touch
o=doc.output(t,1)
for tag,x,y,z,s in(('a block sunk in the far side',-2.2,0,0,.5),('a peg sunk in the bottom face, far corner',-1.6,-1.6,-.5,.2),('a block apart',-6,0,0,.5),('a stud under the far corner, resting',-1.6,-1.6,-1,.2)):
    u=doc.insert(Node.union([o,at(doc,box(doc,s,s,1),b,x=x,y=y,z=z)])); u2=doc.insert(Node.union([doc.output(far,1),at(doc,box(doc,s,s,1),b,x=x,y=y,z=z)])); e=evaluate(doc)
    r=[]
    for q in(u,u2):
        try: e.value(q).body(); r.append('builds')
        except Exception as x_: r.append('REF '+str(x_)[60:260])
    print(tag,'| touch:',r[0],'| plane further in:',r[1][:60],flush=True)
