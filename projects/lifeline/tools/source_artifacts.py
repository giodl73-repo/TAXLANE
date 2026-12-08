"""Package complete private source separately from the authorized public runtime."""
import io
import zipfile
from custody_paths import destination, digest
from source_custody import archive, encoded, snapshot, verify

GRANTS = ['TAXLANE','LATTICE','WITNESS','TERRAIN']


def receiver_bundle(files):
    selected = {name:files[name][0] for name in ['tools/receive-source.py','tools/source_custody.py','tools/custody_paths.py','LICENSE']}
    selected.update({'notices/'+name+'-COMPONENTS-LICENSE.txt':files['notices/'+name+'-COMPONENTS-LICENSE.txt'][0] for name in GRANTS})
    data = io.BytesIO()
    with zipfile.ZipFile(data,'w') as bundle:
        for name,value in sorted(selected.items()):
            info = zipfile.ZipInfo(name,(1980,1,1,0,0,0))
            info.create_system=3;info.external_attr=0o100644<<16;info.compress_type=zipfile.ZIP_STORED
            bundle.writestr(info,value)
    return data.getvalue()


def package(root, output):
    output = destination(output)
    files, manifest = snapshot(root)
    raw = archive(files,manifest)
    checked, identity = verify(raw,digest(raw))
    if checked != files or identity != manifest:
        raise ValueError('Complete source replay differs before packaging')
    artifacts = {'source.tar.xz':raw,'receiver.zip':receiver_bundle(files),
                 'SOURCE-MANIFEST.json':encoded(manifest),'LICENSE':files['LICENSE'][0]}
    artifacts.update({name+'-COMPONENTS-LICENSE.txt':files['notices/'+name+'-COMPONENTS-LICENSE.txt'][0] for name in GRANTS})
    receipt = dict(schema='lifeline.private-source-artifacts.v1', commit=manifest['commit'], tree=manifest['tree'],
                   source_files=len(files), source_bytes=sum(len(b) for b,m in files.values()),
                   access='Existing authorized private repository access required; never place this directory in Pages',
                   files=[dict(path=n,bytes=len(b),sha256=digest(b)) for n,b in sorted(artifacts.items())])
    artifacts['SOURCE-ARTIFACTS.json'] = encoded(receipt)
    output.mkdir(parents=True)
    for name,value in artifacts.items():
        with (output/name).open('xb') as stream:stream.write(value)
    return files,manifest,receipt,artifacts
