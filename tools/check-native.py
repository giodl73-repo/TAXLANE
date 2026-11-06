"""Run the complete original native/README gates with verified owned sources."""
import argparse
import os
from pathlib import Path
import subprocess
import re
import rust_build
from source_custody import snapshot,encoded
from custody_paths import destination,overlaps,plain_path

ROOT=Path(__file__).resolve().parents[1]
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['inputs','cargo-home','target','output']:p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--expected-commit',required=True);args=p.parse_args();out=destination(args.output)
    if any(overlaps(out,plain_path(x)) for x in [ROOT,args.inputs,args.cargo_home,args.target]):raise ValueError('Evidence overlaps source or build locations')
    files,identity=snapshot(ROOT)
    if identity['commit']!=args.expected_commit:raise ValueError('Native source commit differs')
    context=rust_build.existing(args.inputs,args.cargo_home,args.target);out.mkdir(parents=True);commands=[]
    gates=[['cargo','fmt','--all','--check'],['rustup','run','1.95.0','rustfmt','--edition','2021','--check','tools/native-control.rs'],['cargo','check','--offline','--locked','--workspace','--all-targets'],['cargo','test','--offline','--locked','--workspace','--all-targets'],['cargo','clippy','--offline','--locked','--workspace','--all-targets','--','-D','warnings'],['cargo','doc','--offline','--locked','--workspace','--no-deps'],['cargo','clippy','--offline','--locked','-p','anchor-web','--target','wasm32-unknown-unknown','--','-D','warnings'],['cargo','run','--offline','--locked','--quiet','-p','anchor-service-slice','--bin','anchor','--','assess','fixtures/synthetic/cohort-service-path.fixture'],['cargo','run','--offline','--locked','--quiet','-p','anchor-adequacy-slice','--bin','anchor-adequacy','--','compare','fixtures/synthetic/cohort-adequacy-distribution.fixture'],['cargo','run','--offline','--locked','--quiet','-p','anchor-program','--bin','anchor-program','--','sem-012','fixtures/synthetic/held-taxlane-pack.fixture']]
    for i,command in enumerate(gates):
        with (out/f'{i:02}.stdout').open('wb') as stdout,(out/f'{i:02}.stderr').open('wb') as stderr:r=subprocess.run(command,cwd=ROOT,env=context['env'],stdout=stdout,stderr=stderr)
        commands.append(dict(command=command,exit=r.returncode));(out/'commands.json').write_bytes(encoded(commands));print('native gate '+str(i)+': '+str(r.returncode),flush=True)
        if r.returncode:raise RuntimeError('Native gate failed; raw logs retained')
        if command[:2]==['cargo','test']:
            results=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out', (out/f'{i:02}.stdout').read_text(encoding='utf8'))
            if sum(int(x[0]) for x in results)!=48 or any(any(int(n) for n in x[1:]) for x in results):raise ValueError('Original native test scope differs')
    rust_build.readback(context);again,final=snapshot(ROOT)
    if again!=files or final!=identity:raise ValueError('Native source changed')
    (out/'receipt.json').write_bytes(encoded(dict(commit=identity['commit'],native_tests=48,full_original_native_and_readme_gates_pass=True,commands=commands,source_unchanged=True)))
if __name__=='__main__':main()
