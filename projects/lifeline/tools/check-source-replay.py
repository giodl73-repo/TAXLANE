"""Receive complete private source without Git, then rebuild all artifacts exactly."""
import argparse
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import zipfile

from custody_paths import destination,digest,overlaps,plain_path
from runtime_custody import inventory,local_package
from source_artifacts import receiver_bundle
from source_custody import encoded,snapshot,verify

ROOT=Path(__file__).resolve().parents[1]


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--site',type=Path,required=True);parser.add_argument('--artifacts',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True);parser.add_argument('--expected-commit',required=True)
    parser.add_argument('--browser',action='store_true');args=parser.parse_args()
    site,artifacts=plain_path(args.site),plain_path(args.artifacts);output=destination(args.output)
    protected=[ROOT,site,artifacts]
    if os.environ.get('CARGO_TARGET_DIR'):protected.append(plain_path(os.environ['CARGO_TARGET_DIR']))
    if any(overlaps(output,p)for p in protected):raise ValueError('Replay overlaps protected source/artifact/target')
    package=local_package(site,artifacts,args.expected_commit)
    files,source=verify((artifacts/'source.tar.xz').read_bytes(),package['files']['source.tar.xz']['sha256'])
    receiver=(artifacts/'receiver.zip').read_bytes()
    if receiver!=receiver_bundle(files):raise ValueError('Complete receiver wire differs')
    output.mkdir(parents=True);trusted=output/'trusted-receiver';trusted.mkdir()
    with zipfile.ZipFile(io.BytesIO(receiver))as bundle:
        for name in bundle.namelist():
            p=trusted/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(bundle.read(name))
    commands=[]
    def run(name,argv,cwd,env):
        process=subprocess.run(argv,cwd=cwd,env=env,capture_output=True)
        (output/(name+'.stdout')).write_bytes(process.stdout);(output/(name+'.stderr')).write_bytes(process.stderr)
        commands.append(dict(name=name,args=argv,exit=process.returncode));(output/'commands.json').write_bytes(encoded(commands))
        print(name+': '+str(process.returncode),flush=True)
        if process.returncode:raise RuntimeError(name+' failed; exact raw logs retained')
        return process.stdout
    root=output/'received-source';env=os.environ.copy();env['PATH']=''
    run('receive-without-git-cargo-path',[sys.executable,str(trusted/'tools/receive-source.py'),'--archive',str(artifacts/'source.tar.xz'),'--sha256',package['files']['source.tar.xz']['sha256'],'--output',str(root),'--protect',str(ROOT)],trusted,env)
    inputs=output/'new-python-inputs';home=output/'new-cargo-home';target=output/'new-target';built=root/'dist/LIFELINE';private=output/'private-source-artifacts'
    if any(p.exists()for p in [inputs,home,target,built,private]):raise ValueError('Replay requires new inputs/home/compiled target/output')
    env=os.environ.copy()
    run('independent-build',[sys.executable,'tools/build-pages.py','--output',str(built),'--source-output',str(private),'--inputs',str(inputs),'--cargo-home',str(home),'--target',str(target)],root,env)
    if inventory(site)!=inventory(built)or inventory(artifacts)!=inventory(private):raise ValueError('Complete runtime/private source artifacts or manifests differ')
    local_package(built,private,args.expected_commit)
    env.update(CARGO_HOME=str(home),CARGO_TARGET_DIR=str(target),CARGO_NET_OFFLINE='true',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',RUSTUP_TOOLCHAIN='1.95.0',CARGO_ENCODED_RUSTFLAGS='\x1f'.join(['--remap-path-prefix='+str(root)+'=/lifeline/source','--remap-path-prefix='+str(target)+'=/lifeline/target']))
    native=run('native-tests',['cargo','test','--offline','--locked','--workspace','--all-targets'],root,env)
    import re
    counts=re.findall(rb'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',native)
    if sum(int(n)for n,f,i in counts)!=37 or any(int(f)or int(i)for n,f,i in counts):raise ValueError('Complete original native test scope differs')
    for name,argv in [('format',['cargo','fmt','--all','--check']),('helper-format',['rustup','run','1.95.0','rustfmt','--check','tools/native-control.rs']),('clippy',['cargo','clippy','--offline','--locked','--workspace','--all-targets','--','-D','warnings']),('wasm-clippy',['cargo','clippy','--offline','--locked','--lib','--target','wasm32-unknown-unknown','--','-D','warnings'])]:run(name,argv,root,env)
    for command,file in [('analyze','fixtures/cedar-benefit-path.tsv'),('official-baseline','fixtures/official/usda-fns-snap-2024-2025.tsv'),('observation-readiness','fixtures/official/calfresh-postimplementation-observation-readiness-2026-07-31.tsv'),('program-held-pack','fixtures/synthetic/calfresh-semantic-program.tsv')]:run('readme-'+command,['cargo','run','--offline','--locked','--quiet','--bin','lifeline','--',command,file],root,env)
    controls_env=os.environ.copy()
    run('trust-controls',[sys.executable,'-m','unittest','discover','-s','tools','-p','test_*.py','-v'],root,controls_env)
    run('full-native-wasm',[sys.executable,'tools/check-controls.py','--site',str(built),'--output',str(output/'original-response-controls'),'--inputs',str(inputs),'--cargo-home',str(home),'--target',str(target),'--expected-commit',args.expected_commit],root,controls_env)
    browser_stats=None;worker_receipt=None
    if args.browser:
        run('browser-tools',['npm.cmd'if os.name=='nt'else'npm','ci','--fetch-retries=1','--fetch-timeout=60000'],root,controls_env)
        run('actual-worker',[sys.executable,'tools/check-worker-local.py','--site',str(built),'--controls',str(output/'original-response-controls/controls.jsonl'),'--native',str(output/'original-response-controls/native.jsonl'),'--output',str(output/'actual-worker-controls'),'--expected-commit',args.expected_commit],root,controls_env)
        worker_receipt=json.loads((output/'actual-worker-controls/receipt.json').read_bytes())
        browser_env=os.environ.copy();browser_env.update(LIFELINE_DIST=str(root/'dist'),LIFELINE_TEST_PORT=os.environ.get('LIFELINE_REPLAY_TEST_PORT','8878'))
        browser=json.loads(run('browser',['npx.cmd'if os.name=='nt'else'npx','playwright','test','--reporter=json'],root,browser_env));browser_stats=browser['stats']
        if browser_stats['expected']!=25 or any(browser_stats[k]for k in ['unexpected','flaky','skipped']):raise ValueError('Full browser scope differs')
    final_files,final=snapshot(root)
    if final_files!=files or final!=source:raise ValueError('Received original source changed during replay')
    result=dict(schema='lifeline.complete-private-source-runtime-replay.v1',commit=args.expected_commit,tree=source['tree'],source_files=len(files),source_bytes=sum(len(b)for b,m in files.values()),source_received_without_git_cargo_path=True,inputs_home_target_initially_absent=True,complete_runtime_and_private_source_artifacts_byte_exact=True,runtime_files=inventory(built),private_artifacts=inventory(private),native_tests=37,portable_native_wasm=dict(Ok=1845,Err=34,total=1879),browser_stats=browser_stats,actual_worker=worker_receipt,scope='Complete same-platform/toolchain private source/runtime replay. Tools/browser are separate installed prerequisites; source remains private. Hosted/default/private/public-live delivery and policy/research admission are separate.')
    (output/'receipt.json').write_bytes(encoded(result));print(json.dumps({k:v for k,v in result.items()if k not in ['runtime_files','private_artifacts']}))


if __name__=='__main__':main()
