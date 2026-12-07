//! Colour scales for maps and bars, following dashboard.tw's legends.

#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub min: f64,
    pub label: String,
    pub color: (u8, u8, u8),
}

const fn hex(value: u32) -> (u8, u8, u8) {
    ((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// Default sequential palette (dashboard.tw `N`).
pub const BLUE: [(u8, u8, u8); 4] = [hex(0x9ba8ee), hex(0x7385e0), hex(0x5468cd), hex(0x3f52b7)];
const COLD: [(u8, u8, u8); 3] = [hex(0x2f5f9e), hex(0x4f86c6), hex(0x8fb5dc)];
const WARM: [(u8, u8, u8); 3] = [hex(0xeda36a), hex(0xdc6a3c), hex(0xb03a22)];
const TEAL: [(u8, u8, u8); 4] = [hex(0x55bfb3), hex(0x37a69a), hex(0x0d8d82), hex(0x00756b)];
const NEUTRAL: (u8, u8, u8) = hex(0xb9b4ab);
pub const EMPTY: (u8, u8, u8) = hex(0x4a4c4f);

/// Distinct series colours (dashboard.tw `J`).
pub const SERIES: [(u8, u8, u8); 6] = [
    hex(0x14b8a6),
    hex(0x3b82f6),
    hex(0xf59e0b),
    hex(0x8b5cf6),
    hex(0xec4899),
    hex(0x84cc16),
];

fn levels(items: &[(f64, &str, u32)]) -> Vec<Level> {
    items
        .iter()
        .map(|&(min, label, color)| Level {
            min,
            label: label.to_owned(),
            color: hex(color),
        })
        .collect()
}

fn aqi() -> Vec<Level> {
    levels(&[
        (0.0, "良好", 0x009865),
        (51.0, "普通", 0xfffb26),
        (101.0, "對敏感族群不健康", 0xff9835),
        (151.0, "對所有族群不健康", 0xca0034),
        (201.0, "非常不健康", 0x670099),
        (301.0, "危害", 0x7e0123),
    ])
}

fn uvi() -> Vec<Level> {
    levels(&[
        (0.0, "低量（0–2）", 0x289500),
        (3.0, "中量（3–5）", 0xf7e400),
        (6.0, "高量（6–7）", 0xf85900),
        (8.0, "過量（8–10）", 0xd8001d),
        (11.0, "危險（11 以上）", 0x6b49c8),
    ])
}

fn temperature() -> Vec<Level> {
    let mut out = vec![
        Level {
            min: f64::NEG_INFINITY,
            label: "10 以下".into(),
            color: COLD[0],
        },
        Level {
            min: 10.0,
            label: "10–15".into(),
            color: COLD[1],
        },
        Level {
            min: 15.0,
            label: "15–20".into(),
            color: COLD[2],
        },
        Level {
            min: 20.0,
            label: "20–25".into(),
            color: NEUTRAL,
        },
    ];
    for (i, (min, label)) in [(25.0, "25–30"), (30.0, "30–35"), (35.0, "35 以上")]
        .iter()
        .enumerate()
    {
        out.push(Level {
            min: *min,
            label: (*label).into(),
            color: WARM[i],
        });
    }
    out
}

fn percent(colors: [(u8, u8, u8); 4], empty: (u8, u8, u8)) -> Vec<Level> {
    vec![
        Level {
            min: 0.0,
            label: "30% 以下".into(),
            color: empty,
        },
        Level {
            min: 30.0,
            label: "30–50%".into(),
            color: colors[0],
        },
        Level {
            min: 50.0,
            label: "50–70%".into(),
            color: colors[1],
        },
        Level {
            min: 70.0,
            label: "70–90%".into(),
            color: colors[2],
        },
        Level {
            min: 90.0,
            label: "90% 以上".into(),
            color: colors[3],
        },
    ]
}

/// dashboard.tw's `I`: round to two significant digits.
fn nice(value: f64) -> f64 {
    if value <= 0.0 {
        return value.round();
    }
    let step = 10f64.powf(value.log10().floor() - 1.0);
    (value / step).round() * step
}

fn number(value: f64) -> String {
    crate::format::format_number(value, "")
}

/// Quartile breaks, as dashboard.tw draws counts and amounts it has no fixed scale for.
pub fn quantiles(values: &[f64], unit: &str) -> Vec<Level> {
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    sorted.sort_by(f64::total_cmp);
    let Some((&low, &high)) = sorted.first().zip(sorted.last()) else {
        return Vec::new();
    };
    let at = |q: f64| sorted[(q * (sorted.len() - 1) as f64).round() as usize];
    let mut breaks: Vec<f64> = Vec::new();
    for q in [0.25, 0.5, 0.75] {
        let b = nice(at(q));
        if b > low && !breaks.contains(&b) {
            breaks.push(b);
        }
    }
    if breaks.is_empty() && high > low {
        breaks.push(high);
    }
    let unit = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    if breaks.is_empty() {
        return vec![Level {
            min: f64::NEG_INFINITY,
            label: format!("{}{unit}", number(low)),
            color: BLUE[1],
        }];
    }
    let colors: Vec<_> = match breaks.len() {
        1 => vec![BLUE[0], BLUE[3]],
        2 => vec![BLUE[0], BLUE[1], BLUE[3]],
        _ => BLUE.to_vec(),
    };
    let mut out = vec![Level {
        min: f64::NEG_INFINITY,
        label: format!("未滿 {}{unit}", number(breaks[0])),
        color: colors[0],
    }];
    for (i, b) in breaks.iter().enumerate() {
        let label = match breaks.get(i + 1) {
            Some(next) => format!("{}–{}{unit}", number(*b), number(*next)),
            None => format!("{}{unit} 以上", number(*b)),
        };
        out.push(Level {
            min: *b,
            label,
            color: colors[i + 1],
        });
    }
    out
}

/// The scale for a measure, chosen by its key and unit like dashboard.tw's `W`.
pub fn scale_for(key: &str, unit: &str, values: &[f64]) -> Vec<Level> {
    if key.contains("aqi") {
        aqi()
    } else if key == "uvi" {
        uvi()
    } else if unit == "°C" || key.ends_with("temp_c") || key == "temp_c" {
        temperature()
    } else if key == "rain_chance_pct" {
        percent(TEAL, EMPTY)
    } else if key == "storage_pct" {
        percent(
            [hex(0xdbeafe), hex(0x93c5fd), hex(0x3b82f6), hex(0x1d4ed8)],
            hex(0xeff6ff),
        )
    } else {
        quantiles(values, unit)
    }
}

pub fn level_of(levels: &[Level], value: f64) -> Option<&Level> {
    levels
        .iter()
        .rev()
        .find(|l| value >= l.min)
        .or(levels.first())
}

/// Text colour that stays readable on `background`.
pub fn ink(background: (u8, u8, u8)) -> (u8, u8, u8) {
    let (r, g, b) = background;
    let luma = 0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64;
    if luma > 150.0 {
        hex(0x1c1917)
    } else {
        (255, 255, 255)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantile_breaks_are_rounded_and_increasing() {
        let values: Vec<f64> = (1..=100).map(f64::from).collect();
        let levels = quantiles(&values, "家");
        let mins: Vec<_> = levels.iter().skip(1).map(|l| l.min).collect();
        assert_eq!(mins, [26.0, 51.0, 75.0]);
        assert_eq!(levels[0].label, "未滿 26 家");
        assert_eq!(levels[3].label, "75 家 以上");
        assert!(quantiles(&[], "").is_empty());
        assert_eq!(quantiles(&[5.0, 5.0], "").len(), 1);
    }

    #[test]
    fn named_scales_follow_the_measure() {
        assert_eq!(
            level_of(&scale_for("aqi", "", &[]), 120.0).unwrap().label,
            "對敏感族群不健康"
        );
        assert_eq!(
            level_of(&scale_for("uvi", "", &[]), 7.0).unwrap().label,
            "高量（6–7）"
        );
        assert_eq!(
            level_of(&scale_for("temp_c", "°C", &[]), 3.0)
                .unwrap()
                .label,
            "10 以下"
        );
        assert_eq!(ink(hex(0xfffb26)), hex(0x1c1917));
        assert_eq!(ink(hex(0x3f52b7)), (255, 255, 255));
    }
}
