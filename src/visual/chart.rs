//! Dataset charts in dashboard.tw's style: county maps, ranked bars and time lines.

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use super::format::{self, Field, Kind, county_name, plain_value, row_title};
use super::levels::{self, Level, SERIES};

const CHART_FONT: &str = "Twdash Noto Sans TC";
static FONT_READY: OnceLock<Result<(), &'static str>> = OnceLock::new();

fn register_chart_font() -> Result<(), &'static str> {
    *FONT_READY.get_or_init(|| {
        plotters::style::register_font(
            CHART_FONT,
            FontStyle::Normal,
            include_bytes!("../../assets/fonts/NotoSansTC.ttf"),
        )
        .map_err(|_| "Unable to register bundled chart font")
    })
}

/// Output size; drawing happens at `SS` times this and is averaged down for smooth edges.
pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 675;
const SS: i32 = 2;

const BACKGROUND: RGBColor = RGBColor(40, 42, 44);
const TEXT: RGBColor = RGBColor(242, 242, 243);
const MUTED: RGBColor = RGBColor(160, 162, 168);
const GRID: RGBColor = RGBColor(64, 66, 70);
const INSET: RGBColor = RGBColor(52, 54, 57);
const GRID_TEXT: RGBColor = RGBColor(96, 99, 104);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartKind {
    Map,
    Bar,
    Line,
}

impl ChartKind {
    pub fn code(self) -> char {
        match self {
            Self::Map => 'm',
            Self::Bar => 'b',
            Self::Line => 'l',
        }
    }

    pub fn from_code(code: char) -> Option<Self> {
        match code {
            'm' => Some(Self::Map),
            'b' => Some(Self::Bar),
            'l' => Some(Self::Line),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Map => "縣市地圖",
            Self::Bar => "橫向長條圖",
            Self::Line => "折線圖",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Self::Map => "🗺️",
            Self::Bar => "📊",
            Self::Line => "📈",
        }
    }
}

/// What a chart can show for the current rows, and what was chosen.
#[derive(Clone, Debug)]
pub struct ChartOptions {
    pub measures: Vec<Field>,
    pub kinds: Vec<ChartKind>,
    pub measure: Field,
    pub kind: ChartKind,
}

#[derive(Clone, Debug)]
pub enum ChartData {
    /// County code and value.
    Map(Vec<(String, f64)>),
    /// Label and value, largest first.
    Bar(Vec<(String, f64)>),
    /// Series name and its (x, label, value) points in time order.
    Line(Vec<(String, Vec<(f64, String, f64)>)>),
}

#[derive(Clone, Debug)]
pub struct ChartSpec {
    pub title: String,
    pub subtitle: String,
    pub measure: String,
    pub unit: String,
    pub data: ChartData,
    pub levels: Vec<Level>,
}

/// Keys that hold numbers but are not measurements.
fn is_identifier(key: &str) -> bool {
    ["_id", "code", "_no", "year", "month", "week", "seq", "rank", "serial", "lat", "lon"]
        .iter()
        .any(|part| key.contains(part))
        || matches!(key, "id" | "day" | "width" | "height")
}

fn number(value: &Value) -> Option<f64> {
    let n = match value {
        Value::Number(n) => n.as_f64()?,
        Value::String(s) => s.trim().parse().ok()?,
        _ => return None,
    };
    n.is_finite().then_some(n)
}

/// Sortable position of a time value: timestamps, dates, `YYYY-MM` months and years.
fn time_position(value: &Value) -> Option<f64> {
    let text = value.as_str().map(str::to_owned).or_else(|| value.as_i64().map(|y| y.to_string()))?;
    let text = text.trim();
    let full = match text.len() {
        4 => format!("{text}-01-01T00:00:00+08:00"),
        7 => format!("{text}-01T00:00:00+08:00"),
        10 => format!("{text}T00:00:00+08:00"),
        _ => text.to_owned(),
    };
    format::parse_timestamp(&full).map(|t| t as f64)
}

fn time_field(fields: &[Field]) -> Option<&Field> {
    fields.iter().find(|f| matches!(f.kind, Kind::Timestamp | Kind::Date)).or_else(|| {
        fields
            .iter()
            .find(|f| matches!(f.key, "month" | "date" | "day" | "year" | "trade_date" | "period"))
    })
}

/// Averages are shown with at most one decimal; "59.43" for an AQI reads as noise.
fn one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// Picks the chart for `rows`, honouring a requested measure key and chart kind.
pub fn plan(
    title: &str,
    subtitle: &str,
    fields: &[Field],
    rows: &[Value],
    measure: Option<&str>,
    kind: Option<ChartKind>,
) -> Option<(ChartOptions, ChartSpec)> {
    let rows: Vec<&Map<String, Value>> = rows.iter().filter_map(Value::as_object).collect();
    let measures: Vec<Field> = fields
        .iter()
        .filter(|f| matches!(f.kind, Kind::Number | Kind::Integer) && !is_identifier(f.key))
        .filter(|f| rows.iter().filter(|r| r.get(f.key).and_then(number).is_some()).count() >= 1)
        .take(25)
        .copied()
        .collect();
    let chosen = measure
        .and_then(|key| measures.iter().find(|f| f.key == key))
        .or_else(|| measures.iter().find(|f| !f.unit.is_empty() || matches!(f.key, "aqi" | "uvi")))
        .or(measures.first())
        .copied()?;
    let valued: Vec<(&Map<String, Value>, f64)> = rows
        .iter()
        .filter_map(|r| r.get(chosen.key).and_then(number).map(|v| (*r, v)))
        .collect();

    let time = time_field(fields);
    // Maps and bars show one moment: the current period of a forecast, else the latest rows.
    let snapshot: Vec<(&Map<String, Value>, f64)> = match time {
        Some(time) => {
            let at = |row: &Map<String, Value>| row.get(time.key).and_then(time_position);
            let times: Vec<f64> = valued.iter().filter_map(|(r, _)| at(r)).collect();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64());
            let pick = if times.iter().any(|t| *t > now) {
                times.iter().copied().fold(f64::INFINITY, f64::min)
            } else {
                times.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            };
            valued.iter().copied().filter(|(r, _)| at(r).is_none_or(|t| t == pick)).collect()
        }
        None => valued.clone(),
    };

    let mut by_county: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for (row, value) in &snapshot {
        if let Some(code) = row.get("county_code").and_then(Value::as_str).filter(|c| county_name(c).is_some()) {
            let entry = by_county.entry(code.trim().to_owned()).or_default();
            entry.0 += value;
            entry.1 += 1;
        }
    }
    let mut series: BTreeMap<String, Vec<(f64, String, f64)>> = BTreeMap::new();
    if let Some(time) = time {
        for (row, value) in &valued {
            let Some(x) = row.get(time.key).and_then(time_position) else { continue };
            let label = row.get(time.key).and_then(|v| plain_value(&Field { unit: "", ..*time }, v)).unwrap_or_default();
            // "2026-12-07 18:00" reads as "12/07 18:00" on a crowded axis.
            let label = match label.as_bytes() {
                [_, _, _, _, b'-', _, _, b'-', _, _, b' ', ..] => format!("{}/{}", &label[5..7], &label[8..]),
                _ => label,
            };
            let mut without_time: Map<String, Value> = (*row).clone();
            without_time.remove(time.key);
            for key in ["observed_at", "starts_at", "ends_at", "updated_at", "fetched_at"] {
                without_time.remove(key);
            }
            let name = row_title(&without_time, fields).map(|(t, _)| t).unwrap_or_else(|| chosen.label.to_owned());
            series.entry(name).or_default().push((x, label, *value));
        }
    }
    let mut series: Vec<_> = series.into_iter().filter(|(_, p)| p.len() >= 3).collect();
    for (_, points) in &mut series {
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        points.dedup_by(|a, b| a.0 == b.0);
    }
    // Longest series first, then the highest latest value.
    let last = |points: &[(f64, String, f64)]| points.last().map_or(f64::NEG_INFINITY, |p| p.2);
    series.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(last(&b.1).total_cmp(&last(&a.1))));
    series.truncate(SERIES.len());

    let mut bars: Vec<(String, f64, usize)> = Vec::new();
    for (row, value) in &snapshot {
        let Some((mut label, keys)) = row_title(row, fields) else { continue };
        // A bare station number means nothing on its own; name the field it came from.
        if label.chars().all(|c| c.is_ascii_digit()) {
            if let Some(field) = keys.first().and_then(|k| fields.iter().find(|f| f.key == *k)) {
                label = format!("{} {label}", field.label);
            }
        }
        match bars.iter_mut().find(|(l, _, _)| *l == label) {
            Some(bar) => {
                bar.1 += value;
                bar.2 += 1;
            }
            None => bars.push((label, *value, 1)),
        }
    }
    let mut bars: Vec<(String, f64)> = bars.into_iter().map(|(l, sum, n)| (l, one_decimal(sum / n as f64))).collect();
    bars.sort_by(|a, b| b.1.total_cmp(&a.1));
    bars.truncate(8);

    let mut kinds = Vec::new();
    if by_county.len() >= 5 {
        kinds.push(ChartKind::Map);
    }
    if !series.is_empty() {
        kinds.push(ChartKind::Line);
    }
    if bars.len() >= 2 {
        kinds.push(ChartKind::Bar);
    }
    let kind = kind.filter(|k| kinds.contains(k)).or(kinds.first().copied())?;
    let values: Vec<f64> = match kind {
        ChartKind::Map => by_county.values().map(|(sum, n)| sum / *n as f64).collect(),
        ChartKind::Bar => bars.iter().map(|(_, v)| *v).collect(),
        ChartKind::Line => valued.iter().map(|(_, v)| *v).collect(),
    };
    let data = match kind {
        ChartKind::Map => ChartData::Map(by_county.into_iter().map(|(c, (sum, n))| (c, one_decimal(sum / n as f64))).collect()),
        ChartKind::Bar => ChartData::Bar(bars),
        ChartKind::Line => ChartData::Line(series),
    };
    let spec = ChartSpec {
        title: title.to_owned(),
        subtitle: subtitle.to_owned(),
        measure: chosen.label.to_owned(),
        unit: chosen.unit.to_owned(),
        levels: levels::scale_for(chosen.key, chosen.unit, &values),
        data,
    };
    Some((ChartOptions { measures, kinds, measure: chosen, kind }, spec))
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

type Area<'a> = DrawingArea<BitMapBackend<'a>, plotters::coord::Shift>;
type DrawResult = Result<(), Box<dyn std::error::Error>>;

fn rgb((r, g, b): (u8, u8, u8)) -> RGBColor {
    RGBColor(r, g, b)
}

fn s(v: i32) -> i32 {
    v * SS
}

fn text(area: &Area, content: &str, (x, y): (i32, i32), size: i32, color: RGBColor, pos: Pos) -> DrawResult {
    let style = TextStyle::from((CHART_FONT, f64::from(s(size)))).color(&color).pos(pos);
    area.draw(&Text::new(content.to_owned(), (s(x), s(y)), style))?;
    Ok(())
}

const LEFT: Pos = Pos { h_pos: HPos::Left, v_pos: VPos::Top };
const LEFT_CENTER: Pos = Pos { h_pos: HPos::Left, v_pos: VPos::Center };
const RIGHT_CENTER: Pos = Pos { h_pos: HPos::Right, v_pos: VPos::Center };

fn rect(area: &Area, (x0, y0): (i32, i32), (x1, y1): (i32, i32), color: RGBColor) -> DrawResult {
    area.draw(&Rectangle::new([(s(x0), s(y0)), (s(x1), s(y1))], color.filled()))?;
    Ok(())
}

fn value_text(value: f64, unit: &str) -> String {
    let v = format::format_number(value, "");
    match unit {
        "" => v,
        "%" | "°C" | "℃" => format!("{v}{unit}"),
        _ => format!("{v} {unit}"),
    }
}

// Discord shows a 1200 px chart at about 550 px, so nothing here is drawn smaller than 22 px.
const MARGIN: i32 = 48;
const TITLE_SIZE: i32 = 46;
const BODY_SIZE: i32 = 28;
const SMALL_SIZE: i32 = 23;

/// Colour key as a grid of up to three columns.
fn legend(area: &Area, levels: &[Level], (x, y): (i32, i32), width: i32) -> DrawResult {
    let columns = 3;
    let column = width / columns;
    for (i, level) in levels.iter().take(9).enumerate() {
        let cx = x + (i as i32 % columns) * column;
        let cy = y + (i as i32 / columns) * 36;
        rect(area, (cx, cy - 10), (cx + 20, cy + 10), rgb(level.color))?;
        let room = ((column - 34) / (SMALL_SIZE / 2)).max(4) as usize;
        text(area, &fit(&level.label, room), (cx + 30, cy), SMALL_SIZE, MUTED, LEFT_CENTER)?;
    }
    Ok(())
}

fn header(area: &Area, spec: &ChartSpec) -> DrawResult {
    // Full-width brackets leave a wide gap in this font; half-width ones read tighter.
    let title = spec.title.replace('（', " (").replace('）', ")");
    text(area, &fit(&title, 70), (MARGIN, 34), TITLE_SIZE, TEXT, LEFT)?;
    let measure = if spec.unit.is_empty() { spec.measure.clone() } else { format!("{} ({})", spec.measure, spec.unit) };
    let subtitle = if spec.subtitle.is_empty() { measure } else { format!("{measure}   |   {}", spec.subtitle) };
    text(area, &fit(&subtitle, 80), (MARGIN, 98), SMALL_SIZE + 2, MUTED, LEFT)?;
    text(area, "dashboard.tw", (WIDTH as i32 - MARGIN, 58), 22, GRID_TEXT, RIGHT_CENTER)?;
    Ok(())
}

pub fn render(spec: &ChartSpec) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    register_chart_font().map_err(std::io::Error::other)?;
    let (w, h) = (WIDTH as usize * SS as usize, HEIGHT as usize * SS as usize);
    let mut pixels = vec![0u8; w * h * 3];
    {
        let area = BitMapBackend::with_buffer(&mut pixels, (w as u32, h as u32)).into_drawing_area();
        area.fill(&BACKGROUND)?;
        header(&area, spec)?;
        match &spec.data {
            ChartData::Map(values) => draw_map(&area, spec, values)?,
            ChartData::Bar(items) => draw_bars(&area, spec, items)?,
            ChartData::Line(series) => draw_lines(&area, spec, series)?,
        }
        area.present()?;
    }
    encode(&downsample(&pixels, w, h))
}

fn downsample(pixels: &[u8], w: usize, h: usize) -> Vec<u8> {
    let (ow, oh, f) = (w / SS as usize, h / SS as usize, SS as usize);
    let mut out = vec![0u8; ow * oh * 3];
    for y in 0..oh {
        for x in 0..ow {
            for c in 0..3 {
                let mut sum = 0u32;
                for dy in 0..f {
                    for dx in 0..f {
                        sum += u32::from(pixels[((y * f + dy) * w + x * f + dx) * 3 + c]);
                    }
                }
                out[(y * ow + x) * 3 + c] = (sum / (f * f) as u32) as u8;
            }
        }
    }
    out
}

fn encode(pixels: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, WIDTH, HEIGHT);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    drop(writer);
    Ok(bytes)
}

// --- county map -------------------------------------------------------------

type Rings = Vec<Vec<(f64, f64)>>;

fn counties() -> &'static HashMap<String, Rings> {
    static GEO: OnceLock<HashMap<String, Rings>> = OnceLock::new();
    GEO.get_or_init(|| {
        let raw: HashMap<String, Vec<Vec<[f64; 2]>>> =
            serde_json::from_str(include_str!("../../assets/geo/counties.json")).unwrap_or_default();
        raw.into_iter()
            .map(|(code, rings)| (code, rings.into_iter().map(|r| r.into_iter().map(|[x, y]| (x, y)).collect()).collect()))
            .collect()
    })
}

/// Maps longitude/latitude into a pixel box (x, y, width, height) keeping the aspect ratio.
struct Projection {
    lon0: f64,
    lat1: f64,
    cos: f64,
    k: f64,
    x: f64,
    y: f64,
}

impl Projection {
    fn fit(bounds: (f64, f64, f64, f64), (x, y, w, h): (f64, f64, f64, f64)) -> Self {
        let (lon0, lat0, lon1, lat1) = bounds;
        let cos = ((lat0 + lat1) / 2.0).to_radians().cos();
        let span_x = ((lon1 - lon0) * cos).max(1e-9);
        let span_y = (lat1 - lat0).max(1e-9);
        let k = (w / span_x).min(h / span_y);
        Self {
            lon0,
            lat1,
            cos,
            k,
            x: x + (w - span_x * k) / 2.0,
            y: y + (h - span_y * k) / 2.0,
        }
    }

    fn point(&self, (lon, lat): (f64, f64)) -> (i32, i32) {
        let px = self.x + (lon - self.lon0) * self.cos * self.k;
        let py = self.y + (self.lat1 - lat) * self.k;
        ((px * f64::from(SS)).round() as i32, (py * f64::from(SS)).round() as i32)
    }
}

fn draw_region(area: &Area, codes: &[&str], fills: &HashMap<&str, RGBColor>, frame: (f64, f64, f64, f64)) -> DrawResult {
    let geo = counties();
    let rings: Vec<&Vec<(f64, f64)>> = codes.iter().filter_map(|c| geo.get(*c)).flatten().collect();
    if rings.is_empty() {
        return Ok(());
    }
    let mut bounds = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(lon, lat) in rings.iter().flat_map(|r| r.iter()) {
        bounds = (bounds.0.min(lon), bounds.1.min(lat), bounds.2.max(lon), bounds.3.max(lat));
    }
    let projection = Projection::fit(bounds, frame);
    for code in codes {
        let fill = fills.get(code).copied().unwrap_or(rgb(levels::EMPTY));
        for ring in geo.get(*code).into_iter().flatten() {
            let points: Vec<(i32, i32)> = ring.iter().map(|p| projection.point(*p)).collect();
            area.draw(&Polygon::new(points.clone(), fill.filled()))?;
            area.draw(&PathElement::new(points, BACKGROUND.stroke_width(SS as u32)))?;
        }
    }
    Ok(())
}

fn draw_map(area: &Area, spec: &ChartSpec, values: &[(String, f64)]) -> DrawResult {
    let fills: HashMap<&str, RGBColor> = values
        .iter()
        .filter_map(|(code, v)| levels::level_of(&spec.levels, *v).map(|l| (code.as_str(), rgb(l.color))))
        .collect();
    let main: Vec<&str> = format::COUNTIES
        .iter()
        .map(|(_, code)| *code)
        .filter(|c| !matches!(*c, "09020" | "09007"))
        .collect();
    // Left: the average, then Kinmen and Matsu in their own frames.
    let average = one_decimal(values.iter().map(|(_, v)| v).sum::<f64>() / values.len().max(1) as f64);
    text(area, "全國平均", (MARGIN, 160), SMALL_SIZE, MUTED, LEFT)?;
    text(area, &value_text(average, &spec.unit), (MARGIN, 190), 44, TEXT, LEFT)?;
    for (i, (code, name)) in [("09020", "金門"), ("09007", "連江")].iter().enumerate() {
        let top = 272 + i as i32 * 186;
        rect(area, (MARGIN, top), (MARGIN + 170, top + 170), INSET)?;
        text(area, name, (MARGIN + 14, top + 12), SMALL_SIZE, TEXT, LEFT)?;
        if let Some((_, v)) = values.iter().find(|(c, _)| c == code) {
            text(area, &value_text(*v, &spec.unit), (MARGIN + 156, top + 12), SMALL_SIZE, MUTED, Pos { h_pos: HPos::Right, v_pos: VPos::Top })?;
        }
        draw_region(area, &[code], &fills, (f64::from(MARGIN) + 20.0, f64::from(top) + 52.0, 130.0, 104.0))?;
    }
    // Centre: the main island, as large as the frame allows.
    draw_region(area, &main, &fills, (250.0, 150.0, 330.0, 505.0))?;

    // Right: the top five with bars, then the colour key.
    let (x0, x1) = (640, WIDTH as i32 - MARGIN);
    let mut ranked: Vec<_> = values.iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    text(area, "前五名", (x0, 160), SMALL_SIZE, MUTED, LEFT)?;
    let max = ranked.iter().map(|(_, v)| v.abs()).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
    for (i, (code, v)) in ranked.iter().take(5).enumerate() {
        let y = 214 + i as i32 * 66;
        let color = fills.get(code.as_str()).copied().unwrap_or(rgb(levels::EMPTY));
        text(area, county_name(code).unwrap_or(code), (x0, y), BODY_SIZE, TEXT, LEFT_CENTER)?;
        text(area, &value_text(*v, &spec.unit), (x1, y), BODY_SIZE, TEXT, RIGHT_CENTER)?;
        rect(area, (x0, y + 22), (x1, y + 30), INSET)?;
        let len = ((v.abs() / max) * f64::from(x1 - x0)).round() as i32;
        rect(area, (x0, y + 22), (x0 + len.max(4), y + 30), color)?;
    }
    legend(area, &spec.levels, (x0, 568), x1 - x0)?;
    Ok(())
}

// --- horizontal bars ----------------------------------------------------------

fn fit(label: &str, max_width: usize) -> String {
    let mut out = String::new();
    for c in label.chars() {
        if format::width(&out) + format::width(&c.to_string()) > max_width {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

fn draw_bars(area: &Area, spec: &ChartSpec, items: &[(String, f64)]) -> DrawResult {
    let (top, bottom) = (150, HEIGHT as i32 - 30);
    let longest = items.iter().map(|(l, _)| format::width(&fit(l, 20))).max().unwrap_or(4) as i32;
    let bar_x = MARGIN + longest * BODY_SIZE / 2 + 20;
    let right = WIDTH as i32 - MARGIN - 150;
    let max = items.iter().map(|(_, v)| v.abs()).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
    let row = ((bottom - top) / items.len().max(1) as i32).min(70);
    for (i, (label, value)) in items.iter().enumerate() {
        let center = top + i as i32 * row + row / 2;
        let color = levels::level_of(&spec.levels, *value).map_or(rgb(SERIES[0]), |l| rgb(l.color));
        let len = ((value.abs() / max) * f64::from(right - bar_x)).round() as i32;
        rect(area, (bar_x, center - row / 5), (bar_x + len.max(4), center + row / 5), color)?;
        text(area, &fit(label, 20), (bar_x - 20, center), BODY_SIZE, TEXT, RIGHT_CENTER)?;
        text(area, &value_text(*value, &spec.unit), (bar_x + len.max(4) + 14, center), BODY_SIZE, TEXT, LEFT_CENTER)?;
    }
    Ok(())
}

// --- lines --------------------------------------------------------------------

fn nice_step(range: f64, ticks: f64) -> f64 {
    let raw = (range / ticks).max(f64::MIN_POSITIVE);
    let magnitude = 10f64.powf(raw.log10().floor());
    let fraction = raw / magnitude;
    magnitude * if fraction <= 1.0 { 1.0 } else if fraction <= 2.0 { 2.0 } else if fraction <= 5.0 { 5.0 } else { 10.0 }
}

fn draw_lines(area: &Area, spec: &ChartSpec, series: &[(String, Vec<(f64, String, f64)>)]) -> DrawResult {
    let (left, top, right, bottom) = (MARGIN + 70, 170, WIDTH as i32 - MARGIN - 40, 520);
    let points = || series.iter().flat_map(|(_, p)| p.iter());
    let (mut x0, mut x1) = (f64::MAX, f64::MIN);
    let (mut y0, mut y1) = (f64::MAX, f64::MIN);
    for (x, _, y) in points() {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    let step = nice_step((y1 - y0).max(y1.abs() * 0.1).max(1e-9), 5.0);
    let (lo, hi) = ((y0 / step).floor() * step, ((y1 / step).ceil() * step).max((y0 / step).floor() * step + step));
    let px = |x: f64| left as f64 + (x - x0) / (x1 - x0) * f64::from(right - left);
    let py = |y: f64| bottom as f64 - (y - lo) / (hi - lo) * f64::from(bottom - top);
    let mut tick = lo;
    while tick <= hi + step / 2.0 {
        let y = py(tick).round() as i32;
        area.draw(&PathElement::new(vec![(s(left), s(y)), (s(right), s(y))], GRID.stroke_width(SS as u32)))?;
        text(area, &format::format_number(tick, ""), (left - 16, y), SMALL_SIZE, MUTED, RIGHT_CENTER)?;
        tick += step;
    }
    if let Some((_, first)) = series.first() {
        let n = first.len();
        let mut indexes = vec![0, n / 2, n.saturating_sub(1)];
        indexes.dedup();
        for (j, index) in indexes.iter().enumerate() {
            if let Some((x, label, _)) = first.get(*index) {
                // Keep the first and last labels inside the plot instead of centred off its edge.
                let h_pos = match j {
                    0 => HPos::Left,
                    _ if j == indexes.len() - 1 => HPos::Right,
                    _ => HPos::Center,
                };
                let x = px(*x).round() as i32;
                text(area, label, (x, bottom + 14), SMALL_SIZE, MUTED, Pos { h_pos, v_pos: VPos::Top })?;
            }
        }
    }
    for (i, (_, points)) in series.iter().enumerate() {
        let color = rgb(SERIES[i % SERIES.len()]);
        let path: Vec<(i32, i32)> = points
            .iter()
            .map(|(x, _, y)| ((px(*x) * f64::from(SS)).round() as i32, (py(*y) * f64::from(SS)).round() as i32))
            .collect();
        area.draw(&PathElement::new(path.clone(), color.stroke_width(3 * SS as u32)))?;
        if path.len() <= 60 {
            for p in path {
                area.draw(&Circle::new(p, 4 * SS, color.filled()))?;
            }
        }
    }
    // Legend: name and latest value, wrapping onto a second row.
    let (mut x, mut y) = (MARGIN, 596);
    for (i, (name, points)) in series.iter().enumerate() {
        let color = rgb(SERIES[i % SERIES.len()]);
        let last = points.last().map(|(_, _, v)| value_text(*v, &spec.unit)).unwrap_or_default();
        let label = format!("{} {last}", fit(name, 14));
        let width = 28 + format::width(&label) as i32 * (SMALL_SIZE + 1) / 2 + 30;
        if x + width > WIDTH as i32 - MARGIN {
            if y > 596 {
                break;
            }
            (x, y) = (MARGIN, 640);
        }
        area.draw(&Circle::new((s(x + 10), s(y)), 9 * SS, color.filled()))?;
        text(area, &label, (x + 28, y), SMALL_SIZE + 1, TEXT, LEFT_CENTER)?;
        x += width;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::visual::format::field;
    use serde_json::json;

    const FIELDS: &[Field] = &[
        field("county_code", "縣市", "", Kind::County, &[]),
        field("name", "測站", "", Kind::Text, &[]),
        field("observed_at", "觀測時間", "", Kind::Timestamp, &[]),
        field("temp_c", "氣溫", "°C", Kind::Number, &[]),
        field("station_id", "測站代碼", "", Kind::Integer, &[]),
    ];

    fn rows() -> Vec<Value> {
        format::COUNTIES
            .iter()
            .enumerate()
            .map(|(i, (name, code))| json!({"county_code": code, "name": format!("{name}站"), "temp_c": 12.0 + i as f64, "station_id": i}))
            .collect()
    }

    #[test]
    fn maps_and_bars_show_one_period_not_an_average() {
        // A forecast: the earliest (current) period wins; past data: the latest rows win.
        for (times, expected) in [(["2099-01-01T06:00:00+08:00", "2099-01-01T18:00:00+08:00"], 10.0), (["2020-01-01T06:00:00+08:00", "2020-01-01T18:00:00+08:00"], 30.0)] {
            let rows: Vec<Value> = format::COUNTIES
                .iter()
                .take(6)
                .flat_map(|(_, code)| [json!({"county_code": code, "observed_at": times[0], "temp_c": 10}), json!({"county_code": code, "observed_at": times[1], "temp_c": 30})])
                .collect();
            for kind in [ChartKind::Map, ChartKind::Bar] {
                let (_, spec) = plan("x", "", FIELDS, &rows, None, Some(kind)).unwrap();
                let values: Vec<f64> = match spec.data {
                    ChartData::Map(v) | ChartData::Bar(v) => v.into_iter().map(|(_, v)| v).collect(),
                    ChartData::Line(_) => unreachable!(),
                };
                assert!(values.iter().all(|v| *v == expected), "{kind:?} {values:?}");
            }
        }
        assert_eq!(value_text(30.0, "%"), "30%");
        assert_eq!(value_text(1200.0, "元"), "1200 元");
    }

    fn png_size(bytes: &[u8]) -> (u32, u32) {
        let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        let reader = decoder.read_info().unwrap();
        (reader.info().width, reader.info().height)
    }

    #[test]
    fn county_rows_default_to_a_map_and_can_switch_to_bars() {
        let (options, spec) = plan("氣溫", "氣象署", FIELDS, &rows(), None, None).unwrap();
        assert_eq!(options.kind, ChartKind::Map);
        assert_eq!(options.measure.key, "temp_c");
        assert_eq!(options.measures.len(), 1, "identifiers are not measures");
        assert!(options.kinds.contains(&ChartKind::Bar));
        let png = render(&spec).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(png_size(&png), (WIDTH, HEIGHT));

        let (options, spec) = plan("氣溫", "", FIELDS, &rows(), Some("temp_c"), Some(ChartKind::Bar)).unwrap();
        assert_eq!(options.kind, ChartKind::Bar);
        let ChartData::Bar(items) = &spec.data else { panic!() };
        assert_eq!(items.len(), 8, "bars stay large enough to read in Discord");
        assert!(items[0].1 >= items[1].1);
        render(&spec).unwrap();
    }

    #[test]
    fn time_rows_draw_lines() {
        let rows: Vec<Value> = (1..=6)
            .map(|d| json!({"name": "臺北", "observed_at": format!("2026-12-0{d}T10:00:00+08:00"), "temp_c": 20 + d}))
            .collect();
        let (options, spec) = plan("氣溫", "", FIELDS, &rows, None, None).unwrap();
        assert_eq!(options.kind, ChartKind::Line);
        let ChartData::Line(series) = &spec.data else { panic!() };
        assert_eq!(series[0].1.len(), 6);
        render(&spec).unwrap();
    }

    #[test]
    fn rows_without_measures_have_no_chart() {
        let rows = vec![json!({"name": "A", "station_id": 1}), json!({"name": "B", "station_id": 2})];
        assert!(plan("x", "", FIELDS, &rows, None, None).is_none());
        assert!(plan("x", "", FIELDS, &[], None, None).is_none());
    }
}
