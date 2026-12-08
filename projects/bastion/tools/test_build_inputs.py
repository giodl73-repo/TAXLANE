"""Owned wheel trust and destination controls, without executing package code."""
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import build_inputs as inputs


class BuildInputs(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.raw, cls.manifest = inputs.verify_source()

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='bastion-input-controls-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def test_original_full_wheel_record_and_grant(self):
        files = inputs.wheel_files(self.raw)
        self.assertEqual(len(files), 60)
        self.assertEqual(inputs.manifest_for(self.raw), self.manifest)
        self.assertEqual(files[inputs.LICENSE], (inputs.ROOT/'PYTHON-NOTICES.txt').read_bytes())

    def test_original_hash_rejects_corruption_truncation_and_trailing(self):
        for raw in [self.raw[:-1], self.raw+b'\0', b'X'+self.raw[1:]]:
            with self.assertRaises(ValueError):
                inputs.wheel_files(raw)

    def test_new_inputs_read_back_without_executing_code(self):
        target = self.root/'new'
        with patch.object(inputs.subprocess, 'run', side_effect=AssertionError('No execution on reception')):
            inputs.restore(target)
            self.assertEqual(inputs.readback(target, self.raw, self.manifest), target/inputs.WHEEL)

    def test_existing_destination_never_changes(self):
        target = self.root/'exists'
        target.mkdir()
        (target/'owner.txt').write_bytes(b'preserve')
        with self.assertRaises(ValueError):
            inputs.restore(target)
        self.assertEqual(list(target.iterdir()), [target/'owner.txt'])
        self.assertEqual((target/'owner.txt').read_bytes(), b'preserve')

    def test_source_and_protected_target_overlaps_rejected_before_writes(self):
        for target, protected in [(inputs.ROOT/'new-input-test', ()), (self.root/'protected/new', (self.root/'protected',))]:
            with self.assertRaises(ValueError):
                inputs.restore(target, protected=protected)
            self.assertFalse(target.exists())

    def test_owned_readback_rejects_extra_code_directory_and_changed_metadata(self):
        for kind in ['extra', 'directory', 'manifest', 'wheel', 'grant']:
            target = self.root/kind
            inputs.restore(target)
            if kind == 'extra':
                (target/'extra.pth').write_bytes(b'import unsafe\n')
            elif kind == 'directory':
                (target/'nested').mkdir()
            else:
                name = {'manifest':'INPUTS.json','wheel':inputs.WHEEL,'grant':'PYTHON-NOTICES.txt'}[kind]
                (target/name).write_bytes(b'changed')
            with self.assertRaises(ValueError):
                inputs.readback(target, self.raw, self.manifest)

    def test_source_manifest_requirement_and_notice_cannot_drift(self):
        for kind in ['manifest','requirement','notice']:
            root = self.root/kind
            (root/'build-inputs').mkdir(parents=True)
            (root/'tools').mkdir()
            (root/'build-inputs'/inputs.WHEEL).write_bytes(self.raw)
            (root/'build-inputs/INPUTS.json').write_bytes(inputs.encoded(self.manifest))
            (root/'tools/requirements-source.txt').write_bytes((inputs.ROOT/'tools/requirements-source.txt').read_bytes())
            (root/'PYTHON-NOTICES.txt').write_bytes((inputs.ROOT/'PYTHON-NOTICES.txt').read_bytes())
            target = {'manifest':root/'build-inputs/INPUTS.json', 'requirement':root/'tools/requirements-source.txt','notice':root/'PYTHON-NOTICES.txt'}[kind]
            target.write_bytes(b'changed')
            with self.assertRaises((ValueError, KeyError)):
                inputs.verify_source(root)

    def test_explicit_pdf_build_uses_isolated_no_site_interpreter(self):
        target = self.root/'inputs'
        inputs.restore(target)
        with patch.object(inputs.subprocess, 'run') as execute:
            inputs.verify_pdf(target)
        args = execute.call_args.args[0]
        self.assertEqual(args[1:4], ['-I','-S','-c'])
        self.assertEqual(args[-3:], [str(target/inputs.WHEEL), str(inputs.ROOT/'tools'), str(inputs.ROOT/'tools/verify-nato-source.py')])
        self.assertTrue(execute.call_args.kwargs['check'])


if __name__ == '__main__':
    unittest.main()
