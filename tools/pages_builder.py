"""Complete source stays private; emit only the authorized public workbenches."""
import argparse
import json
import os
from pathlib import Path
import subprocess
from custody_paths import destination,digest,overlaps,plain_path
from source_custody import encoded,snapshot
from source_artifacts import package as package_source,GRANTS
import rust_build
from ssa_source import verify as verify_ssa
from build_guide import guide

ROOT=Path(__file__).resolve().parents[1]
SOURCE='https://github.com/giodl73-repo/ANCHOR'

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,default=ROOT/'dist/ANCHOR')
    parser.add_argument('--source-output',type=Path,default=ROOT.parent/'anchor-private-source-artifacts')
    parser.add_argument('--inputs',type=Path,required=True)
    parser.add_argument('--cargo-home',type=Path,required=True)
    parser.add_argument('--target',type=Path,default=Path(os.environ.get('CARGO_TARGET_DIR',ROOT/'target')))
    args=parser.parse_args();output,source_output=destination(args.output),destination(args.source_output)
    inputs,home,target=destination(args.inputs),destination(args.cargo_home),plain_path(args.target)
    locations=[output,source_output,inputs,home,target]
    if plain_path(ROOT/'dist') not in output.parents or any(overlaps(a,b) for i,a in enumerate(locations) for b in locations[i+1:]):raise ValueError('Use new runtime below dist and separate source/input/home/target destinations')
    if any(overlaps(p,ROOT) for p in [source_output,inputs,home]):raise ValueError('Private source output/build inputs/home overlap source')
    if overlaps(target,ROOT) and not (target==ROOT/'target' or ROOT/'target' in target.parents):raise ValueError('Compiled target overlaps source')
    files,identity,source_receipt,artifacts=package_source(ROOT,source_output)
    context=rust_build.configure(inputs,home,target);env=context['env'];verify_ssa()
    subprocess.run(['cargo','build','--locked','--offline','--release','--target','wasm32-unknown-unknown','-p','anchor-web'],cwd=ROOT,env=env,check=True)
    generated=source_output/'generated-bindings'
    subprocess.run(['wasm-bindgen',str(target/'wasm32-unknown-unknown/release/anchor_web.wasm'),'--target','web','--out-dir',str(generated)],cwd=ROOT,env=env,check=True)
    expected={'anchor_web.js','anchor_web_bg.wasm','anchor_web.d.ts','anchor_web_bg.wasm.d.ts'}
    if {p.name for p in generated.iterdir()}!=expected or any(not p.is_file() or p.is_symlink() for p in generated.iterdir()):raise ValueError('Generated binding file set differs')
    runtime='runtime/'+identity['commit'];output.mkdir(parents=True)
    def emit(name,value):
        p=output/name;p.parent.mkdir(parents=True,exist_ok=True)
        with p.open('xb') as stream:stream.write(value)
    for name in sorted(expected):
        value=(generated/name).read_bytes();emit('pkg/'+name,value);emit(runtime+'/pkg/'+name,value)
    # Remove only the four just-created regular temporary generator files.
    for name in sorted(expected):(generated/name).unlink()
    generated.rmdir()
    for name in ['app.js','source.js','worker.js','style.css']:
        value=files['web/'+name][0];emit(name,value);emit(runtime+'/'+name,value)
    index=files['web/index.html'][0].decode('utf8').replace('href="style.css"','href="'+runtime+'/style.css"').replace('src="app.js"','src="'+runtime+'/app.js"').replace('src="source.js"','src="'+runtime+'/source.js"')
    emit('index.html',index.encode())
    for name in ['cohort-service-path.fixture','cohort-adequacy-distribution.fixture']:emit(name,files['fixtures/synthetic/'+name][0])
    for source,dest in [('data/ssa/highlights.html.txt','ssa/highlights.html.txt'),('data/ssa/custody.json','ssa/custody.json'),('data/ssa/SOURCE-NOTICE.txt','ssa/SOURCE-NOTICE.txt'),('fixtures/public/ssa-2025-highlights.fixture','ssa/admitted.fixture')]:emit(dest,files[source][0])
    for name in ['LICENSE','THIRD-PARTY-LICENSES.txt','CARGO-NOTICES.txt']:emit(name,files[name][0])
    emit('COMPONENT-NOTICES.txt',b'\n\n'.join(files['notices/'+n+'-COMPONENTS-LICENSE.txt'][0] for n in GRANTS))
    emit('RUST-RUNTIME-NOTICES.html',files['notices/rust-1.95.0-COPYRIGHT-library.html'][0])
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    def capture(package,command,path):return subprocess.check_output(['cargo','run','--locked','--offline','--quiet','-p',package,'--',command,str(path)],cwd=ROOT,env=env).decode('utf8')
    native={};examples=[]
    for kind,package,command,name in [('service','anchor-service-slice','assess','cohort-service-path.fixture'),('adequacy','anchor-adequacy-slice','compare','cohort-adequacy-distribution.fixture')]:
        native[kind]=capture(package,command,ROOT/'fixtures/synthetic'/name);examples.append(dict(kind=kind,input=files['fixtures/synthetic/'+name][0].decode('utf8'),canonical=native[kind]))
    (cache/'native-results.json').write_bytes(encoded(native));sources=[]
    for view in ['beneficiaries','payments','monthly-benefits']:
        text='ssa-source:'+view;query=cache/'source-query.txt';query.write_bytes(text.encode());canonical=capture('anchor-program','ssa-source',query);sources.append(dict(input=text,canonical=canonical));examples.append(dict(kind='source',input=text,canonical=canonical))
    (cache/'source-results.json').write_bytes(encoded(sources));emit('native-examples.ndjson',b''.join(encoded(r) for r in examples))
    tag='source-'+identity['commit'];release=dict(access='private; existing authorized GitHub access required',tag=tag,base_url=SOURCE+'/releases/download/'+tag+'/',files=[dict(path=n,bytes=len(b),sha256=digest(b)) for n,b in sorted(artifacts.items())])
    provenance=dict(commit=identity['commit'],tree=identity['tree'],dirty=False,rust=context['rust'],bindings=context['bindings'],source=SOURCE,source_private=True,synthetic_task=True,official_source='ssa-annual-statistical-supplement-2025-highlights',source_custody='ssa/custody.json',runtime_dependencies_added=[])
    emit('provenance.json',encoded(provenance));emit('.nojekyll',b'')
    manifest=dict(schema='anchor.pages-build.v1',commit=identity['commit'],tree=identity['tree'],runtime=runtime,source_artifacts=source_receipt,source_release=release,source_archive_sha256=digest(artifacts['source.tar.xz']))
    emit('build.html',guide(manifest))
    manifest['files']=[dict(path=p.relative_to(output).as_posix(),bytes=p.stat().st_size,sha256=digest(p.read_bytes())) for p in sorted(output.rglob('*')) if p.is_file()]
    emit('BUILD-MANIFEST.json',encoded(manifest));size=sum(p.stat().st_size for p in output.rglob('*') if p.is_file())
    if size>=5_000_000:raise ValueError('ANCHOR exceeds original 5 MB runtime budget')
    rust_build.readback(context);after,final=snapshot(ROOT)
    if after!=files or final!=identity:raise ValueError('Source changed during build')
    print(json.dumps(dict(commit=identity['commit'],tree=identity['tree'],runtime_bytes=size,source_files=len(files),source_bytes=source_receipt['source_bytes'],complete_private_source_bytes=len(artifacts['source.tar.xz']),source_access='private; not part of Pages')))

if __name__=='__main__':main()
