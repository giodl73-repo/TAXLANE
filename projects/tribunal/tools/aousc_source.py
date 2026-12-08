"""Verify frozen original HTML and all sixteen existing derived caseflow cells.

No network, third-party parser, or mutable source fetch during builds.
"""
from html.parser import HTMLParser
from pathlib import Path
import hashlib
import json

ROOT = Path(__file__).resolve().parents[1]


class Cells(HTMLParser):
    def __init__(self):
        super().__init__()
        self.rows = []
        self.row = []
        self.cell = None

    def handle_starttag(self, tag, attrs):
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
    custody = json.loads((ROOT/'data/aousc/custody.json').read_text(encoding='utf-8'))
    raw = (ROOT/'data/aousc/indicators-2025.html').read_bytes()
    assert len(raw) == custody['bytes']
    assert hashlib.sha256(raw).hexdigest() == custody['sha256']
    parser = Cells()
    parser.feed(raw.decode('utf-8'))
    # Repeated Cases labels are retained in source order, not matched globally.
    flows = [r for r in parser.rows if len(r) == 8 and r[0] in (
        'Cases Filed', 'Cases Terminated', 'Cases Pending',
        'Defendants Filed', 'Defendant Terminations', 'Defendants Pending')]
    assert len(flows) == 12, flows
    segments = ['appeals', 'district_civil', 'district_criminal_defendants', 'bankruptcy']
    derived = []
    for i, segment in enumerate(segments):
        filed, terminated, pending = flows[3*i:3*i+3]
        number = lambda x: int(x.replace(',', ''))
        derived.append([segment, number(pending[3]), number(filed[4]),
                        number(terminated[4]), number(pending[4])])
    fixture = (ROOT/custody['fixture']).read_text(encoding='utf-8')
    actual = [[f[0], *map(int, f[1:])] for line in fixture.splitlines()
              if line and not line.startswith(('#', 'segment\t'))
              for f in [line.split('\t')]]
    assert actual == derived, (actual, derived)
    text = ' '.join(raw.decode('utf-8').split())
    assert 'Excludes the U.S. Court of Appeals for the Federal Circuit.' in text
    assert 'Criminal (Includes Transfers)' in text
    assert 'Ending March 31, 2016, 2021, 2024, and 2025' in text
    print('AOUSC custody verified: 4 segments, 16 count cells, dates and qualifications')


if __name__ == '__main__':
    verify()
