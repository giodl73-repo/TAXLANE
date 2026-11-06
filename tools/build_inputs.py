"""Own the original pure Python verifier wheel without installing or fetching code.

Reception/verification uses the standard library only. Source verification is an
explicit separate execution step, isolated from user/system site packages.
"""
import argparse
import base64
import csv
import hashlib
import io
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import zipfile

from custody_paths import destination, digest, overlaps, path_set, plain_path, strict_json

ROOT = Path(__file__).resolve().parents[1]
WHEEL = 'pypdf-6.11.0-py3-none-any.whl'
SHA256 = '769394d5756d5b304c9b6bef88b54b1816b328e7e6fc9254e625529a15ed4ab8'
RECORD = 'pypdf-6.11.0.dist-info/RECORD'
LICENSE = 'pypdf-6.11.0.dist-info/licenses/LICENSE'


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(',', ':'))+'\n').encode()


def wheel_files(raw):
    if len(raw) > 1_000_000 or digest(raw) != SHA256:
        raise ValueError('Original Python wheel size/hash differs')
    with zipfile.ZipFile(io.BytesIO(raw)) as wheel:
        entries = wheel.infolist()
        names = [e.filename for e in entries]
        path_set(names)
        if (len(entries) != 60 or len(set(names)) != len(names)
                or sum(e.file_size for e in entries) > 4_000_000
                or any(e.is_dir() or e.flag_bits & 1
                       or stat.S_IFMT(e.external_attr >> 16) not in (0, stat.S_IFREG)
                       for e in entries)):
            raise ValueError('Unsupported original Python wheel entries')
        files = {e.filename:wheel.read(e) for e in entries}
    records = list(csv.reader(io.StringIO(files[RECORD].decode('utf8'))))
    if len(records) != len(files) or len({r[0] for r in records}) != len(files):
        raise ValueError('Wheel RECORD inventory differs')
    for row in records:
        if len(row) != 3 or row[0] not in files:
            raise ValueError('Unexpected wheel RECORD entry')
        name, checksum, size = row
        if name == RECORD:
            if checksum or size:
                raise ValueError('Unexpected RECORD self hash')
        else:
            expected = 'sha256='+base64.urlsafe_b64encode(hashlib.sha256(files[name]).digest()).decode().rstrip('=')
            if checksum != expected or size != str(len(files[name])):
                raise ValueError('Original wheel RECORD hash/size differs')
    if not files[LICENSE] or b'BSD' not in files['pypdf-6.11.0.dist-info/METADATA']:
        raise ValueError('Original Python grant is absent')
    return files


def manifest_for(raw):
    files = wheel_files(raw)
    return dict(schema='bastion.owned-python-inputs.v1', python='CPython3.12+',
                rust_external_packages=12, wheel=dict(path=WHEEL, bytes=len(raw), sha256=SHA256),
                members=[dict(path=n, bytes=len(b), sha256=digest(b)) for n,b in sorted(files.items())],
                notice=dict(path=LICENSE, bytes=len(files[LICENSE]), sha256=digest(files[LICENSE])),
                scope='Original pure build-only pypdf6.11.0; no optional extras or pre3.11 dependencies. Not a browser dependency or package installer.')


def verify_source(root=ROOT):
    root = plain_path(root)
    raw = (root/'build-inputs'/WHEEL).read_bytes()
    manifest = manifest_for(raw)
    if strict_json((root/'build-inputs/INPUTS.json').read_bytes()) != manifest:
        raise ValueError('Original Python input manifest differs')
    if (root/'tools/requirements-source.txt').read_text(encoding='utf8').strip() != 'pypdf==6.11.0 --hash=sha256:'+SHA256:
        raise ValueError('Original source verifier requirement differs')
    if (root/'PYTHON-NOTICES.txt').read_bytes() != wheel_files(raw)[LICENSE]:
        raise ValueError('Complete original Python grant differs')
    return raw, manifest


def expected_files(raw, manifest):
    return {WHEEL:raw, 'INPUTS.json':encoded(manifest), 'PYTHON-NOTICES.txt':wheel_files(raw)[LICENSE]}


def readback(inputs, raw, manifest):
    inputs = plain_path(inputs)
    actual = {}
    for p in inputs.rglob('*'):
        plain_path(p)
        if not p.is_file():
            raise ValueError('Unexpected node/directory in flat owned build inputs')
        actual[p.name] = p.read_bytes()
    if actual != expected_files(raw, manifest):
        raise ValueError('Owned complete wheel/manifest/grant readback differs')
    return inputs/WHEEL


def restore(inputs, root=ROOT, protected=()):
    root = plain_path(root)
    raw, manifest = verify_source(root)
    inputs = destination(inputs)
    protected = [root, root/'target', *[plain_path(p) for p in protected]]
    if os.environ.get('CARGO_TARGET_DIR'):
        protected.append(plain_path(os.environ['CARGO_TARGET_DIR']))
    if any(overlaps(inputs,p) for p in protected):
        raise ValueError('Python input destination overlaps source/output/target')
    inputs.mkdir(parents=True)
    for name, data in expected_files(raw, manifest).items():
        with (inputs/name).open('xb') as stream:
            stream.write(data)
    readback(inputs, raw, manifest)
    return raw, manifest


def verify_pdf(inputs, root=ROOT):
    root = plain_path(root)
    raw, manifest = verify_source(root)
    wheel = readback(inputs, raw, manifest)
    if sys.version_info < (3,12):
        raise ValueError('Source verifier needs CPython3.12+')
    # An isolated interpreter excludes PYTHONPATH, user/system site packages
    # (-S) and the current directory. Only the verified wheel and source tools
    # are added. Importing the original source verifier is the explicit build step.
    code = ('import sys,runpy;sys.path[:0]=sys.argv[1:3];import pypdf;'
            'assert pypdf.__version__=="6.11.0";'
            'assert pypdf.__file__.startswith(sys.argv[1]);'
            'runpy.run_path(sys.argv[3],run_name="__main__")')
    subprocess.run([sys.executable, '-I', '-S', '-c', code, str(wheel), str(root/'tools'),
                    str(root/'tools/verify-nato-source.py')], check=True, cwd=root)
    readback(inputs, raw, manifest)
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--inputs', type=Path, required=True)
    parser.add_argument('--readback', action='store_true')
    parser.add_argument('--verify-pdf', action='store_true')
    args = parser.parse_args()
    raw, manifest = verify_source()
    if args.readback:
        readback(args.inputs, raw, manifest)
    else:
        restore(args.inputs)
    if args.verify_pdf:
        verify_pdf(args.inputs)
    print(json.dumps(dict(wheel_sha256=SHA256, original_wheel_files=len(manifest['members']),
                          complete_grant=True, source_pdf_verified=args.verify_pdf)))


if __name__ == '__main__':
    main()
