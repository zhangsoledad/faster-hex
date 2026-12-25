from pathlib import Path
import shutil
p=Path('stage/gix')
p.mkdir(exist_ok=True,parents=True)
for k in ['gix-hash','gix-macros','gix-error','gix-utils']:
    old=Path('gitoxide')/k
    d=p/k
    if not d.exists():shutil.copytree(old/'src',d/'src')
    s=(old/'Cargo.toml').read_text()
    s=s.replace('lints.workspace = true','')
    if '[dev-dependencies]' in s:s=s.split('[dev-dependencies]')[0]
    if k=='gix-hash':s=s.replace('faster-hex = { version = "2.1.0"','faster-hex = { path = "../codec"')
    (d/'Cargo.toml').write_text(s)
src=(p/'gix-hash/src/prefix.rs').read_text()
(p/'old').write_text(src)
start=src.index('        let dst = &mut bytes.as_mut_slice()[..hex_len.div_ceil(2)];')
end=src.index('        decode_result.map_err',start)
(p/'direct').write_text(src[:start]+'''        let decode_result = faster_hex::hex_decode_prefix(value.as_bytes(), bytes.as_mut_slice());
'''+src[end:])
(p/'sized').write_text(src[:start]+'''        let dst = &mut bytes.as_mut_slice()[..hex_len.div_ceil(2)];
        let decode_result = faster_hex::hex_decode_prefix(value.as_bytes(), dst);
'''+src[end:])
