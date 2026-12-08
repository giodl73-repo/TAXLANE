"""Verify complete private source and the exact authorized public allowlist."""
import json
from pathlib import PurePosixPath
import re
import input_custody as ic
from custody_paths import digest,path_set,plain_path,strict_json
from build_guide import guide,SOURCE
import build_inputs
from runtime_notices import compact,reconstruct
from source_artifacts import GRANTS,receiver_bundle
from source_custody import encoded,verify

def require(condition,message):
    if not condition:raise ValueError(message)

def inventory(root):
    root=plain_path(root);result={};directories=[]
    for p in root.rglob('*'):
        plain_path(p);name=p.relative_to(root).as_posix()
        if p.is_file():result[name]=dict(bytes=p.stat().st_size,sha256=digest(p.read_bytes()))
        elif p.is_dir():directories.append(name)
        else:raise ValueError('Unexpected artifact node')
    path_set(list(result));expected={str(parent) for name in result for parent in PurePosixPath(name).parents if str(parent)!='.'}
    require(set(directories)==expected,'Unexpected artifact directory');return result

def local_package(site,artifacts,expected_commit):
    require(bool(re.fullmatch('[0-9a-f]{40}',expected_commit)),'Expected full source commit')
    site,artifacts=plain_path(site),plain_path(artifacts);runtime=inventory(site);private=inventory(artifacts)
    raw=(site/'BUILD-MANIFEST.json').read_bytes();m=strict_json(raw);version='runtime/'+expected_commit
    require(m['schema']=='bastion.pages-build.v1' and m['commit']==expected_commit and m['runtime']==version and raw==encoded(m),'Runtime identity differs')
    packages=['pkg/'+n for n in ['bastion_web.js','bastion_web_bg.wasm','bastion_web.d.ts','bastion_web_bg.wasm.d.ts']]
    assets=['app.js','nato.js','style.css','worker.js',*packages]
    roots={'.nojekyll','index.html','readiness-remedies.fixture','browser-missing.fixture','browser-safety.fixture','nato/def-exp-2025-701525731cae.pdf','nato/custody.json','nato/NOTICE.txt','nato/source.fixture','LICENSE','THIRD-PARTY-LICENSES.txt','PYTHON-NOTICES.txt','COMPONENT-NOTICES.txt','RUST-RUNTIME-NOTICES.html','RUST-RUNTIME-NOTICES.json','native-examples.ndjson','provenance.json','build.html','BUILD-MANIFEST.json',*assets}
    require(set(runtime)==roots|{version+'/'+n for n in assets},'Public allowlist differs; no private source promotion')
    entries={f['path']:dict(bytes=f['bytes'],sha256=f['sha256']) for f in m['files']}
    require(len(entries)==len(m['files']) and entries=={k:v for k,v in runtime.items() if k!='BUILD-MANIFEST.json'},'Runtime full hashes differ')
    require(sum(f['bytes'] for f in runtime.values())<5_000_000,'Runtime budget exceeded')
    names={'source.tar.xz','receiver.zip','SOURCE-MANIFEST.json','SOURCE-ARTIFACTS.json','LICENSE',*[n+'-COMPONENTS-LICENSE.txt' for n in GRANTS]}
    release=m['source_release'];expected={f['path']:dict(bytes=f['bytes'],sha256=f['sha256']) for f in release['files']}
    require(set(private)==names and len(expected)==len(release['files']) and private==expected,'Complete private asset hashes differ')
    tag='source-'+expected_commit;base=SOURCE+'/releases/download/'+tag+'/'
    require(release['tag']==tag and release['base_url']==base and release['access']=='private; existing authorized GitHub access required','Private access boundary differs')
    require(private['source.tar.xz']['sha256']==m['source_archive_sha256'],'Source archive identity differs')
    files,source=verify((artifacts/'source.tar.xz').read_bytes(),m['source_archive_sha256'])
    require(source['commit']==expected_commit and source['tree']==m['tree'] and (artifacts/'SOURCE-MANIFEST.json').read_bytes()==encoded(source),'Full source identity differs')
    receipt=strict_json((artifacts/'SOURCE-ARTIFACTS.json').read_bytes())
    require(receipt==m['source_artifacts'] and receipt['schema']=='bastion.private-source-artifacts.v1' and receipt['commit']==expected_commit and receipt['tree']==source['tree'] and receipt['source_files']==len(files) and receipt['source_bytes']==sum(len(b) for b,mode in files.values()),'Complete source receipt differs')
    inner={f['path']:dict(bytes=f['bytes'],sha256=f['sha256']) for f in receipt['files']};require(len(inner)==len(receipt['files']) and inner=={k:v for k,v in private.items() if k!='SOURCE-ARTIFACTS.json'},'Source asset receipt differs')
    def original(name,path):require((site/name).read_bytes()==files[path][0],'Original authorized bytes differ: '+name)
    for name,path in [('readiness-remedies.fixture','fixtures/synthetic/readiness-remedies.fixture'),('browser-missing.fixture','fixtures/synthetic/browser-missing.fixture'),('browser-safety.fixture','fixtures/synthetic/browser-safety.fixture'),('nato/def-exp-2025-701525731cae.pdf','data/nato/def-exp-2025-701525731cae.pdf'),('nato/custody.json','data/nato/custody.json'),('nato/NOTICE.txt','data/nato/NOTICE.txt'),('nato/source.fixture','fixtures/public/nato-defence-expenditure-2025.fixture'),*[(n,n) for n in ['LICENSE','THIRD-PARTY-LICENSES.txt','PYTHON-NOTICES.txt']]]:original(name,path)
    for name in assets:
        if name.startswith('pkg/'):require((site/name).read_bytes()==(site/version/name).read_bytes(),'Legacy/revision binding differs')
        else:original(name,'web/'+name);original(version+'/'+name,'web/'+name)
    index=files['web/index.html'][0].decode('utf8').replace('href="style.css"','href="'+version+'/style.css"').replace('src="app.js"','src="'+version+'/app.js"').replace('src="nato.js"','src="'+version+'/nato.js"')
    require((site/'index.html').read_bytes()==index.encode() and (site/'build.html').read_bytes()==guide(m),'Source-bound page/guide differs')
    require((site/'COMPONENT-NOTICES.txt').read_bytes()==b'\n\n'.join(files['notices/'+n+'-COMPONENTS-LICENSE.txt'][0] for n in GRANTS),'Complete helper grants differ')
    original_runtime=files['notices/rust-1.95.0-COPYRIGHT-library.html'][0]
    public_runtime,notice_receipt=compact(original_runtime)
    require((site/'RUST-RUNTIME-NOTICES.html').read_bytes()==public_runtime and (site/'RUST-RUNTIME-NOTICES.json').read_bytes()==encoded(notice_receipt) and reconstruct(public_runtime)==original_runtime,'Complete original runtime grants/reconstruction differ')
    for name in ['LICENSE',*[n+'-COMPONENTS-LICENSE.txt' for n in GRANTS]]:
        source_name=name if name=='LICENSE' else 'notices/'+name;require((artifacts/name).read_bytes()==files[source_name][0],'Private grant differs')
    require((artifacts/'receiver.zip').read_bytes()==receiver_bundle(files),'Trusted receiver bytes differ')
    capsule=files['cargo-inputs/inputs.zip'][0];owned=ic.verify(capsule,files['cargo-inputs/inputs.sha256'][0].decode().split()[0],files['Cargo.lock'][0])
    require(len(owned['packages'])==12 and sum(len(p['files']) for p in owned['packages'].values())==361 and files['CARGO-NOTICES.txt'][0]==owned['notices'],'Complete original input closure/grants differ')
    provenance=strict_json((site/'provenance.json').read_bytes());require(provenance['commit']==expected_commit and provenance['tree']==source['tree'] and provenance['dirty'] is False and provenance['source_private'] is True and provenance['source']==SOURCE and provenance['rust'].startswith('rustc 1.95.0 ') and provenance['bindings']=='wasm-bindgen 0.2.127','Build provenance differs')
    wheel=files['build-inputs/'+build_inputs.WHEEL][0];wheel_manifest=build_inputs.manifest_for(wheel)
    require(files['build-inputs/INPUTS.json'][0]==build_inputs.encoded(wheel_manifest) and files['PYTHON-NOTICES.txt'][0]==build_inputs.wheel_files(wheel)[build_inputs.LICENSE],'Complete original Python wheel/grant differs')
    require(files['tools/requirements-source.txt'][0].decode().strip()=='pypdf==6.11.0 --hash=sha256:'+build_inputs.SHA256,'Original Python requirement differs')
    public_notice=files['THIRD-PARTY-LICENSES.txt'][0].replace(b'\r\n',b'\n')
    for record in owned['manifest']['packages']:
        for grant in record['grants']:
            content=owned['packages'][record['name']+'-'+record['version']]['files'][grant['path']][0]
            require(content.replace(b'\r\n',b'\n') in public_notice,'Complete original public Cargo grant text absent')
    examples=[strict_json(line) for line in (site/'native-examples.ndjson').read_bytes().splitlines()]
    expected_inputs=[files['fixtures/synthetic/'+n+'.fixture'][0].decode('utf8') for n in ['readiness-remedies','browser-missing','browser-safety']]+['nato-source:'+v for v in ['france','united-kingdom','canada','nato-europe-canada','nato-total','none']]
    require([r['input'] for r in examples]==expected_inputs and [r['kind'] for r in examples]==['remedy']*3+['nato']*6 and all(isinstance(r['canonical'],str) and isinstance(json.loads(r['canonical']),dict) for r in examples),'Public native example input/frame allowlist differs')
    body='Complete private BASTION source for '+expected_commit+'\n\nGit tree: '+source['tree']+'\nRuntime BUILD-MANIFEST SHA256: '+digest(raw)+'\nSource artifacts (bytes/SHA256):\n'+encoded(private).decode()+'\nExisting authorized private repository access is required. No private source belongs in Pages. Original software/content/source-specific/helper/runtime grants remain. Hash identity does not validate real-world readiness or admit operational, procurement, savings, fiscal or research claims; host-enforced immutability is not claimed.\n'
    return dict(commit=expected_commit,tree=source['tree'],tag=tag,base=base,files=private,artifacts=artifacts,title='BASTION complete private source '+expected_commit,body=body,runtime_manifest_sha256=digest(raw))
