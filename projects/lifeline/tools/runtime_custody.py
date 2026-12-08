"""Verify the exact public allowlist and complete separate private source assets."""
import json
from pathlib import PurePosixPath
import re
import tomllib

import build_inputs
from custody_paths import digest,path_set,plain_path,strict_json
from pages_builder import guide,SOURCE
from source_artifacts import GRANTS,receiver_bundle
from source_custody import encoded,verify


def require(condition,message):
    if not condition:raise ValueError(message)


def inventory(root):
    root=plain_path(root)
    result={}
    directories=[]
    for p in root.rglob('*'):
        plain_path(p)
        name=p.relative_to(root).as_posix()
        if p.is_file():result[name]=dict(bytes=p.stat().st_size,sha256=digest(p.read_bytes()))
        elif p.is_dir():directories.append(name)
        else:raise ValueError('Unexpected artifact node')
    path_set(list(result))
    expected={str(parent)for name in result for parent in PurePosixPath(name).parents if str(parent)!='.'}
    require(set(directories)==expected,'Unexpected artifact directory')
    return result


def local_package(site,artifacts,expected_commit):
    require(bool(re.fullmatch('[0-9a-f]{40}',expected_commit)),'Expected full source commit')
    site,artifacts=plain_path(site),plain_path(artifacts)
    runtime=inventory(site);private=inventory(artifacts)
    manifest_raw=(site/'BUILD-MANIFEST.json').read_bytes();manifest=strict_json(manifest_raw)
    require(manifest['schema']=='lifeline.pages-build.v1'and manifest['commit']==expected_commit,'Runtime/source identity differs')
    require(manifest_raw==encoded(manifest),'Noncanonical runtime manifest')
    version='runtime/'+expected_commit
    root_files={'.nojekyll','app.js','cedar.tsv','index.html','LICENSE','provenance.json','source.js','style.css','worker.js','pkg/lifeline.wasm','snap/annual.tsv','snap/annualsummary-7.pdf','snap/custody.json','PYTHON-NOTICES.txt','COMPONENT-NOTICES.txt','RUST-RUNTIME-NOTICES.html','native-examples.ndjson','build.html','BUILD-MANIFEST.json'}
    allowed=root_files|{version+'/'+p for p in ['app.js','source.js','style.css','worker.js','pkg/lifeline.wasm']}
    require(manifest['runtime']==version and set(runtime)==allowed,'Public runtime allowlist differs; no private-source promotion')
    entries={f['path']:dict(bytes=f['bytes'],sha256=f['sha256'])for f in manifest['files']}
    require(len(entries)==len(manifest['files'])and entries=={k:v for k,v in runtime.items()if k!='BUILD-MANIFEST.json'},'Complete runtime hashes differ')
    require(sum(r['bytes']for r in runtime.values())<5_000_000,'Original runtime budget exceeded')
    names={'source.tar.xz','receiver.zip','SOURCE-MANIFEST.json','SOURCE-ARTIFACTS.json','LICENSE',*[n+'-COMPONENTS-LICENSE.txt'for n in GRANTS]}
    release=manifest['source_release'];expected={f['path']:dict(bytes=f['bytes'],sha256=f['sha256'])for f in release['files']}
    require(set(private)==names and len(expected)==len(release['files'])and private==expected,'Complete separate private artifact hashes differ')
    tag='source-'+expected_commit;base=SOURCE+'/releases/download/'+tag+'/'
    require(release['tag']==tag and release['base_url']==base and release['access']=='private; existing authorized GitHub access required','Private publication boundary differs')
    require(private['source.tar.xz']['sha256']==manifest['source_archive_sha256'],'Source archive identity differs')
    files,source=verify((artifacts/'source.tar.xz').read_bytes(),manifest['source_archive_sha256'])
    require(source['commit']==expected_commit and source['tree']==manifest['tree'],'Full Git commit/tree differs')
    require((artifacts/'SOURCE-MANIFEST.json').read_bytes()==encoded(source),'Complete source manifest differs')
    receipt=strict_json((artifacts/'SOURCE-ARTIFACTS.json').read_bytes())
    require(receipt==manifest['source_artifacts']and receipt['schema']=='lifeline.private-source-artifacts.v1'and receipt['commit']==expected_commit and receipt['tree']==source['tree']and receipt['source_files']==len(files)and receipt['source_bytes']==sum(len(b)for b,m in files.values()),'Private source receipt differs')
    inner={f['path']:dict(bytes=f['bytes'],sha256=f['sha256'])for f in receipt['files']}
    require(len(inner)==len(receipt['files'])and inner=={k:v for k,v in private.items()if k!='SOURCE-ARTIFACTS.json'},'Private source receipt inventory differs')
    def original(name,path):require((site/name).read_bytes()==files[path][0],'Original authorized bytes differ: '+name)
    for name,path in [('cedar.tsv','fixtures/cedar-benefit-path.tsv'),('snap/annual.tsv','fixtures/official/usda-fns-snap-2024-2025.tsv'),('snap/annualsummary-7.pdf','data/snap/annualsummary-7.pdf'),('snap/custody.json','data/snap/custody.json'),('LICENSE','LICENSE'),('PYTHON-NOTICES.txt','PYTHON-NOTICES.txt')]:original(name,path)
    for name in ['app.js','source.js','style.css','worker.js']:
        original(name,'web/'+name);original(version+'/'+name,'web/'+name)
    require((site/'pkg/lifeline.wasm').read_bytes()==(site/version/'pkg/lifeline.wasm').read_bytes(),'Stable/versioned module differs')
    index=files['web/index.html'][0].decode().replace('href="style.css"','href="'+version+'/style.css"').replace('src="app.js"','src="'+version+'/app.js"').replace('src="source.js"','src="'+version+'/source.js"').replace('@@SOURCE_BASE@@',base).encode()
    require((site/'index.html').read_bytes()==index and (site/'build.html').read_bytes()==guide(manifest),'Source-bound index/guide differs')
    require((site/'COMPONENT-NOTICES.txt').read_bytes()==b'\n\n'.join(files['notices/'+n+'-COMPONENTS-LICENSE.txt'][0]for n in GRANTS),'Complete helper grants differ')
    std=strict_json(files['notices/RUNTIME-NOTICES.json'][0]);notice=files['notices/'+std['file']][0]
    require(std['toolchain']=='1.95.0'and len(notice)==std['bytes']and digest(notice)==std['sha256']and(site/'RUST-RUNTIME-NOTICES.html').read_bytes()==notice,'Complete original Rust runtime grants differ')
    for name in ['LICENSE',*[n+'-COMPONENTS-LICENSE.txt'for n in GRANTS]]:
        source_name=name if name=='LICENSE'else'notices/'+name
        require((artifacts/name).read_bytes()==files[source_name][0],'Private source/helper grant differs')
    require((artifacts/'receiver.zip').read_bytes()==receiver_bundle(files),'Complete trusted receiver wire differs')
    wheel=files['build-inputs/'+build_inputs.WHEEL][0];owned=build_inputs.manifest_for(wheel)
    require(files['build-inputs/INPUTS.json'][0]==encoded(owned)and files['PYTHON-NOTICES.txt'][0]==build_inputs.wheel_files(wheel)[build_inputs.LICENSE],'Complete original Python input/grant differs')
    require(files['tools/requirements-source.txt'][0].decode().strip()=='pypdf==6.11.0 --hash=sha256:'+build_inputs.SHA256,'Original Python requirement differs')
    packages=tomllib.loads(files['Cargo.lock'][0].decode())['package']
    require(len(packages)==3 and {p['name']for p in packages}=={'lifeline','lifeline-calfresh','lifeline-program'}and all('source'not in p for p in packages),'Original zero-external-package lock differs')
    provenance=strict_json((site/'provenance.json').read_bytes())
    require(provenance['commit']==expected_commit and provenance['tree']==source['tree']and provenance['dirty']is False and provenance['source']==SOURCE and provenance['source_private']is True and provenance['rust'].startswith('rustc 1.95.0 '),'Runtime provenance differs')
    examples=[json.loads(row)for row in(site/'native-examples.ndjson').read_bytes().splitlines()]
    require([row['input']for row in examples]==[files['fixtures/cedar-benefit-path.tsv'][0].decode(),*['snap-source:'+q for q in ['2024:2025','2025:2024','2024:2024','2025:2025']]],'Native example input allowlist differs')
    require(all(isinstance(row['canonical'],str)and isinstance(json.loads(row['canonical']),dict)for row in examples),'Native example frame is incomplete')
    body='Complete private LIFELINE source for '+expected_commit+'\n\nGit tree: '+source['tree']+'\nRuntime BUILD-MANIFEST SHA256: '+digest(manifest_raw)+'\nSource artifacts (bytes/SHA256):\n'+encoded(private).decode()+'\nExisting authorized private repository access is required. No private source belongs in Pages. Original software/content/source-specific/helper/runtime grants remain. Hash identity does not admit eligibility, savings or fiscal/research claims; host-enforced immutability is not claimed.\n'
    return dict(commit=expected_commit,tree=source['tree'],tag=tag,base=base,files=private,artifacts=artifacts,title='LIFELINE complete private source '+expected_commit,body=body,runtime_manifest_sha256=digest(manifest_raw))
