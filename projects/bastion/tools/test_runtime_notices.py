"""Verify complete runtime notices fit without losing original license bytes."""
from pathlib import Path
import unittest
from runtime_notices import compact,reconstruct

ROOT=Path(__file__).resolve().parents[1]
class RuntimeNotices(unittest.TestCase):
    def test_complete_original_runtime_notice_roundtrip(self):
        raw=(ROOT/'notices/rust-1.95.0-COPYRIGHT-library.html').read_bytes();public,receipt=compact(raw)
        self.assertEqual(reconstruct(public),raw);self.assertEqual(receipt['original_blocks'],69);self.assertEqual(receipt['distinct_full_blocks'],22);self.assertEqual(receipt['identical_references'],47);self.assertLess(len(public),150000)
    def test_only_byte_identical_grants_link(self):
        first=b'<pre>Copyright A\nFull permission</pre>';other=b'<pre>Copyright B\nFull permission</pre>';raw=b'<html>'+first+b'<h2>Second component</h2>'+first+other+b'</html>';public,r=compact(raw)
        self.assertEqual(r['distinct_full_blocks'],2);self.assertEqual(reconstruct(public),raw);self.assertIn(b'<h2>Second component</h2>',public);self.assertIn(first,public);self.assertIn(other,public)
    def test_changed_full_block_and_missing_target_fail(self):
        raw=b'<pre>Full grant</pre><pre>Full grant</pre>';public,_=compact(raw)
        with self.assertRaises(ValueError):reconstruct(public.replace(b'Full grant',b'Altered grant',1))
        start=public.index(b'<p data-bastion-license=')
        with self.assertRaises(ValueError):reconstruct(public[start:])
    def test_no_input_marker_collision_or_empty_notice(self):
        for raw in [b'<p>No complete grants</p>',b'<pre>bastion-license-unsafe</pre>']:
            with self.assertRaises(ValueError):compact(raw)
    def test_complete_original_cargo_grant_text_in_original_public_notice(self):
        import input_custody as ic
        raw=(ROOT/'cargo-inputs/inputs.zip').read_bytes();v=ic.verify(raw,(ROOT/'cargo-inputs/inputs.sha256').read_text().split()[0],(ROOT/'Cargo.lock').read_bytes());notice=(ROOT/'THIRD-PARTY-LICENSES.txt').read_bytes().replace(b'\r\n',b'\n')
        for package in v['manifest']['packages']:
            for grant in package['grants']:
                self.assertIn(v['packages'][package['name']+'-'+package['version']]['files'][grant['path']][0].replace(b'\r\n',b'\n'),notice)
if __name__=='__main__':unittest.main()
