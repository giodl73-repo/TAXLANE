"""Offline exact Decimal derivation and two-vintage custody check. No dependencies."""
import csv
import decimal
import hashlib
import io
import json
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / 'data/foreign-assistance'
SHA = '4935f7356dc33a7911fcd4f5076eed3df053dfe711827eec45ad3952fdc1be04'


def fixture(path):
    text = path.read_text(encoding='utf-8')
    return {r['region']: (int(r['obligations_current_dollars']), int(r['disbursements_current_dollars']))
            for r in csv.DictReader(io.StringIO('\n'.join(line for line in text.splitlines() if not line.startswith('#'))), delimiter='\t')}


def verify():
    custody = json.loads((DATA / 'custody.json').read_text(encoding='utf-8'))
    raw = (DATA / custody['raw_file']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == SHA == custody['raw_sha256']
    assert len(raw) == custody['raw_bytes'] == 2423934
    rows = list(csv.DictReader(io.StringIO(raw.decode('utf-8-sig'), newline='')))
    assert len(rows) == custody['raw_rows'] == 22882
    sums = defaultdict(lambda: defaultdict(decimal.Decimal))
    for r in rows:
        if r['Fiscal Year'] == '2024' and r['Transaction Type Name'] in ('Obligations', 'Disbursements'):
            key = r['Region Name'].lower().replace(' ', '_').replace('-', '_')
            sums[key][r['Transaction Type Name']] += decimal.Decimal(r['current_amount'])
    expected = {k: (v['Obligations'], v['Disbursements']) for k, v in sums.items()}
    historical_path = ROOT / 'fixtures/official/foreignassistance-fy2024-regions.tsv'
    captured_path = ROOT / 'fixtures/official/foreignassistance-fy2024-regions-2026-10-26.tsv'
    historical, captured = fixture(historical_path), fixture(captured_path)
    assert len(captured) == len(expected) == 7
    assert expected == captured, (expected, captured)
    for path, key in [(historical_path, 'historical_fixture_sha256'), (captured_path, 'captured_fixture_sha256')]:
        assert hashlib.sha256(path.read_bytes()).hexdigest() == custody[key]
    differences = [(k, i, captured[k][i] - historical[k][i]) for k in captured for i in (0, 1) if captured[k][i] != historical[k][i]]
    assert differences == [('sub_saharan_africa', 1, -1)]
    assert custody['historical_original_recovered'] is False
    assert sum(v[0] for v in captured.values()) == 85781331374
    assert sum(v[1] for v in captured.values()) == 71576179506
    print('Source verified: 22,882 raw rows; 14 exact FY2024 regional amounts; historical delta -$1; original historical bytes unavailable.')


if __name__ == '__main__':
    verify()
