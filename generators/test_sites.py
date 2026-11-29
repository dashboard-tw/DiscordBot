import unittest
from generate_sites import generate


class StationMetadataTests(unittest.TestCase):
    def test_metadata_preserves_labels_and_county_capabilities(self):
        ids = ['climate', 'health_weather', 'marine_obs', 'tide_forecast',
               'town_forecast', 'town_forecast_week']
        api = {'paths': {}, 'components': {'schemas': {'Site': {
            'properties': {'station_id': {'description': '測站代碼'}, 'name': {'type': 'string'}}
        }}}}
        for identifier in ids:
            api['paths'][f'/datasets/{identifier}/sites'] = {'get': {
                'tags': ['測站（' + identifier + '）'],
                'parameters': [] if identifier == 'climate' else [{'in': 'query', 'name': 'county'}],
                'responses': {'200': {'content': {'application/json': {'schema': {
                    'properties': {'data': {'items': {'$ref': '#/components/schemas/Site'}}}
                }}}}},
            }}
        text = generate(api)
        self.assertIn('("climate", false, true)', text)
        self.assertIn('("marine_obs", true, true)', text)
        self.assertIn('("station_id","測站代碼","")', text)
        self.assertIn('("name","name","")', text)
        self.assertEqual(text.count('=> Some'), 6)