"""Own the original locked Rust sources/home and remap diagnostic paths."""
import os
from pathlib import Path
import subprocess
import json
import input_custody as ic
import build_inputs as python_inputs

ROOT=Path(__file__).resolve().parents[1]

def configure(inputs,cargo_home,target):
    return _configure(inputs,cargo_home,target,False)

def existing(inputs,cargo_home,target):
    return _configure(inputs,cargo_home,target,True)

def _configure(inputs,cargo_home,target,restored):
    inputs,cargo_home=(ic.plain_path(inputs),ic.plain_path(cargo_home)) if restored else (ic.destination(inputs),ic.destination(cargo_home));target=ic.plain_path(target)
    if any(ic.overlaps(p,q) for i,p in enumerate([inputs,cargo_home,target]) for q in [inputs,cargo_home,target][i+1:]):raise ValueError('Build locations overlap')
    if any(ic.overlaps(p,ROOT) for p in [inputs,cargo_home]) or (ic.overlaps(target,ROOT) and not (target==ROOT/'target' or ROOT/'target' in target.parents)):raise ValueError('Build locations overlap protected source')
    forbidden={'RUSTC','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','CARGO_BUILD_RUSTFLAGS','CARGO_BUILD_RUSTC','CARGO_BUILD_RUSTC_WRAPPER','CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER'}
    if any(os.environ.get(k) for k in forbidden) or any(k.startswith('CARGO_TARGET_') and k.endswith('_RUSTFLAGS') and v for k,v in os.environ.items()):raise ValueError('External compiler flags/wrappers are not part of this build')
    raw=(ROOT/'cargo-inputs/inputs.zip').read_bytes();sha=(ROOT/'cargo-inputs/inputs.sha256').read_text(encoding='utf8').split()[0]
    verified=ic.verify(raw,sha,(ROOT/'Cargo.lock').read_bytes())
    if (ROOT/'CARGO-NOTICES.txt').read_bytes()!=verified['notices']:raise ValueError('Complete original Cargo grants differ')
    rust_inputs=inputs/'rust';wheel_inputs=inputs/'python'
    if not restored:
        ic.restore(verified,rust_inputs,cargo_home,[target,wheel_inputs])
        python_inputs.restore(wheel_inputs,ROOT,protected=[cargo_home,target,rust_inputs])
    before=ic.readback(verified,rust_inputs,cargo_home)
    wheel,python_manifest=python_inputs.verify_source(ROOT)
    python_inputs.readback(wheel_inputs,wheel,python_manifest)
    if {p.name for p in inputs.iterdir()}!={'rust','python'}:raise ValueError('Unexpected owned input directory')
    flags=['--remap-path-prefix='+str(ROOT)+'=/bastion/source','--remap-path-prefix='+str(target)+'=/bastion/target']
    for label in sorted(verified['packages']):flags.append('--remap-path-prefix='+str(rust_inputs/'vendor'/label)+'=/bastion/inputs/'+label)
    env=os.environ.copy();env.update(CARGO_HOME=str(cargo_home),CARGO_TARGET_DIR=str(target),CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CARGO_NET_OFFLINE='true',RUSTUP_TOOLCHAIN='1.95.0',CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags))
    rust=subprocess.check_output(['rustup','run','1.95.0','rustc','--version'],cwd=ROOT,env=env,text=True).strip()
    if not rust.startswith('rustc 1.95.0 '):raise ValueError('Original Rust toolchain required')
    binding=subprocess.check_output(['wasm-bindgen','--version'],cwd=ROOT,env=env,text=True).strip()
    if binding!='wasm-bindgen 0.2.127':raise ValueError('Original binding generator required')
    metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--offline','--all-features','--format-version','1'],cwd=ROOT,env=env))
    expected={(x['name'],x['version'],x['source']) for x in verified['manifest']['packages']}
    if {(x['name'],x['version'],x['source']) for x in metadata['packages'] if x.get('source')}!=expected:raise ValueError('Cargo package identities differ')
    for package in metadata['packages']:
        manifest=Path(package['manifest_path']).resolve()
        if package.get('source'):
            if manifest!=rust_inputs/'vendor'/(package['name']+'-'+package['version'])/'Cargo.toml':raise ValueError('Cargo used sources outside owned inputs')
        elif ROOT not in manifest.parents or package['id'] not in metadata['workspace_members']:raise ValueError('Unexpected local source override')
    return dict(inputs=inputs,rust_inputs=rust_inputs,python_inputs=wheel_inputs,wheel=wheel,python_manifest=python_manifest,cargo_home=cargo_home,target=target,verified=verified,raw=raw,before=before,env=env,rust=rust,bindings=binding,flags=flags)

def readback(context):
    if (ROOT/'cargo-inputs/inputs.zip').read_bytes()!=context['raw'] or (ROOT/'CARGO-NOTICES.txt').read_bytes()!=context['verified']['notices']:raise ValueError('Owned source inputs changed')
    if (context['cargo_home']/'config').exists():raise ValueError('Unexpected legacy Cargo configuration')
    if ic.readback(context['verified'],context['rust_inputs'],context['cargo_home'])!=context['before']:raise ValueError('Owned build inputs changed')

    raw,manifest=python_inputs.verify_source(ROOT)
    if raw!=context['wheel'] or manifest!=context['python_manifest']:raise ValueError('Original Python input changed')
    python_inputs.readback(context['python_inputs'],raw,manifest)
    if {p.name for p in context['inputs'].iterdir()}!={'rust','python'}:raise ValueError('Unexpected owned input directory')
