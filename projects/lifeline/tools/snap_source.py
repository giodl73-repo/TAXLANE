"""Offline original-PDF custody and exact FY2024/FY2025 fixture verification."""
from pathlib import Path
from decimal import Decimal
import hashlib
import json
import re
import pypdf

ROOT = Path(__file__).resolve().parents[1]


def verify():
    assert pypdf.__version__ == '6.11.0', 'Install tools/requirements-source.txt'
    custody = json.loads((ROOT/'data/snap/custody.json').read_text(encoding='utf-8'))
    raw = (ROOT/'data/snap/annualsummary-7.pdf').read_bytes()
    assert len(raw) == custody['bytes']
    assert hashlib.sha256(raw).hexdigest() == custody['sha256']
    reader = pypdf.PdfReader(ROOT/'data/snap/annualsummary-7.pdf')
    assert len(reader.pages) == 1
    text = reader.pages[0].extract_text(extraction_mode='layout')
    extracted = []
    for year in (2024, 2025):
        matches = re.findall(r'^\s*'+str(year)+r'\s+([\d,]+)\s+([\d.]+)\s+([\d,.]+)\s+([\d,.]+)\s+([\d,.]+)\s*$', text, re.M)
        assert len(matches) == 1, (year, matches)
        cells = [Decimal(cell.replace(',', '')) for cell in matches[0]]
        converted = [cells[0], cells[1]*100, *[x*1000 for x in cells[2:]]]
        assert all(x == x.to_integral() for x in converted)
        extracted.append([year, *map(int, converted)])
    fixture = (ROOT/custody['fixture']).read_text(encoding='utf-8')
    expected = [list(map(int, line.split('\t'))) for line in fixture.splitlines()
                if line and not line.startswith(('#', 'fiscal_year\t'))]
    assert extracted == expected, (extracted, expected)
    assert '# source_sha256='+custody['sha256'] in fixture
    flat = ' '.join(text.split())
    for phrase in ['Data as of July 10, 2026', 'All data are subject to revision.',
                   'Represents average monthly benefits per person.',
                   'Federal share of State administrative expenses, Nutrition Education, and Employment and',
                   'Training programs.', 'Also includes other Federal costs',
                   'Millions of', 'Thousands', 'Dollars']:
        assert phrase in flat, phrase
    print('SNAP custody verified: original hash, 2 years / 10 numeric cells, units and footnotes')


if __name__ == '__main__':
    verify()
