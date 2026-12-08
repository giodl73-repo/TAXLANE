"""Build the original public tasks; complete source/build inputs stay private."""
import argparse
import json
import os
from pathlib import Path
import subprocess
from custody_paths import destination,digest,overlaps,plain_path
from source_custody import encoded,snapshot
from source_artifacts import package as package_source,GRANTS
import rust_build
import build_inputs
from build_guide import guide
from runtime_notices import compact

ROOT=Path(__file__).resolve().parents[1]
SOURCE='https://github.com/giodl73-repo/BASTION'

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--output',type=Path,default=ROOT/'dist/BASTION');p.add_argument('--source-output',type=Path,default=ROOT.parent/'bastion-private-source-artifacts')
    p.add_argument('--inputs',type=Path,required=True);p.add_argument('--cargo-home',type=Path,required=True);p.add_argument('--target',type=Path,default=Path(os.environ.get('CARGO_TARGET_DIR',ROOT/'target')))
    args=p.parse_args();output,private=destination(args.output),destination(args.source_output);inputs,home,target=destination(args.inputs),destination(args.cargo_home),plain_path(args.target)
    locations=[output,private,inputs,home,target]
    if plain_path(ROOT/'dist') not in output.parents or any(overlaps(a,b) for i,a in enumerate(locations) for b in locations[i+1:]):raise ValueError('Use new runtime below dist and separate source/input/home/target locations')
    if any(overlaps(x,ROOT) for x in [private,inputs,home]) or (overlaps(target,ROOT) and not (target==ROOT/'target' or ROOT/'target' in target.parents)):raise ValueError('Build locations overlap protected source')
    files,identity,source_receipt,artifacts=package_source(ROOT,private)
    context=rust_build.configure(inputs,home,target);env=context['env'];build_inputs.verify_pdf(context['python_inputs'],ROOT)
    # Keep the existing complete public notice, including its original CRLF assembly.
    # Only CRLF/LF is compared here; archived grants and public output remain byte exact.
    original_notice=files['THIRD-PARTY-LICENSES.txt'][0]
    for record in context['verified']['manifest']['packages']:
        package=context['verified']['packages'][record['name']+'-'+record['version']]
        for grant in record['grants']:
            if package['files'][grant['path']][0].replace(b'\r\n',b'\n') not in original_notice.replace(b'\r\n',b'\n'):raise ValueError('Complete original public Cargo grant text missing')
    subprocess.run(['cargo','build','--locked','--offline','--release','--target','wasm32-unknown-unknown','-p','bastion-web'],cwd=ROOT,env=env,check=True)
    generated=private/'generated-bindings';subprocess.run(['wasm-bindgen',str(target/'wasm32-unknown-unknown/release/bastion_web.wasm'),'--target','web','--out-dir',str(generated)],cwd=ROOT,env=env,check=True)
    binding_names={'bastion_web.js','bastion_web_bg.wasm','bastion_web.d.ts','bastion_web_bg.wasm.d.ts'}
    if {x.name for x in generated.iterdir()}!=binding_names or any(not x.is_file() or x.is_symlink() for x in generated.iterdir()):raise ValueError('Binding file set differs')
    runtime='runtime/'+identity['commit'];output.mkdir(parents=True)
    def emit(name,data):
        x=output/name;x.parent.mkdir(parents=True,exist_ok=True)
        with x.open('xb') as stream:stream.write(data)
    for name in sorted(binding_names):
        data=(generated/name).read_bytes();emit('pkg/'+name,data);emit(runtime+'/pkg/'+name,data)
    for name in sorted(binding_names):(generated/name).unlink()
    generated.rmdir()
    for name in ['app.js','nato.js','worker.js','style.css']:
        data=files['web/'+name][0];emit(name,data);emit(runtime+'/'+name,data)
    index=files['web/index.html'][0].decode('utf8').replace('href="style.css"','href="'+runtime+'/style.css"').replace('src="app.js"','src="'+runtime+'/app.js"').replace('src="nato.js"','src="'+runtime+'/nato.js"');emit('index.html',index.encode())
    presets=['readiness-remedies','browser-missing','browser-safety']
    for name in presets:emit(name+'.fixture',files['fixtures/synthetic/'+name+'.fixture'][0])
    for source,dest in [('data/nato/def-exp-2025-701525731cae.pdf','nato/def-exp-2025-701525731cae.pdf'),('data/nato/custody.json','nato/custody.json'),('data/nato/NOTICE.txt','nato/NOTICE.txt'),('fixtures/public/nato-defence-expenditure-2025.fixture','nato/source.fixture')]:emit(dest,files[source][0])
    for name in ['LICENSE','THIRD-PARTY-LICENSES.txt','PYTHON-NOTICES.txt']:emit(name,files[name][0])
    emit('COMPONENT-NOTICES.txt',b'\n\n'.join(files['notices/'+name+'-COMPONENTS-LICENSE.txt'][0] for name in GRANTS))
    notice,notice_receipt=compact(files['notices/rust-1.95.0-COPYRIGHT-library.html'][0]);emit('RUST-RUNTIME-NOTICES.html',notice);emit('RUST-RUNTIME-NOTICES.json',encoded(notice_receipt))
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    def capture(package,binary,command,path):return subprocess.check_output(['cargo','run','--locked','--offline','--quiet','-p',package,'--bin',binary,'--',command,str(path)],cwd=ROOT,env=env).decode('utf8')
    references={};examples=[]
    for name in presets:
        text=files['fixtures/synthetic/'+name+'.fixture'][0].decode('utf8');canonical=capture('bastion-remedy-slice','bastion-remedies','compare',ROOT/'fixtures/synthetic'/(name+'.fixture'));references[name]=dict(input=text,canonical=canonical);examples.append(dict(kind='remedy',label=name,input=text,canonical=canonical))
    (cache/'native-results.json').write_bytes(encoded(references));sources=[]
    for selected in ['france','united-kingdom','canada','nato-europe-canada','nato-total','none']:
        text='nato-source:'+selected;query=cache/'nato-query.txt';query.write_bytes(text.encode());canonical=capture('bastion-program','bastion-program','nato-source',query);sources.append(dict(input=text,canonical=canonical));examples.append(dict(kind='nato',input=text,canonical=canonical))
    (cache/'nato-native-results.json').write_bytes(encoded(sources));emit('native-examples.ndjson',b''.join(encoded(r) for r in examples))
    tag='source-'+identity['commit'];release=dict(access='private; existing authorized GitHub access required',tag=tag,base_url=SOURCE+'/releases/download/'+tag+'/',files=[dict(path=n,bytes=len(b),sha256=digest(b)) for n,b in sorted(artifacts.items())])
    provenance=dict(commit=identity['commit'],tree=identity['tree'],dirty=False,rust=context['rust'],bindings=context['bindings'],source=SOURCE,source_private=True,synthetic_remedy_task=True,nato_source_task='frozen 2025 public estimates; not readiness or targets',runtime_dependencies_added=[])
    emit('provenance.json',encoded(provenance));emit('.nojekyll',b'')
    manifest=dict(schema='bastion.pages-build.v1',commit=identity['commit'],tree=identity['tree'],runtime=runtime,source_artifacts=source_receipt,source_release=release,source_archive_sha256=digest(artifacts['source.tar.xz']))
    emit('build.html',guide(manifest));manifest['files']=[dict(path=x.relative_to(output).as_posix(),bytes=x.stat().st_size,sha256=digest(x.read_bytes())) for x in sorted(output.rglob('*')) if x.is_file()];emit('BUILD-MANIFEST.json',encoded(manifest))
    size=sum(x.stat().st_size for x in output.rglob('*') if x.is_file())
    if size>=5000000:raise ValueError('BASTION exceeds unchanged 5 MB total public runtime budget')
    rust_build.readback(context);after,final=snapshot(ROOT)
    if after!=files or final!=identity:raise ValueError('Complete source changed during build')
    print(json.dumps(dict(commit=identity['commit'],tree=identity['tree'],runtime_bytes=size,source_files=len(files),source_bytes=source_receipt['source_bytes'],complete_private_source_bytes=len(artifacts['source.tar.xz']),source_access='private; not in Pages',full_original_pdf_bytes=4185609,complete_runtime_notice_bytes=len(notice))))
if __name__=='__main__':main()
