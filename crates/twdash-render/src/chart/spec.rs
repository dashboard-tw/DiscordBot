//! What a chart shows: kind, measure options and the data to draw.

use crate::format::Field;
use crate::levels::Level;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
}

/// What a chart can show for the current rows, and what was chosen.
#[derive(Clone, Debug)]
pub struct ChartOptions {
    pub measures: Vec<Field>,
    pub kinds: Vec<ChartKind>,
    pub measure: Field,
    pub kind: ChartKind,
}

/// One point of a line series: its x position, its axis label and its value.
pub type Point = (f64, String, f64);

/// A named line series.
pub type Series = (String, Vec<Point>);

#[derive(Clone, Debug)]
pub enum ChartData {
    /// County code and value.
    Map(Vec<(String, f64)>),
    /// Label and value, largest first.
    Bar(Vec<(String, f64)>),
    /// Series name and its (x, label, value) points in time order.
    Line(Vec<Series>),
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
