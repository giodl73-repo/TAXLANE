"""Run unchanged original native/WASM responses and independent expectations."""
import argparse
import json
import os
from pathlib import Path
import struct
import subprocess

import build_inputs
from control_cases import generate
from control_verification import verify
from custody_paths import destination,digest,overlaps,plain_path
import rust_build
from source_custody import encoded,snapshot

ROOT=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--site',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--inputs',type=Path,required=True);parser.add_argument('--cargo-home',type=Path,required=True)
    parser.add_argument('--target',type=Path,required=True);parser.add_argument('--expected-commit',required=True)
    args=parser.parse_args();output=destination(args.output);target=plain_path(args.target)
    if any(overlaps(output,plain_path(p))for p in [ROOT,args.site,args.inputs,args.cargo_home,target]):raise ValueError('Control evidence overlaps source/build inputs/output/target')
    files,identity=snapshot(ROOT)
    if identity['commit']!=args.expected_commit:raise ValueError('Source control commit differs')
    wheel,manifest=build_inputs.verify_source(ROOT)
    context=dict(root=ROOT,inputs=plain_path(args.inputs),cargo_home=plain_path(args.cargo_home),wheel=wheel,manifest=manifest)
    rust_build.readback(context)
    cases=generate(ROOT)
    # Original generator uses insertion-ordered fields; retain its external anchor.
    control_bytes=''.join(json.dumps(row,ensure_ascii=True,separators=(',',':'))+'\n'for row in cases).encode()
    if digest(control_bytes)!='bc62b07c07c3a7944189028eba4957e34da0fd60a0cdc96d00e1b8d756bd47e3':raise ValueError('Original control corpus changed')
    output.mkdir(parents=True);(output/'controls.jsonl').write_bytes(control_bytes)
    executable=output/('native-control.exe'if os.name=='nt'else'native-control')
    env=os.environ.copy();env['RUSTUP_TOOLCHAIN']='1.95.0'
    subprocess.run(['rustup','run','1.95.0','rustc','--edition=2021',str(ROOT/'tools/native-control.rs'),'--extern','lifeline='+str(target/'debug/deps/liblifeline.rlib'),'-L','dependency='+str(target/'debug/deps'),'-o',str(executable)],cwd=ROOT,env=env,check=True)
    framed=b''.join(struct.pack('<I',len(raw))+raw for row in cases for raw in [row['input'].encode()])
    native=subprocess.run([str(executable)],input=framed,capture_output=True,check=True);(output/'native.jsonl').write_bytes(native.stdout);(output/'native.stderr').write_bytes(native.stderr)
    if digest(native.stdout)!='9f991ae16eb89d016f546697f25bafb893237c0cdacce1d5eada7babee87cb9c':raise ValueError('Complete original native response baseline changed')
    accounting=verify(cases,native.stdout);(output/'accounting-receipt.json').write_bytes(encoded(accounting))
    subprocess.run(['node',str(ROOT/'tools/check-controls.mjs'),str(args.site),str(output),args.expected_commit],cwd=ROOT,env=env,check=True)
    again,final=snapshot(ROOT)
    if again!=files or final!=identity:raise ValueError('Source changed during native/WASM controls')
    rust_build.readback(context)
    result=dict(commit=identity['commit'],native_tests_separate=True,portable_native_wasm=dict(Ok=1845,Err=34,total=1879),independent_accounting=accounting,files={n:dict(bytes=(output/n).stat().st_size,sha256=digest((output/n).read_bytes()))for n in ['controls.jsonl','native.jsonl','wasm.jsonl']},scope='All original response strings/errors and chosen independent integer/authority expectations. Separate oversized allocation/invalidUTF8 ABI controls retained. No source freshness/eligibility/savings/fiscal admission claim.')
    (output/'receipt.json').write_bytes(encoded(result));print(json.dumps(result))


if __name__=='__main__':main()
