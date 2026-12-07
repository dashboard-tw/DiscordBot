#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerOutage {
    pub area: Option<String>,
    pub county_code: Option<String>,
    pub district: Option<String>,
    pub expected_restore: Option<String>,
    pub households: Option<i64>,
    pub info: Option<String>,
    pub observed_at: Option<String>,
    pub seq: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WaterOutage {
    pub area: Option<String>,
    pub case_id: Option<String>,
    pub county_code: Option<String>,
    pub daily_from: Option<String>,
    pub daily_to: Option<String>,
    pub district: Option<String>,
    pub ends_at: Option<String>,
    pub first_seen_at: Option<String>,
    pub households: Option<i64>,
    pub kind: Option<String>,
    pub last_seen_at: Option<String>,
    pub low_pressure_area: Option<String>,
    pub low_pressure_reason: Option<String>,
    pub published_on: Option<String>,
    pub reason: Option<String>,
    pub starts_at: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WaterOutageTaipei {
    pub area: Option<String>,
    pub case_id: Option<String>,
    pub county_code: Option<String>,
    pub daily_from: Option<String>,
    pub daily_to: Option<String>,
    pub district: Option<String>,
    pub ends_at: Option<String>,
    pub first_seen_at: Option<String>,
    pub households: Option<i64>,
    pub kind: Option<String>,
    pub last_seen_at: Option<String>,
    pub low_pressure_area: Option<String>,
    pub low_pressure_reason: Option<String>,
    pub published_on: Option<String>,
    pub reason: Option<String>,
    pub starts_at: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WaterUse {
    pub consumption: Option<f64>,
    pub county_code: Option<String>,
    pub per_person: Option<f64>,
    pub population: Option<f64>,
    pub year: Option<i64>,
}

pub const WATER_OUTAGE_ID: &str = "water_outage";

pub type WaterOutageLatestResponse = super::common::LatestResponse<super::living::WaterOutage>;

pub type WaterOutageHistoryResponse = super::common::HistoryResponse<super::living::WaterOutage>;

pub const WATER_OUTAGE_TAIPEI_ID: &str = "water_outage_taipei";

pub type WaterOutageTaipeiLatestResponse =
    super::common::LatestResponse<super::living::WaterOutageTaipei>;

pub type WaterOutageTaipeiHistoryResponse =
    super::common::HistoryResponse<super::living::WaterOutageTaipei>;

pub const POWER_OUTAGE_ID: &str = "power_outage";

pub type PowerOutageLatestResponse = super::common::LatestResponse<super::living::PowerOutage>;

pub type PowerOutageHistoryResponse = super::common::HistoryResponse<super::living::PowerOutage>;

pub const WATER_USE_ID: &str = "water_use";

pub type WaterUseLatestResponse = super::common::LatestResponse<super::living::WaterUse>;

pub type WaterUseHistoryResponse = super::common::HistoryResponse<super::living::WaterUse>;
