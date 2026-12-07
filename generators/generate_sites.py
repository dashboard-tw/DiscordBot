"""Generate station-only dataset metadata from OpenAPI."""
import json
from common import ROOT, arguments, field_entry, read_json, write_rust


def generate(api):
    datasets = ['climate', 'health_weather', 'marine_obs', 'tide_forecast',
                'town_forecast', 'town_forecast_week']
    text = 'use crate::schema::{Field, Kind};\n'
    text += '/// Additional station-only datasets: (identifier, county filter, station queries).\n'
    text += 'pub const DATASETS: &[(&str, bool, bool)] = &[\n'
    metadata = []
    for dataset in datasets:
        op = api['paths'][f'/datasets/{dataset}/sites']['get']
        county = any(p['name'] == 'county' and p['in'] == 'query' for p in op.get('parameters', []))
        text += f'("{dataset}", {str(county).lower()}, true),\n'
        item = op['responses']['200']['content']['application/json']['schema']['properties']['data']['items']
        schema = api['components']['schemas'][item['$ref'].split('/')[-1]]
        fields = [field_entry(name, value.get('description', ''), '', value.get('format') or value.get('type', 'string'))
                  for name, value in schema['properties'].items()]
        title = op['tags'][0].split('（')[0]
        literal = lambda s: json.dumps(s, ensure_ascii=False)
        rows = ','.join(fields)
        metadata.append(f'"{dataset}" => Some(({literal(title)}, &[{rows}])),')
    text += '];\n'
    text += "pub type StationFields = &'static [Field];\n"
    text += "pub fn metadata(dataset: &str) -> Option<(&'static str, StationFields)> { match dataset {\n"
    text += '\n'.join(metadata) + '\n_ => None,\n} }\n'
    return text


if __name__ == '__main__':
    args = arguments('Generate additional station-only dataset metadata.', openapi=True)
    write_rust({ROOT / 'crates/twdash-core/src/models/stations.rs': generate(read_json(args.openapi))})