"""Verify original ABR bytes, page-7 amounts/footnotes and rendered preview offline."""
from pathlib import Path
import hashlib
import json
import re
import pypdf

ROOT = Path(__file__).resolve().parents[1]


def verify():
    assert pypdf.__version__ == '6.11.0', 'Install tools/requirements-source.txt'
    custody = json.loads((ROOT/'data/abr/custody.json').read_text(encoding='utf-8'))
    raw = (ROOT/'data/abr/2025-abr.pdf').read_bytes()
    assert len(raw) == custody['bytes']
    assert hashlib.sha256(raw).hexdigest() == custody['sha256']
    preview = (ROOT/'data/abr/page-7.png').read_bytes()
    assert hashlib.sha256(preview).hexdigest() == custody['preview_sha256']
    reader = pypdf.PdfReader(ROOT/'data/abr/2025-abr.pdf')
    assert len(reader.pages) == 246
    text = ' '.join(reader.pages[6].extract_text().split())
    fixture = (ROOT/'fixtures/official/va-vba-abr-2025-program-scale.tsv').read_text(encoding='utf-8')
    expected = dict(line.split('\t') for line in fixture.splitlines()
                    if line and not line.startswith(('#', 'program\t')))
    labels = [('compensation', 'Compensation'), ('pension_and_burial', 'Pension and Burial'),
              ('education', 'Education'), ('insurance', 'Insurance2'),
              ('home_loan_guaranty', 'Home Loan Guaranty3'),
              ('veteran_readiness_and_employment', 'Veteran Readiness and Employment (VR&E)')]
    table = text.split('Total Program Obligat', 1)[1].split('1 This Annual Benefit Report', 1)[0]
    for key, label in labels:
        matches = re.findall(re.escape(label)+r'\s+\$([\d,]+)', table)
        assert len(matches) == 1, (key, matches)
        assert int(matches[0].replace(',', '')) == int(expected[key])
    total = re.search(r'Total\s+\$([\d,]+)', table)
    assert total and int(total[1].replace(',', '')) == 225541
    assert '# source_sha256='+custody['sha256'] in fixture
    assert '# published_total_millions=225541' in fixture
    for phrase in ['Page 7 of 246', '($millions)', 'fiscal year 2025',
                   'outlays are payments to liquidate obligations',
                   'VBA changed to reporting obligations in 2023',
                   'Includes only Veterans Insurance and Indemnities (VI&I) obligations.',
                   'Includes Housing, Liquidating, and Native American Direct Loan (NADL) obligations.']:
        assert phrase in text, phrase
    print('ABR custody verified: original/preview hashes, six program amounts, total, FY/page and three footnotes')


if __name__ == '__main__':
    verify()
