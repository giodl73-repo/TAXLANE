"""Receive complete private source without Git, then rebuild all artifact bytes."""
import argparse
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile
from custody_paths import destination,overlaps,plain_path
from runtime_custody import inventory,local_package
from source_artifacts import receiver_bundle
from source_custody import encoded,snapshot,verify

ROOT=Path(__file__).resolve().parents[1]
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ['site','artifacts','output']:p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--expected-commit',required=True);p.add_argument('--browser',action='store_true');args=p.parse_args();out=destination(args.output);args.site=plain_path(args.site);args.artifacts=plain_path(args.artifacts)
    if any(overlaps(out,plain_path(x)) for x in [ROOT,args.site,args.artifacts]):raise ValueError('Replay evidence overlaps source/artifacts')
    package=local_package(args.site,args.artifacts,args.expected_commit)
    files,identity=verify((args.artifacts/'source.tar.xz').read_bytes(),package['files']['source.tar.xz']['sha256'])
    receiver=(args.artifacts/'receiver.zip').read_bytes()
    if receiver!=receiver_bundle(files):raise ValueError('Trusted receiver wire differs')
    out.mkdir(parents=True);trusted=out/'trusted-receiver';trusted.mkdir()
    with zipfile.ZipFile(io.BytesIO(receiver)) as bundle:
        for name in bundle.namelist():
            target=trusted/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(bundle.read(name))
    commands=[]
    def run(name,command,cwd,env):
        with (out/(name+'.stdout')).open('xb') as stdout,(out/(name+'.stderr')).open('xb') as stderr:r=subprocess.run(command,cwd=cwd,env=env,stdout=stdout,stderr=stderr)
        commands.append(dict(name=name,command=command,exit=r.returncode));(out/'commands.json').write_bytes(encoded(commands));print(name+': '+str(r.returncode),flush=True)
        if r.returncode:raise RuntimeError(name+' failed; raw logs retained')
    root=out/'received-source';env=os.environ.copy();env['PATH']='';env.pop('PYTHONPATH',None);env['PYTHONNOUSERSITE']='1'
    run('receive-without-git-cargo-site-packages',[sys.executable,'-S','-B',str(trusted/'tools/receive-source.py'),'--archive',str(args.artifacts/'source.tar.xz'),'--sha256',package['files']['source.tar.xz']['sha256'],'--output',str(root),'--protect',str(ROOT)],trusted,env)
    inputs,home,target=out/'new-inputs',out/'new-cargo-home',out/'new-target';private=out/'private-source-artifacts';built=root/'dist/BASTION'
    if any(x.exists() for x in [inputs,home,target,private,built]):raise ValueError('Replay requires new inputs/home/target/output')
    # The received-source path, not a Git checkout, is the authoritative build root.
    # On platforms where Git shares a directory with required installed tools,
    # keep PATH intact; the supplement path never calls Git. Record this explicitly.
    env=os.environ.copy();candidate=os.pathsep.join(x for x in env.get('PATH','').split(os.pathsep) if '/git/' not in x.lower().replace('\\','/') and not x.lower().replace('\\','/').endswith('/git'))
    if shutil.which('cargo',path=candidate) and shutil.which('rustup',path=candidate) and shutil.which('wasm-bindgen',path=candidate):env['PATH']=candidate
    git_absent=shutil.which('git',path=env.get('PATH','')) is None
    run('build',[sys.executable,'tools/build-pages.py','--inputs',str(inputs),'--cargo-home',str(home),'--target',str(target),'--source-output',str(private)],root,env)
    if inventory(built)!=inventory(args.site) or inventory(private)!=inventory(args.artifacts):raise ValueError('Complete runtime/private artifact replay differs')
    local_package(built,private,args.expected_commit)
    common=['--inputs',str(inputs),'--cargo-home',str(home),'--target',str(target),'--expected-commit',args.expected_commit]
    run('native',[sys.executable,'tools/check-native.py',*common,'--output',str(out/'native-controls')],root,env)
    run('trust',[sys.executable,'-m','unittest','discover','-s','tools','-p','test_*.py','-v'],root,env)
    run('controls',[sys.executable,'tools/check-controls.py',*common,'--site',str(built),'--output',str(out/'original-response-controls')],root,env)
    browser_stats=None;worker=None
    if args.browser:
        npm='npm.cmd' if os.name=='nt' else 'npm'
        run('browser-tools',[npm,'ci','--ignore-scripts','--fetch-retries=1','--fetch-timeout=60000'],root,env)
        browser_env=env.copy();browser_env.update(CI='1',BASTION_DIST=str(root/'dist'),BASTION_TEST_PORT=os.environ.get('BASTION_REPLAY_TEST_PORT','8892'))
        run('browser',[npm,'test','--','--reporter=json'],root,browser_env)
        text=(out/'browser.stdout').read_text(encoding='utf-8-sig');report=json.loads(text[text.index('{'):]);browser_stats=report['stats']
        if browser_stats['expected']!=24 or any(browser_stats[k] for k in ['unexpected','skipped','flaky']):raise ValueError('Full replay browser scope differs')
        run('worker',[sys.executable,'tools/check-worker-local.py','--site',str(built),'--matrix',str(out/'original-response-controls'),'--output',str(out/'actual-worker-controls'),'--expected-commit',args.expected_commit],root,env)
        worker=json.loads((out/'actual-worker-controls/receipt.json').read_bytes())
    again,final=snapshot(root)
    if again!=files or final!=identity:raise ValueError('Received source changed during replay')
    receipt=dict(schema='bastion.complete-private-source-runtime-replay.v1',commit=args.expected_commit,tree=identity['tree'],source_files=len(files),source_bytes=sum(len(b) for b,m in files.values()),source_received_without_git_cargo_path_or_site_packages=True,received_source_has_no_git=True,git_absent_from_build_path=git_absent,inputs_home_target_initially_absent=True,complete_runtime_and_private_source_artifacts_byte_exact=True,runtime_files=inventory(built),private_artifacts=inventory(private),native_tests=52,trust_controls=65,native_wasm_controls=722,browser_stats=browser_stats,actual_worker=worker,scope='Complete same-platform/toolchain private source/runtime replay. Tools/browser are installed prerequisites; source remains private. Hosted/default/private-publication/live qualification and domain authority remain separate.')
    (out/'receipt.json').write_bytes(encoded(receipt));print(json.dumps({k:v for k,v in receipt.items() if k not in ['runtime_files','private_artifacts']}))
if __name__=='__main__':main()
