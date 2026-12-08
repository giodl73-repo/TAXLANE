"""Offline exact-body and eight-quantity verification for the admitted mini-corpus."""
from pathlib import Path
from html.parser import HTMLParser
from decimal import Decimal
import hashlib
import json

ROOT = Path(__file__).resolve().parents[1]


class Cells(HTMLParser):
    def __init__(self):
        super().__init__()
        self.rows, self.row, self.cell, self.meta = [], [], None, {}

    def handle_starttag(self, tag, attrs):
        if tag == 'meta':
            attributes = dict(attrs)
            self.meta[attributes.get('name')] = attributes.get('content')
        if tag == 'tr':
            self.row = []
        if tag in ('td', 'th'):
            self.cell = []

    def handle_data(self, text):
        if self.cell is not None:
            self.cell.append(text)

    def handle_endtag(self, tag):
        if tag in ('td', 'th') and self.cell is not None:
            self.row.append(' '.join(''.join(self.cell).split()))
            self.cell = None
        if tag == 'tr' and self.row:
            self.rows.append(self.row)


def verify():
    custody = json.loads((ROOT/'data/ssa/custody.json').read_text(encoding='utf-8'))
    raw = (ROOT/'data/ssa/highlights.html.txt').read_bytes()
    assert len(raw) == custody['bytes']
    assert hashlib.sha256(raw).hexdigest() == custody['sha256']
    parser = Cells()
    parser.feed(raw.decode('utf-8'))
    assert parser.meta['DCTERMS:dateCertified'] == '2026-04-01'
    rows = parser.rows
    def section(label, end):
        start = next(i for i, r in enumerate(rows) if r[0] == label)
        stop = next(i for i, r in enumerate(rows[start+1:], start+1) if r[0] == end)
        return rows[start+1:stop]
    monthly = section('Average monthly benefit, December 2024', 'Number of beneficiaries, December 2024')
    people = section('Number of beneficiaries, December 2024', 'Benefit payments, 2024')
    payments = section('Benefit payments, 2024', 'Administrative expenses, 2024')
    admin = section('Administrative expenses, 2024', 'Monthly federal benefit rate, effective January 2025')
    def cell(rows, label):
        found = [r[1] for r in rows if r[0] == label]
        assert len(found) == 1, (label, found)
        return found[0]
    def number(value, unit, multiplier):
        assert unit in value if unit else True
        result = Decimal(value.replace(unit, '').replace('$', '').replace(',', '').strip())*multiplier
        assert result == result.to_integral()
        return int(result)
    derived = {
        'oasdi_beneficiaries': number(cell(people, 'Old-Age, Survivors, and Disability Insurance'), 'million', 1_000_000),
        'retired_workers': number(cell(people, 'Retired workers'), 'million', 1_000_000),
        'disabled_workers': number(cell(people, 'Disabled workers'), 'million', 1_000_000),
        'benefit_payments_millions': number(cell(payments, 'Old-Age, Survivors, and Disability Insurance'), 'billion', 1000),
        'average_retired_monthly_dollars': number(cell(monthly, 'Retired workers'), '', 1),
        'average_disabled_monthly_dollars': number(cell(monthly, 'Disabled workers'), '', 1),
    }
    amounts = [r[1] for r in admin if r[0] == 'Amount']
    assert len(amounts) == 2
    derived.update(oasi_admin_millions=number(amounts[0], 'billion', 1000),
                   di_admin_millions=number(amounts[1], 'billion', 1000))
    fixture = dict(line.split('=', 1) for line in (ROOT/'fixtures/public/ssa-2025-highlights.fixture').read_text(encoding='utf-8').splitlines() if line and not line.startswith('#'))
    assert derived == {key: int(fixture[key]) for key in derived}
    assert fixture['publication_date'] == '2026-03-30'  # preserve, do not certify it
    assert ['Cost-of-living adjustment for December 2024', '2.5 percent'] in rows
    print('SSA custody verified: 8 quantities, December/calendar-year labels, COLA and distinct page/fixture dates')


if __name__ == '__main__':
    verify()
