"""Compiler-input and deterministic receiver boundaries; no compiler execution."""
from pathlib import Path
import os
import tempfile
import unittest
from unittest.mock import patch
import zipfile
import io

import build_inputs
import rust_build
from source_artifacts import receiver_bundle,GRANTS


class BuildContract(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(prefix='lifeline-build-contract-')
        self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)

    def test_external_flags_wrappers_rejected_before_input_writes(self):
        for key in ['RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER','CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS']:
            with patch.dict(os.environ,{key:'external'}),self.assertRaises(ValueError):
                rust_build.configure(build_inputs.ROOT,self.root/'inputs',self.root/'home',self.root/'target')
            self.assertFalse((self.root/'inputs').exists())

    def test_source_target_and_owned_home_overlap_rejected(self):
        for inputs,home,target in [(self.root/'inputs',self.root/'inputs'/'home',self.root/'target'),
                                   (self.root/'inputs',self.root/'home',build_inputs.ROOT/'docs'/'target'),
                                   (build_inputs.ROOT/'inputs',self.root/'home',self.root/'target')]:
            with self.assertRaises(ValueError):
                rust_build.configure(build_inputs.ROOT,inputs,home,target)
            self.assertFalse((self.root/'home').exists())

    def test_owned_config_path_remap_and_final_input_readback(self):
        forbidden={k:'' for k in os.environ if k in {'RUSTC','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER'} or k.startswith('CARGO_BUILD_RUST') or (k.startswith('CARGO_TARGET_')and k.endswith('_RUSTFLAGS'))}
        with patch.dict(os.environ,forbidden),patch.object(rust_build.subprocess,'check_output',return_value='rustc 1.95.0 (fixture)\n'):
            ctx=rust_build.configure(build_inputs.ROOT,self.root/'inputs',self.root/'home',self.root/'target')
        self.assertEqual(ctx['env']['CARGO_NET_OFFLINE'],'true')
        self.assertEqual(ctx['env']['CARGO_INCREMENTAL'],'0')
        self.assertIn('=/lifeline/source',ctx['env']['CARGO_ENCODED_RUSTFLAGS'])
        rust_build.readback(ctx)
        (ctx['cargo_home']/'config.toml').write_bytes(b'[source]\n')
        with self.assertRaises(ValueError):rust_build.readback(ctx)

    def test_stored_receiver_does_not_depend_on_deflate_backend(self):
        files={name:(name.encode()+b'\n',0o100644)for name in ['tools/receive-source.py','tools/source_custody.py','tools/custody_paths.py','LICENSE',*['notices/'+n+'-COMPONENTS-LICENSE.txt'for n in GRANTS]]}
        expected=receiver_bundle(files)
        with patch('zipfile.zlib',None):self.assertEqual(receiver_bundle(files),expected)
        with zipfile.ZipFile(io.BytesIO(expected))as z:
            self.assertEqual(z.namelist(),sorted(files))
            for entry in z.infolist():
                self.assertEqual(entry.compress_type,zipfile.ZIP_STORED)
                self.assertEqual(entry.date_time,(1980,1,1,0,0,0))
                self.assertEqual(z.read(entry),files[entry.filename][0])


if __name__=='__main__':unittest.main()
