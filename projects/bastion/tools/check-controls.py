"""Check complete original native/WASM response strings and independent meaning."""
import argparse
import json
import os
from pathlib import Path
import struct
import subprocess
import rust_build
from control_cases import generate
from control_verification import verify
from custody_paths import destination,digest,overlaps,plain_path
from source_custody import snapshot,encoded

ROOT=Path(__file__).resolve().parents[1]
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['inputs','cargo-home','target','site','output']:p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--expected-commit',required=True);args=p.parse_args();out=destination(args.output)
    if any(overlaps(out,plain_path(x)) for x in [ROOT,args.inputs,args.cargo_home,args.target,args.site]):raise ValueError('Control evidence overlaps source/build')
    files,identity=snapshot(ROOT)
    if identity['commit']!=args.expected_commit or json.loads((args.site/'BUILD-MANIFEST.json').read_bytes())['commit']!=args.expected_commit:raise ValueError('Source/site commit differs')
    context=rust_build.existing(args.inputs,args.cargo_home,args.target);out.mkdir(parents=True);env=context['env']
    subprocess.run(['cargo','build','--offline','--locked','-p','bastion-web'],cwd=ROOT,env=env,check=True)
    executable=out/('native-control.exe' if os.name=='nt' else 'native-control')
    subprocess.run(['rustup','run','1.95.0','rustc','--edition=2021',str(ROOT/'tools/native-control.rs'),'--extern','bastion_web='+str(context['target']/'debug/deps/libbastion_web.rlib'),'-L','dependency='+str(context['target']/'debug/deps'),'-o',str(executable)],cwd=ROOT,env=env,check=True)
    cases=generate(ROOT);corpus=b''.join((json.dumps(c,ensure_ascii=True,separators=(',',':'))+'\n').encode() for c in cases)
    if len(cases)!=722 or digest(corpus)!='7e66a9c923d5ffda4921808f96541d4d618626ad9e6546f9e0cff6f0010974b0':raise ValueError('Original control corpus changed')
    (out/'controls.jsonl').write_bytes(corpus)
    framed=b''.join(bytes([{'remedy':0,'nato':1}[c['kind']]])+struct.pack('<I',len(c['input'].encode()))+c['input'].encode() for c in cases)
    result=subprocess.run([str(executable)],input=framed,capture_output=True,check=True);(out/'native.stderr').write_bytes(result.stderr);rows=[];offset=0
    while offset<len(result.stdout):
        status=result.stdout[offset];size=struct.unpack_from('<I',result.stdout,offset+1)[0];offset+=5;value=result.stdout[offset:offset+size];offset+=size
        if len(value)!=size or status not in [0,1]:raise ValueError('Native control frame differs')
        rows.append(dict(ok=status==0,value=value.decode('utf8')))
    raw=b''.join((json.dumps(r,ensure_ascii=False,separators=(',',':'))+'\n').encode() for r in rows);(out/'native.jsonl').write_bytes(raw)
    if len(rows)!=722 or digest(raw)!='e83ae5ac6410699f0ec7a55988c5591ad7e85ed615e76829b53d7cf8cd28783b':raise ValueError('Complete original native output changed')
    meaning=verify(cases,rows);(out/'independent-semantics.json').write_bytes(encoded(meaning))
    subprocess.run(['node',str(ROOT/'tools/check-controls.mjs'),str(args.site),str(out)],cwd=ROOT,env=env,check=True)
    rust_build.readback(context);again,final=snapshot(ROOT)
    if again!=files or final!=identity:raise ValueError('Control source changed')
    receipt=dict(commit=identity['commit'],controls=722,complete_original_response_bytes_equal=True,independent_semantics=meaning,files={n:dict(bytes=(out/n).stat().st_size,sha256=digest((out/n).read_bytes())) for n in ['controls.jsonl','native.jsonl','wasm.jsonl']})
    (out/'receipt.json').write_bytes(encoded(receipt));print(json.dumps(receipt))
if __name__=='__main__':main()
