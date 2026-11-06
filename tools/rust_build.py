"""Offline zero-external-package builds using an owned home and stable paths."""
import os
import subprocess
import tomllib
from custody_paths import destination, overlaps, plain_path
import build_inputs

CONFIG = b'[net]\noffline = true\n'


def configure(root, inputs, cargo_home, target):
    root, target = plain_path(root), plain_path(target)
    inputs, cargo_home = destination(inputs), destination(cargo_home)
    if (overlaps(inputs,cargo_home) or any(overlaps(p,q) for p in [inputs,cargo_home] for q in [root,target])
            or (overlaps(target,root) and not (target == root/'target' or root/'target' in target.parents))):
        raise ValueError('Build inputs/home/target/source overlap')
    forbidden = {'RUSTC','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS',
                 'CARGO_BUILD_RUSTFLAGS','CARGO_BUILD_RUSTC','CARGO_BUILD_RUSTC_WRAPPER','CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER'}
    if any(os.environ.get(k) for k in forbidden) or any(k.startswith('CARGO_TARGET_') and k.endswith('_RUSTFLAGS') and v for k,v in os.environ.items()):
        raise ValueError('External compiler flags/wrappers are not part of this owned build')
    packages = tomllib.loads((root/'Cargo.lock').read_text(encoding='utf8')).get('package', [])
    if (len(packages) != 3 or {p['name'] for p in packages} != {'lifeline','lifeline-calfresh','lifeline-program'}
            or any('source' in p or 'checksum' in p for p in packages)):
        raise ValueError('Expected the original three local packages and no external Rust inputs')
    raw, manifest = build_inputs.restore(inputs, root, protected=[cargo_home,target])
    cargo_home.mkdir(parents=True)
    (cargo_home/'config.toml').write_bytes(CONFIG)
    env = os.environ.copy()
    flags = ['--remap-path-prefix='+str(root)+'=/lifeline/source',
             '--remap-path-prefix='+str(target)+'=/lifeline/target']
    env.update(CARGO_HOME=str(cargo_home), CARGO_TARGET_DIR=str(target), CARGO_INCREMENTAL='0',
               CARGO_NET_OFFLINE='true', CARGO_BUILD_JOBS='2', CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags),
               RUSTUP_TOOLCHAIN='1.95.0')
    # rustup run without --install fails if the prerequisite toolchain is absent.
    rust = subprocess.check_output(['rustup','run','1.95.0','rustc','--version'], cwd=root, env=env, text=True).strip()
    if not rust.startswith('rustc 1.95.0 '):
        raise ValueError('Use the original pinned Rust1.95.0 toolchain')
    return dict(root=root, inputs=inputs, cargo_home=cargo_home, target=target,
                env=env, wheel=raw, manifest=manifest, rust=rust, flags=flags)


def readback(context):
    plain_path(context['cargo_home']/'config.toml')
    if (context['cargo_home']/'config.toml').read_bytes() != CONFIG or (context['cargo_home']/'config').exists():
        raise ValueError('Owned Cargo configuration changed')
    raw, manifest = build_inputs.verify_source(context['root'])
    if raw != context['wheel'] or manifest != context['manifest']:
        raise ValueError('Original owned build inputs changed')
    build_inputs.readback(context['inputs'], raw, manifest)
