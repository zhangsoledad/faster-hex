import os,sys,shutil,subprocess as sp,statistics as stats,random,platform,json
from pathlib import Path
from collections import defaultdict
P=Path(__file__).resolve().parent
R=P.parent
src=R/'base'
here=R/'stage'
e=os.environ.copy()
e['RUSTUP_TOOLCHAIN']='1.95.0'
e['CARGO_TERM_COLOR']='never'
if hasattr(os,'sched_getaffinity'):
    os.sched_setaffinity(0,{min(os.sched_getaffinity(0))})
    print('CPU',next(x for x in Path('/proc/cpuinfo').read_text().splitlines() if x.startswith('model name')),os.sched_getaffinity(0),flush=True)
else:print(platform.machine(),flush=True)
profile,scenario,n,*variants=sys.argv[1:]
n=int(n)
usejson=scenario in ('serde','full','json','plainjson')
std=not scenario.startswith('alloc')
cases='v1 v4 v8 v16 v20 v31 v32 v33 v64 v65 v127 v128 v129 v256 v512 v1024 v1025 v4096 v65536 f32 t32 f128 t128 f512 t512 t1024 t4096'.split()
if scenario in ('full','check','alloc-full','json'):
    cases+=' v0 v2 v7 v15 v17 v39 v40 v63 v80 v96 v192 v255 v257 v511 v513 v1023 v2048 v8192 f20 m32 t64 m128 f1024 f4096 m4096 f65536 t65536 l32 l128 l512 l1025 l4096 n32 n512 n4096 p32 p512 p4096 d32 d512 a32'.split()
if scenario=='serde':cases='v20 v32 v64 v128 v256 v512 v1024 v4096 v65536'.split()
if scenario=='plainjson':cases=[]
if usejson:cases+=' b32 c32 j20 j32 j64 j128 j256 j512 j1024 j1025 j4096 j65536 e32 e128 e512 e4096'.split()
if scenario=='even':cases=['d'+str(k) for k in (0,2,4,6,8,10,12,14,16,18,20,28,32,34,40,48,62,64,66,128,256,1024)]
if scenario=='odd':cases=['d'+str(k) for k in (1,3,5,7,9,11,13,15,17,19,23,31,33,39,41,63,65,127,255,1023)]
if scenario=='prefix':cases=['d'+str(k) for k in (1,4,5,6,7,8,9,11,12,13,15,16,17,20,31,32,33,39,40,41,63,64)]
if scenario=='solo':cases='v20 v32 v64 v128 v512 v4096 v65536 k20 k32 k64'.split()
if 'CASES' in e:cases=e['CASES'].split()
pref=scenario in ('even','odd','prefix')
root=here/(scenario if scenario in ('reuse','within') else 'plainjson' if scenario=='plainjson' else 'solo' if scenario=='solo' else 'prefix' if pref else 'json' if usejson else 'std' if std else 'alloc')
app=root/'app'
lib=root/'codec'
app.mkdir(parents=True,exist_ok=True)
if not lib.exists():shutil.copytree(src,lib,ignore=shutil.ignore_patterns('.git','target','Cargo.lock'))
if not (app/'main.rs').exists() or (P/'main.rs').read_bytes()!=(app/'main.rs').read_bytes():shutil.copyfile(P/'main.rs',app/'main.rs')
manifest='''
[package]
name="hexprobe"
version="0.0.0"
edition="2021"
publish=false
[dependencies]
faster-hex={path="../codec",default-features=false,features=["MODE"]}
[[bin]]
name="hexprobe"
path="main.rs"
[profile.thin]
inherits="release"
lto="thin"
'''.replace('MODE','std' if std else 'alloc')
if usejson:manifest+='''[dependencies.serde]
version="=1.0.230"
features=["derive"]
[dependencies.serde_json]
version="=1.0.157"
[features]
default=["json"]
json=["faster-hex/serde"]
'''
else:manifest+='[features]\njson=[]\n'
(app/'Cargo.toml').write_text(manifest)
def build(tag):
    for file in ['src/lib.rs','src/tests/guarded.rs','src/decode.rs','src/serde.rs','src/decode/append.rs']:
        p=lib/file
        if p.read_bytes()!=(src/file).read_bytes():shutil.copyfile(src/file,p)
    if scenario=='reuse':shutil.copyfile(P/'reuse.rs',app/'main.rs')
    if scenario=='within':shutil.copyfile(P/'within.rs',app/'main.rs')
    if scenario=='align':shutil.copyfile(P/'align.rs',app/'main.rs')
    if scenario=='plainjson':shutil.copyfile(P/'jsononly.rs',app/'main.rs')
    if scenario=='solo':shutil.copyfile(P/'solo.rs',app/'main.rs')
    if pref:
        if tag in ('base','prefixstrict'):route='hex_decode(src,dst)'
        elif tag=='pad':route="""if src.len().is_multiple_of(2){return hex_decode(src,dst);}
    let mut buf = [0u8;64];
    buf[..src.len()].copy_from_slice(src);
    buf[src.len()]=b'0';
    hex_decode(&buf[..=src.len()],dst)"""
        elif tag=='manual':route="""if src.len().is_multiple_of(2){return hex_decode(src,dst);}
    let n=src.len()-1;
    let digit = char::from(src[n]).to_digit(16).unwrap();
    hex_decode(&src[..n],dst)?;
    dst[n/2]=(digit as u8)<<4;
    Ok(&mut dst[..=n/2])"""
        else:route='faster_hex::hex_decode_prefix(src,dst)'
        (app/'main.rs').write_text((P/'prefix.rs').read_text().replace('ROUTE',route))
    if tag not in ['base','pad','manual']:sp.run(['git','apply','--include=src/**',str(P/(('prefixonly' if tag=='prefixstrict' else tag)+'.patch'))],cwd=lib,check=True)
    sp.run(['cargo','build','--quiet','--profile',profile],cwd=app,env=e,check=True)
    out=root/(profile+'-'+tag)
    shutil.copyfile(app/'target'/profile/'hexprobe',out)
    out.chmod(0o755)
    return out
bins={v:build(v) for v in variants}
if scenario in ('align','within'):
    for tag in bins:
        print('Allocator',tag,flush=True)
        sp.run([bins[tag]],check=True)
    sys.exit()
def one(tag,i):
    rows=sp.check_output(['hexprobe',str(i),*cases],executable=bins[tag],env=e,text=True)
    return {k:float(t) for k,t in [x.split() for x in rows.splitlines()]}
def md(a):return stats.median(a)
data=[]
for i in range(n):
    order=variants.copy()
    random.Random(i+50).shuffle(order)
    result=defaultdict(list)
    for v in order+order[::-1]:result[v].append(one(v,i))
    data.append({v:{k:md([a[k] for a in values]) for k in cases} for v,values in result.items()})
Path(R/(profile+'-'+scenario+'-'+variants[-1]+'.json')).write_text(json.dumps(data))
print('RESULT',profile,scenario,n,*variants)
for k in cases:
    vals=[k,round(md(row[variants[0]][k] for row in data),3)]
    for v in variants[1:]:
        d=[100*(row[v][k]/row[variants[0]][k]-1) for row in data]
        vals.append('%+.2f/%d'%(md(d),sum(z>0 for z in d)))
    print(*vals)
    if k=='v20':
        for v in variants:print('RAW20',v,' '.join('%.1f'%row[v][k] for row in data))
