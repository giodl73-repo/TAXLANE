"""Build the unchanged Rust tasks; complete private source never enters Pages."""
import argparse
import html
import json
import os
from pathlib import Path
import subprocess

import build_inputs
from custody_paths import destination,digest,overlaps,plain_path
import rust_build
from source_artifacts import GRANTS,package
from source_custody import encoded,snapshot

ROOT=Path(__file__).resolve().parents[1]
SOURCE='https://github.com/giodl73-repo/LIFELINE'


def guide(manifest):
    release=manifest['source_release'];commit=manifest['commit']
    items=''.join('<li><a href="'+html.escape(release['base_url']+f['path'])+'">'+html.escape(f['path'])+' (private; authorized access required)</a> · '+str(f['bytes'])+' bytes · SHA256 <code>'+f['sha256']+'</code></li>'for f in release['files'])
    archive=next(f for f in release['files']if f['path']=='source.tar.xz')
    receiver=next(f for f in release['files']if f['path']=='receiver.zip')
    commands=f'''# Use existing authorized private-repository access.
gh release download source-{commit} --repo giodl73-repo/LIFELINE --dir new-downloads
# Verify receiver.zip against this trusted SHA256 before using it:
# {receiver['sha256']}
# Extract receiver.zip into a NEW trusted-receiver directory with your ZIP tool.
python trusted-receiver/tools/receive-source.py --archive new-downloads/source.tar.xz --sha256 {archive['sha256']} --output new-source
# Reception checks content only. These next steps execute the verified source.
cd new-source
python tools/build-pages.py --inputs ../new-python-inputs --cargo-home ../new-cargo-home --target ../new-target
python -m http.server 8767 --bind 127.0.0.1 --directory dist
# Open http://127.0.0.1:8767/LIFELINE/'''
    return ('''<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>LIFELINE · Build and download guide</title><link rel="stylesheet" href="style.css"></head><body><header><a class="brand" href="./">LIFELINE</a><a href="./">Return to explorer</a></header><main class="build-guide"><h1>Keep the result.<br><em>Rebuild the explorer.</em></h1><p>This guide works without JavaScript. The public task runs locally without an account. Complete source and research remain private: all source release links below require existing authorized GitHub access. No complete source archive, receiver, Python wheel or private research is shipped in Pages.</p><h2>Download this revision</h2><dl><dt>Source commit</dt><dd><code>'''+commit+'</code></dd><dt>Git tree</dt><dd><code>'+manifest['tree']+'</code></dd></dl><p><a href="'+manifest['runtime']+'/pkg/lifeline.wasm" download>Download compiled WASM (public)</a> · <a href="native-examples.ndjson">Native examples (public)</a> · <a href="BUILD-MANIFEST.json">Complete runtime manifest (public)</a></p><p><a id="private-source-release" href="'+SOURCE+'/releases/tag/'+release['tag']+'">Complete source release (private; authorized access required)</a></p><p><a id="source-download" href="'+release['base_url']+'source.tar.xz">Download complete source archive (private; authorized access required)</a> · '+str(archive['bytes'])+' bytes · SHA256 <code>'+archive['sha256']+'</code></p><p><a id="receiver-download" href="'+release['base_url']+'receiver.zip">Download trusted receiver (private; authorized access required)</a> · '+str(receiver['bytes'])+' bytes · SHA256 <code>'+receiver['sha256']+'</code></p><details><summary>All private assets and checksums</summary><ul>'+items+'''</ul></details><h2>Rebuild from complete authorized source</h2><p>Prerequisites: CPython 3.12+, Rust 1.95.0 with wasm32-unknown-unknown, native linker and standard library. Node 22, locked Playwright and its Chromium are separate browser-test prerequisites. Git and pip are not required after complete source reception. Use new, separate source/input/home/output destinations; an explicit compiled-target override can use a shared local cache. The builder acquires no tools.</p><pre tabindex="0">'''+html.escape(commands)+'''</pre><p>The original build-only pypdf 6.11.0 wheel and its complete BSD grant are verified and consumed directly in an isolated Python process, without installation or dependency downloads. Cargo has no external dependency packages and builds offline. The public runtime stays below 5 MB; complete private source is a separate authenticated download. Compiler-byte equality is scoped to the recorded platform and toolchain.</p><h2>Original grants and limits</h2><p><a href="LICENSE">Original software/content license</a> · <a href="PYTHON-NOTICES.txt">Original Python BSD grant</a> · <a href="COMPONENT-NOTICES.txt">Complete helper grants</a> · <a href="RUST-RUNTIME-NOTICES.html">Complete Rust runtime notices</a> · <a href="provenance.json">Build provenance</a></p><p>Original content remains CC BY-NC 4.0; software remains MIT; third-party/source-specific terms remain separate. Synthetic household paths, frozen national observations and actual household adequacy or eligibility are distinct. Content identity does not establish source freshness, policy effects, savings or TAXLANE admission.</p></main></body></html>''').encode()


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,default=ROOT/'dist/LIFELINE')
    parser.add_argument('--source-output',type=Path,default=ROOT.parent/'lifeline-private-source-artifacts')
    parser.add_argument('--inputs',type=Path,required=True)
    parser.add_argument('--cargo-home',type=Path,required=True)
    parser.add_argument('--target',type=Path,default=Path(os.environ.get('CARGO_TARGET_DIR',ROOT/'target')))
    args=parser.parse_args()
    output,source_output=destination(args.output),destination(args.source_output)
    target=plain_path(args.target);inputs=destination(args.inputs);home=destination(args.cargo_home)
    locations=[output,source_output,inputs,home,target];dist=plain_path(ROOT/'dist')
    if dist not in output.parents or any(overlaps(a,b)for i,a in enumerate(locations)for b in locations[i+1:]):
        raise ValueError('Use a new runtime below dist and separate source/input/home/target locations')
    if any(overlaps(p,ROOT)for p in [inputs,home,source_output]):
        raise ValueError('Private source output/build inputs/home overlap protected source')
    if overlaps(target,ROOT)and not (ROOT/'target'==target or ROOT/'target'in target.parents):
        raise ValueError('Compiled target overlaps protected source')
    files,identity,source_receipt,artifacts=package(ROOT,source_output)
    context=rust_build.configure(ROOT,inputs,home,target);env=context['env']
    build_inputs.verify_pdf(inputs,ROOT)
    subprocess.run(['cargo','build','--offline','--locked','--release','--target','wasm32-unknown-unknown','--lib'],cwd=ROOT,env=env,check=True)
    runtime='runtime/'+identity['commit'];output.mkdir(parents=True)
    def emit(name,data):
        p=output/name;p.parent.mkdir(parents=True,exist_ok=True)
        with p.open('xb')as stream:stream.write(data)
    module=(target/'wasm32-unknown-unknown/release/lifeline.wasm').read_bytes()
    emit('pkg/lifeline.wasm',module);emit(runtime+'/pkg/lifeline.wasm',module)
    for name in ['style.css','app.js','source.js','worker.js']:
        data=files['web/'+name][0];emit(name,data);emit(runtime+'/'+name,data)
    index=files['web/index.html'][0].decode('utf8').replace('href="style.css"','href="'+runtime+'/style.css"').replace('src="app.js"','src="'+runtime+'/app.js"').replace('src="source.js"','src="'+runtime+'/source.js"').replace('@@SOURCE_BASE@@',SOURCE+'/releases/download/source-'+identity['commit']+'/')
    emit('index.html',index.encode())
    for source,dest in [('fixtures/cedar-benefit-path.tsv','cedar.tsv'),('data/snap/annualsummary-7.pdf','snap/annualsummary-7.pdf'),('data/snap/custody.json','snap/custody.json'),('fixtures/official/usda-fns-snap-2024-2025.tsv','snap/annual.tsv')]:
        emit(dest,files[source][0])
    emit('LICENSE',files['LICENSE'][0]);emit('PYTHON-NOTICES.txt',files['PYTHON-NOTICES.txt'][0])
    emit('COMPONENT-NOTICES.txt',b'\n\n'.join(files['notices/'+name+'-COMPONENTS-LICENSE.txt'][0]for name in GRANTS))
    emit('RUST-RUNTIME-NOTICES.html',files['notices/rust-1.95.0-COPYRIGHT-library.html'][0])
    cache=ROOT/'.cache';cache.mkdir(exist_ok=True)
    def capture(text,name):
        path=cache/(name+'-query.txt');path.write_bytes(text.encode())
        return subprocess.check_output(['cargo','run','--offline','--locked','--quiet','--bin','lifeline','--','browser',str(path)],cwd=ROOT,env=env,text=True,encoding='utf8').strip()
    cedar=files['fixtures/cedar-benefit-path.tsv'][0].decode('utf8');edited=cedar.replace('30000\t6000','30000\t10000').replace('true\ttrue','false\ttrue')
    if edited==cedar:raise ValueError('Original recovery reference edit differs')
    paths=[dict(input=text,canonical=capture(text,'path'))for text in [cedar,edited]]
    sources=[dict(input='snap-source:'+query,canonical=capture('snap-source:'+query,'source'))for query in ['2024:2025','2025:2024','2024:2024','2025:2025']]
    (cache/'path-native-results.json').write_bytes(encoded(paths));(cache/'source-results.json').write_bytes(encoded(sources))
    emit('native-examples.ndjson',b''.join(encoded(row)for row in [paths[0],*sources]))
    tag='source-'+identity['commit'];release=dict(access='private; existing authorized GitHub access required',tag=tag,base_url=SOURCE+'/releases/download/'+tag+'/',files=[dict(path=n,bytes=len(b),sha256=digest(b))for n,b in sorted(artifacts.items())])
    provenance=dict(commit=identity['commit'],tree=identity['tree'],dirty=False,rust=context['rust'],source=SOURCE,source_private=True,synthetic_task=True,official_source='USDA-FNS-SNAP-ANNUAL-2025',source_custody='snap/custody.json',runtime_dependencies_added=[])
    emit('provenance.json',encoded(provenance));emit('.nojekyll',b'')
    manifest=dict(schema='lifeline.pages-build.v1',commit=identity['commit'],tree=identity['tree'],runtime=runtime,source_artifacts=source_receipt,source_release=release,source_archive_sha256=digest(artifacts['source.tar.xz']))
    emit('build.html',guide(manifest))
    manifest['files']=[dict(path=p.relative_to(output).as_posix(),bytes=p.stat().st_size,sha256=digest(p.read_bytes()))for p in sorted(output.rglob('*'))if p.is_file()]
    emit('BUILD-MANIFEST.json',encoded(manifest))
    size=sum(p.stat().st_size for p in output.rglob('*')if p.is_file())
    if size>=5_000_000:raise ValueError('LIFELINE exceeds the original5 MB runtime budget')
    rust_build.readback(context)
    after,final=snapshot(ROOT)
    if after!=files or final!=identity:raise ValueError('Complete source changed during build')
    print(json.dumps(dict(commit=identity['commit'],tree=identity['tree'],runtime_bytes=size,source_files=len(files),source_bytes=source_receipt['source_bytes'],complete_private_source_bytes=len(artifacts['source.tar.xz']),source_access='private; not part of Pages')))


if __name__=='__main__':main()
