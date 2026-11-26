import re,subprocess,sys,collections
C='/Users/toshok/src/domainos-archeology/sr10.2-install/install/ri.apollo.os.v.10.2/com/'
ranges={}
for l in open('tests/regalloc/com_statics/com-07aa269-ranges.txt'):
    m=re.match(r'(\S+) (\S+)\s+.*binary (0x[0-9A-F]+) at (0x[0-9A-F]+)',l)
    if m: ranges[(m.group(1),m.group(2))]=(int(m.group(4),16),int(m.group(3),16))
dis={}
def body(p,sym):
    if p not in dis:
        dis[p]=subprocess.run(['sh','tests/regalloc/com_statics/cdis.sh',C+p],capture_output=True,text=True).stdout.splitlines()
    a,n=ranges[(p,sym)]
    out=[]
    for l in dis[p]:
        t=l.split(':',1)
        try: x=int(t[0].strip(),16)
        except: continue
        if a<=x<a+n: out.append(t[1])
    return out
rows=[]
for l in open('tests/regalloc/com_statics/features-07aa269.txt'):
    p=l.split()[0]; f=dict(kv.split('=') for kv in l.split()[3:]); sym=l.split()[2]
    if (p,sym) not in ranges: continue
    h=int(f['home']); ins=body(p,sym)
    direct=[]; addr=0
    for i in ins:
        if re.search(r'%%a5@\(%d\)'%h,i) or (h==0 and re.search(r'%a5@(?![(\-])',i)):
            if re.search(r'\b(pea|lea)\b',i): addr+=1
            else: direct.append(i.split('\t')[-1].strip())
    regonly=all(re.match(r'move[bwl] %d\d,%a5@|move[bwl] %a5@\(\d+\),%d\d$|move[bwl] %a5@,%d\d$|move[bwl] %d\d,%a5@$',d) for d in direct)
    img = 'reg' if (direct and regonly) or (not direct and addr==0) else ('mem' if direct else 'addr')
    rows.append((p,sym,h,img,f,direct[:3]))
agree=collections.Counter()
for p,sym,h,img,f,d in rows:
    dh = 'reg' if f['held']=='1' or f['idx']=='1' else 'mem'
    agree[(img,dh)]+=1
    if (img=='reg')!=(dh=='reg') and img!='addr':
        print(p,h,'img',img,'dpc',dh,{k:f[k] for k in ('w','loads','pushed','stores','konst','callst','inloop','byaddr')},d)
print(agree)
print('---')
import itertools
def feat(f):
    L,S,I=int(f['loads']),int(f['stores']),int(f['inloop'])
    return L,S,I
tab=collections.defaultdict(list)
for p,sym,h,img,f,d in rows:
    if int(f['loads'])==0 or f['idx']=='1': continue
    if img=='addr': continue
    L,S,I=feat(f)
    tab[img].append((L+S, I, L, S, int(f['konst']), int(f['callst']), int(f['byaddr']), p, h))
for k in tab:
    print(k, sorted(tab[k])[:60])
