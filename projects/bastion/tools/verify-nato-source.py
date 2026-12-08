"""Offline verification of ten frozen NATO cells and reporting qualifications."""
import hashlib
import importlib.metadata
import json
import re
from decimal import Decimal
from pathlib import Path
from pypdf import PdfReader

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / 'data/nato'
SHA = '701525731cae28cccc329e18116382d592feb4aa40a1264978f526d1fe0afede'


def last_share(text, label):
    matches = re.findall(r'^' + re.escape(label) + r' +(.+)$', text, re.MULTILINE)
    assert len(matches) == 1, (label, matches)
    numbers = re.findall(r'-?\d+\.\d+', matches[0])
    assert len(numbers) == 12, (label, numbers)
    value = Decimal(numbers[-1]) * 100
    assert value == value.to_integral_value()
    return int(value)


def verify():
    assert importlib.metadata.version('pypdf') == '6.11.0'
    custody = json.loads((DATA / 'custody.json').read_text(encoding='utf-8'))
    raw = (DATA / custody['raw_file']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == SHA == custody['raw_sha256']
    assert len(raw) == custody['raw_bytes'] == 4185609
    fixture = ROOT / 'fixtures/public/nato-defence-expenditure-2025.fixture'
    assert hashlib.sha256(fixture.read_bytes()).hexdigest() == custody['fixture_sha256']
    fields = dict(line.split('=', 1) for line in fixture.read_text(encoding='utf-8').splitlines() if line and not line.startswith('#'))
    reader = PdfReader(DATA / custody['raw_file'])
    assert len(reader.pages) == 17
    first = ' '.join(reader.pages[0].extract_text().split())
    assert '3 June 2025' in first and '2025 are estimates' in first
    assert 'national definitions' in first
    table3 = reader.pages[8].extract_text().split('Annual real change', 1)[0]
    assert 'Share of real GDP' in table3 and '2025e' in table3
    assert 'Based on 2021 prices' in ' '.join(table3.split())
    assert custody['gdp_price_basis'] == '2021 prices (Table 3)'
    labels = {'us':'United States','france':'France','united-kingdom':'United Kingdom','canada':'Canada','nato-europe-canada':'NATO Europe and Canada','nato-total':'NATO Total'}
    gdp = {key:last_share(table3, label) for key, label in labels.items()}
    assert gdp == custody['gdp_share_bps']
    for key, value in gdp.items():
        assert int(fields['gdp.' + key + '-bps']) == value
    p14, p15 = [reader.pages[i].extract_text() for i in (13, 14)]
    assert all('Percentage of total defence expenditure' in ' '.join(text.split()) for text in [p14,p15])
    equipment, personnel = p14.split('Personnel (b)', 1)
    infrastructure, other = p15.split('Other (d)', 1)
    categories = {key:last_share(text, 'United States') for key, text in [('equipment',equipment),('personnel',personnel),('infrastructure',infrastructure),('other',other)]}
    assert categories == custody['us_category_bps']
    for key, value in categories.items():
        assert int(fields['us.' + key + '-bps']) == value
    flat = ' '.join((p14 + p15).split())
    for phrase in ['R&D devoted to major equipment','military and civilian expenditure and pensions','NATO common infrastructure and national military construction','operations and maintenance expenditure','expenditure not allocated']:
        assert phrase in flat, phrase
    assert sum(categories.values()) == custody['category_sum_bps'] == 9999
    assert sum(categories.values()) - 10000 == custody['category_residual_bps'] == -1
    assert custody['fixture_publication_date_verified_by_pdf'] is False
    print('NATO source verified: original 17-page PDF; 6 GDP shares; 4 category shares; estimates/cutoff/denominators/footnotes; rounding -1 bps.')


if __name__ == '__main__':
    verify()
