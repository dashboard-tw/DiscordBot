"""Simplify the county GeoJSON from dashboard.tw into assets/geo/counties.json.

Input: target/counties.geojson (https://dashboard.tw/api/v1/geo/counties.geojson).
Output: {"63000": [[[lon, lat], ...], ...], ...} with only outer rings, simplified
with Douglas-Peucker and tiny islets dropped, small enough to embed in the binary.
"""
import argparse
import json
import math
from pathlib import Path

from common import ROOT, read_json

TOLERANCE = 0.0025  # degrees, about 250 m
MIN_AREA = 0.0004   # square degrees; islets smaller than this are dropped


def area(ring):
    return abs(sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(ring, ring[1:] + ring[:1]))) / 2


def distance(point, start, end):
    (x, y), (x0, y0), (x1, y1) = point, start, end
    dx, dy = x1 - x0, y1 - y0
    if dx == dy == 0:
        return math.hypot(x - x0, y - y0)
    t = max(0, min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)))
    return math.hypot(x - x0 - t * dx, y - y0 - t * dy)


def simplify(points, tolerance):
    keep = [False] * len(points)
    keep[0] = keep[-1] = True
    stack = [(0, len(points) - 1)]
    while stack:
        first, last = stack.pop()
        index, worst = 0, 0.0
        for i in range(first + 1, last):
            d = distance(points[i], points[first], points[last])
            if d > worst:
                index, worst = i, d
        if worst > tolerance:
            keep[index] = True
            stack += [(first, index), (index, last)]
    return [p for p, k in zip(points, keep) if k]


def convert(geojson):
    counties = {}
    for feature in geojson['features']:
        geometry = feature['geometry']
        polygons = geometry['coordinates'] if geometry['type'] == 'MultiPolygon' \
            else [geometry['coordinates']]
        rings = sorted((polygon[0] for polygon in polygons), key=area, reverse=True)
        kept = []
        for i, ring in enumerate(rings):
            if i > 0 and area(ring) < MIN_AREA:
                continue
            ring = simplify(ring, TOLERANCE)
            if len(ring) >= 4:
                kept.append([[round(x, 4), round(y, 4)] for x, y in ring])
        counties[feature['properties']['code']] = kept
    return counties


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--geojson', type=Path, default=ROOT / 'target/counties.geojson')
    args = parser.parse_args()
    counties = convert(read_json(args.geojson))
    out = ROOT / 'crates/twdash-render/assets/geo/counties.json'
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(counties, separators=(',', ':')), encoding='utf-8', newline='\n')
    points = sum(len(r) for rings in counties.values() for r in rings)
    print(f'Wrote {len(counties)} counties, {points} points, {out.stat().st_size} bytes to {out}')
