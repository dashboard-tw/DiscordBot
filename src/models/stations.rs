pub const DATASETS: &[(&str, bool, bool)] = &[
    ("climate", false, true),
    ("health_weather", true, true),
    ("marine_obs", true, true),
    ("tide_forecast", true, true),
    ("town_forecast", true, true),
    ("town_forecast_week", true, true),
];
pub type StationFields = &'static [(&'static str, &'static str, &'static str)];
pub fn metadata(dataset: &str) -> Option<(&'static str, StationFields)> {
    match dataset {
        "climate" => Some((
            "氣象站平年值與今年每日雨量",
            &[
                ("end_year", "統計結束年", ""),
                ("month", "月份", ""),
                ("rain_days", "雨量 0.1 毫米以上的日數（單位：天）", ""),
                ("rain_mm", "月雨量的平年值（單位：毫米）", ""),
                ("start_year", "統計起始年", ""),
                ("station_id", "測站代碼", ""),
                ("station_name", "測站名稱", ""),
                ("temp_max_c", "平均最高溫（單位：°C）", ""),
                ("temp_mean_c", "平均氣溫的平年值（單位：°C）", ""),
                ("temp_min_c", "平均最低溫（單位：°C）", ""),
            ],
        )),
        "health_weather" => Some((
            "健康氣象",
            &[
                (
                    "county_code",
                    "縣市代碼（內政部，例如 63000）。尚未標註時為空值",
                    "",
                ),
                ("geocode", "鄉鎮代碼（8 碼）", ""),
                ("lat", "緯度（WGS 84）（單位：度）", ""),
                ("lon", "經度（WGS 84）（單位：度）", ""),
                ("name", "鄉鎮市區名稱", ""),
            ],
        )),
        "marine_obs" => Some((
            "浮標站與潮位站海況監測",
            &[
                ("area", "所在海域", ""),
                (
                    "county_code",
                    "縣市代碼（內政部，例如 63000）。尚未標註時為空值",
                    "",
                ),
                ("lat", "緯度（WGS 84）（單位：度）", ""),
                ("lon", "經度（WGS 84）（單位：度）", ""),
                ("name", "測站名稱", ""),
                ("station_id", "測站代碼", ""),
            ],
        )),
        "tide_forecast" => Some((
            "潮汐預報",
            &[
                (
                    "county_code",
                    "縣市代碼（內政部，例如 63000）。尚未標註時為空值",
                    "",
                ),
                ("lat", "緯度（WGS 84）（單位：度）", ""),
                ("lon", "經度（WGS 84）（單位：度）", ""),
                ("name", "地點名稱", ""),
                ("station_id", "地點代碼", ""),
            ],
        )),
        "town_forecast" => Some((
            "鄉鎮 3 天天氣預報",
            &[
                (
                    "county_code",
                    "縣市代碼（內政部，例如 63000）。尚未標註時為空值",
                    "",
                ),
                ("geocode", "鄉鎮代碼（8 碼）", ""),
                ("lat", "緯度（WGS 84）（單位：度）", ""),
                ("lon", "經度（WGS 84）（單位：度）", ""),
                ("name", "鄉鎮市區名稱", ""),
            ],
        )),
        "town_forecast_week" => Some((
            "鄉鎮一週天氣預報",
            &[
                (
                    "county_code",
                    "縣市代碼（內政部，例如 63000）。尚未標註時為空值",
                    "",
                ),
                ("geocode", "鄉鎮代碼（8 碼）", ""),
                ("lat", "緯度（WGS 84）（單位：度）", ""),
                ("lon", "經度（WGS 84）（單位：度）", ""),
                ("name", "鄉鎮市區名稱", ""),
            ],
        )),
        _ => None,
    }
}
