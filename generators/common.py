import argparse
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def arguments(description, openapi=False):
    parser = argparse.ArgumentParser(description=description)
    parser.add_argument('--catalog', type=Path, default=ROOT / 'target/dashboard-catalog.json')
    if openapi:
        parser.add_argument('--openapi', type=Path, default=ROOT / 'target/dashboard-openapi.json')
    return parser.parse_args()


def read_json(path):
    try:
        return json.loads(path.read_text(encoding='utf-8-sig'))
    except (OSError, ValueError) as error:
        raise SystemExit(f'Cannot load JSON input {path}: {error}') from error


def write_rust(outputs):
    rustfmt = shutil.which('rustfmt')
    if rustfmt is None:
        raise SystemExit('rustfmt is required; install it with rustup component add rustfmt')
    formatted = {}
    for path, text in outputs.items():
        result = subprocess.run(
            [rustfmt, '--edition', '2024', '--emit', 'stdout'],
            input=text, encoding='utf-8', capture_output=True,
        )
        if result.returncode:
            raise SystemExit(f'Cannot format {path}:\n{result.stderr}')
        formatted[path] = result.stdout
    for path, text in formatted.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding='utf-8', newline='\n')

import re

# Labels for fields whose description is only a list of codes.
NAME_LABELS = {
    'abc': '據點分級', 'event': '天氣事件', 'month': '月份', 'report_color': '報告顏色',
    'year': '年份', 'age': '年齡層','alert_type': '警戒類型', 'benchmark': '原油基準', 'body_type': '體型',
    'breakdown': '分類方式', 'category': '類別', 'class': '類別', 'direction': '方向',
    'disease': '疾病', 'issued_at': '發布時間', 'kind': '類型', 'level': '等級',
    'msg_type': '訊息類型', 'operator': '營運單位', 'period_type': '期間類型', 'sector': '部門',
    'series': '指標', 'service_type': '服務類型', 'sex': '性別', 'source': '來源',
    'station_status': '到站狀態', 'status': '狀態', 'visit_type': '就診類型',
}
HIDDEN = {'lat', 'lon', 'latitude', 'longitude', 'west', 'south', 'east', 'north', 'width', 'height'}
KINDS = {'string': 'Text', 'number': 'Number', 'integer': 'Integer', 'timestamp': 'Timestamp',
         'date-time': 'Timestamp', 'date': 'Date', 'boolean': 'Boolean'}
CODE = r'[A-Za-z0-9_+.\-]+'
ITEM = re.compile(rf'^({CODE})(?:（(.+)）| (.+))$')


def enum_values(description):
    """Return [(code, label)] when a description is a list such as `sale 買賣、rent 租賃`."""
    body = description.split('：', 1)[1] if description.count('：') == 1 else description
    items = [item.strip() for item in re.split(r'、|，|或', body) if item.strip()]
    pairs = []
    for item in items:
        match = ITEM.match(item)
        if not match:
            return []
        pairs.append((match[1], (match[2] or match[3]).strip()))
    return pairs if len(pairs) >= 2 else []


def field_label(name, description):
    description = (description or '').strip()
    if not description or description.count('：') > 1:
        return NAME_LABELS.get(name, name)
    label = description.split('：', 1)[0] if '：' in description else description
    label = re.split(r'[，（(。,；]', label, maxsplit=1)[0].strip()
    items = [item.strip() for item in re.split(r'、|或', label) if item.strip()]
    is_list = len(items) >= 2 and all(len(item) <= 5 for item in items)
    if len(label) <= 1 or is_list or re.fullmatch(r'[\x00-\x7f]+', label) \
            or (ITEM.match(label) and enum_values(description)):
        return NAME_LABELS.get(name, label or name)
    return label[:16]


def field_entry(name, description, unit='', kind='string'):
    """Rust `Field { … }` literal with a short label, cleaned unit, value kind and code labels."""
    literal = lambda value: json.dumps(value, ensure_ascii=False)
    if isinstance(kind, list):
        kind = next((k for k in kind if k != 'null'), 'string')
    rust_kind = 'Hidden' if name in HIDDEN else 'County' if name == 'county_code' \
        else KINDS.get(kind, 'Text')
    unit = re.split(r'[（(]', unit or '', maxsplit=1)[0].strip()
    values = enum_values(description or '')
    pairs = ','.join(f'({literal(code)},{literal(label)})' for code, label in values)
    label = '縣市' if rust_kind == 'County' else field_label(name, description)
    return (f'Field{{key:{literal(name)},label:{literal(label)},'
            f'unit:{literal(unit)},kind:Kind::{rust_kind},values:&[{pairs}]}}')
