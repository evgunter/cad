// Judges `ARC` lines of `review_b5.rs` by the exact distance of a point from an
// ellipse, in __float128. g++ -O2 -o judge judge.cpp -lquadmath
#include <quadmath.h>
#include <cstdio>
#include <cstring>
#include <cstdlib>
#include <cstdint>
#include <iostream>
#include <sstream>
#include <map>
#include <string>
#include <vector>
#include <algorithm>
#include <cmath>
typedef long double Q;
using namespace std;
struct C { Q o[3], u[3], v[3], a, b; };
static double num(const string&s){uint64_t b=strtoull(s.c_str(),0,16);double d;memcpy(&d,&b,8);return d;}
static Q dot(const Q*x,const Q*y){return x[0]*y[0]+x[1]*y[1]+x[2]*y[2];}
// Exact distance: the foot's one monotone equation, by bisection then to the last bit.
static Q dist(const C&c, const Q*p){
  Q w[3]={p[0]-c.o[0],p[1]-c.o[1],p[2]-c.o[2]};
  Q x=fabsl(dot(w,c.u))/sqrtl(dot(c.u,c.u)), y=fabsl(dot(w,c.v))/sqrtl(dot(c.v,c.v));
  Q a=c.a,b=c.b; if(a<b){swap(a,b);swap(x,y);}
  if(a==b) return fabsl(sqrtl(x*x+y*y)-a);
  if(y==0){ Q q=a*x/(a*a-b*b); if(q<1){Q dx=a*q-x,dy=b*sqrtl(1-q*q);return sqrtl(dx*dx+dy*dy);} return fabsl(x-a);}
  if(x==0) return fabsl(y-b);
  Q r=(a/b)*(a/b), z0=x/a,z1=y/b;
  Q lo=z1-1, hi=sqrtl(r*z0*r*z0+z1*z1)-1;
  auto f=[&](Q s){Q m=r*z0/(s+r),n=z1/(s+1);return m*m+n*n-1;};
  for(int i=0;i<90;i++){Q s=(lo+hi)/2; if(s==lo||s==hi)break; if(f(s)>0)lo=s;else hi=s; if(hi-lo< 1e-19L*(fabsl(s)+1e-12L)) break;}
  Q s=(lo+hi)/2; Q dx=x*s/(s+r), dy=y*s/(s+1); return sqrtl(dx*dx+dy*dy);
}
// Whether p is outside c.
static bool outer(const C&c,const Q*p){Q w[3]={p[0]-c.o[0],p[1]-c.o[1],p[2]-c.o[2]};Q x=dot(w,c.u)/sqrtl(dot(c.u,c.u))/c.a,y=dot(w,c.v)/sqrtl(dot(c.v,c.v))/c.b;return x*x+y*y>1;}
static void at(const C&c,Q t,Q*p){Q s,k;sincosl(t,&s,&k);for(int i=0;i<3;i++)p[i]=c.o[i]+c.u[i]*(c.a*k)+c.v[i]*(c.b*s);}
int main(int n,char**v){
  int show=n>1?atoi(v[1]):3;
  map<string,map<string,int>> tally; map<string,double> worst,late; map<string,int> shown;
  string line; const Q TAU=2*3.14159265358979323846264338327950288L;
  while(getline(cin,line)){
    if(line.compare(0,4,"ARC ")) continue;
    istringstream in(line); string w,tag; double eps; int swp,k; in>>w>>tag>>eps>>swp>>k;
    C c[2]; auto rd=[&](){string s;in>>s;return (Q)num(s);};
    for(int i=0;i<2;i++){for(auto&x:c[i].o)x=rd();for(auto&x:c[i].u)x=rd();for(auto&x:c[i].v)x=rd();c[i].a=rd();c[i].b=rd();}
    Q lo=rd(),t=rd(),hi=rd(); int m; in>>m; vector<Q> others; for(int i=0;i<m;i++)others.push_back(rd());
    char fam[60]; {string f=tag.substr(0,tag.find('#')); snprintf(fam,60,"%s @%.0e",f.c_str(),eps);}
    auto&T=tally[fam]; T["arcs"]++;
    auto turn=[&](Q x){x=fmodl(x,TAU);if(x<0)x+=TAU;return x;};
    Q clear=20*(Q)eps; if(tag[0]=='x') {eps=eps*10/atof(tag.c_str()+1);} auto off=[&](Q th){Q p[3];at(c[0],th,p);return dist(c[1],p);};
    Q big=max(c[0].a,max(c[0].b,max(c[1].a,c[1].b)));
    Q org=sqrtl(dot(c[0].o,c[0].o)); Q ulp=4e-16L*(big+org);
    auto bad=[&](const string&why,double val){T[why]++; string key=string(fam)+why; if(shown[key]++<show) printf("%s: %s %.4g | own %.4g x %.4g other %.4g x %.4g (of eps) swap %d k %d at %.6f arc -%.4g +%.4g others %d\n",why.c_str(),tag.c_str(),val,(double)(c[0].a/eps),(double)(c[0].b/eps),(double)(c[1].a/eps),(double)(c[1].b/eps),swp,k,(double)t,(double)(t-lo),(double)(hi-t),m);};
    if(!(lo<t&&t<hi)) bad("EMPTY",(double)(hi-lo));
    if(hi-lo>TAU*(1+1e-14L)) bad("OVER-A-TURN",(double)((hi-lo)-TAU));
    for(int d=0;d<2;d++){
      Q way=d?1:-1, reach=d?hi-t:t-lo, run=TAU;
      for(Q o:others) run=min(run,d?turn(o-t):turn(t-o));
      if(reach>run+1e-9L) {bad("PAST-A-MEETING",(double)(reach/run)); continue;}
      Q here=off(d?hi:lo);
      { size_t q=tag.find('~'); if(q!=string::npos){ Q p[3]; at(c[0],d?hi:lo,p); if(outer(c[1],p)!=(tag[q+1]=='O')) bad("WRONG-SIDE",(double)(here/eps)); } }
      // the first true place, on a fine grid of both spacings, and the greatest
      Q first=-1,most=0; const int N=260;
      vector<Q> g; Q small=clear/max(c[0].a,c[0].b)/4; if(small>run)small=run/4;
      for(int i=0;i<=N;i++){g.push_back(run*i/N); g.push_back(small*powl(run/small,(Q)i/N));}
      sort(g.begin(),g.end()); Q prev=0; 
      for(Q x:g){ if(x>run)break; Q y=off(t+way*x); most=max(most,y); if(first<0&&y>=clear){Q s=prev,f=x;for(int i=0;i<40;i++){Q h=(s+f)/2;if(off(t+way*h)>=clear)f=h;else s=h;}first=f;} prev=x;}
      T[here>=clear-ulp-1e-6L*clear?"end clear":"end not clear"]++;
      { // out of the band and back into it before the end
        bool out=false; Q back=-1; for(Q x:g){ if(x>=reach) break; Q y=off(t+way*x); if(y>1.001L*clear/2) out=true; else if(out&&y<0.999L*clear/2){back=y;break;} }
        if(back>=0) bad(back<eps?"RETURN-TO-ZERO":"RETURN-TO-BAND",(double)(back/eps)); }
      Q want=min(clear,most);
      if(here<0.99L*want-ulp) bad(here<eps?"SHORT-IN-ZERO":here<10*(Q)eps?"SHORT-IN-BAND":"SHORT",(double)(here/want));
      if(first>=0){ double r=(double)(reach/first); late[fam]=max(late[fam],r);
        T["reachable"]++;
        if(here>1.05L*clear) bad("END-FAR-OFF",(double)(here/clear));
        if(r>1.05){ // what lies between the first clear place and the end
          Q dip=clear; for(int i=0;i<=200;i++) dip=min(dip,off(t+way*(first+(reach-first)*i/200)));
          bad(dip<eps?"LATE-OVER-ZERO":dip<10*(Q)eps?"LATE-OVER-BAND":dip<clear*(1-1e-6L)?"LATE-OVER-A-DIP":"LATE",r);}
      }
    }
  }
  for(auto&f:tally){printf("%s:",f.first.c_str());for(auto&x:f.second)printf(" %s %d;",x.first.c_str(),x.second);printf(" longest %.3f of the first\n",late[f.first]);}
}
