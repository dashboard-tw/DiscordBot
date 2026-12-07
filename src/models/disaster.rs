#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DebrisAlert {
    pub alert_id: Option<String>,
    pub alert_type: Option<String>,
    pub county_code: Option<String>,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
    pub level: Option<String>,
    pub name: Option<String>,
    pub town: Option<String>,
    pub updated_at: Option<String>,
    pub village: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DisasterAlert {
    pub alert_id: Option<String>,
    pub color: Option<String>,
    pub county_codes: Option<String>,
    pub description: Option<String>,
    pub effective_at: Option<String>,
    pub expires_at: Option<String>,
    pub first_seen_at: Option<String>,
    pub headline: Option<String>,
    pub kind: Option<String>,
    pub last_seen_at: Option<String>,
    pub lat: Option<f64>,
    pub level: Option<String>,
    pub lon: Option<f64>,
    pub msg_type: Option<String>,
    pub sender: Option<String>,
    pub sent_at: Option<String>,
    pub supersedes: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Earthquake {
    pub content: Option<String>,
    pub county_intensities: Option<String>,
    pub depth_km: Option<f64>,
    pub earthquake_no: Option<i64>,
    pub image_url: Option<String>,
    pub issued_at: Option<String>,
    pub lat: Option<f64>,
    pub location: Option<String>,
    pub lon: Option<f64>,
    pub magnitude: Option<f64>,
    pub max_intensity: Option<String>,
    pub origin_time: Option<String>,
    pub report_color: Option<String>,
    pub report_id: Option<String>,
    pub report_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EarthquakeLocal {
    pub content: Option<String>,
    pub county_intensities: Option<String>,
    pub depth_km: Option<f64>,
    pub earthquake_no: Option<i64>,
    pub image_url: Option<String>,
    pub issued_at: Option<String>,
    pub lat: Option<f64>,
    pub location: Option<String>,
    pub lon: Option<f64>,
    pub magnitude: Option<f64>,
    pub max_intensity: Option<String>,
    pub origin_time: Option<String>,
    pub report_color: Option<String>,
    pub report_id: Option<String>,
    pub report_url: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FireIncident {
    pub arrived_at: Option<String>,
    pub case_id: Option<String>,
    pub cause: Option<String>,
    pub county_code: Option<String>,
    pub deaths: Option<i64>,
    pub injuries: Option<i64>,
    pub reported_at: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FloodSensor {
    pub depth_cm: Option<f64>,
    pub observed_at: Option<String>,
    pub station_code: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FloodSensorSite {
    pub authority: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub station_code: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shelter {
    pub address: Option<String>,
    pub code: Option<String>,
    pub county_code: Option<String>,
    pub disaster_types: Option<String>,
    pub for_weaker: Option<bool>,
    pub indoor: Option<bool>,
    pub is_open: Option<bool>,
    pub last_seen_at: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub outdoor: Option<bool>,
    pub shelter_id: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShelterReport {
    pub capacity: Option<i64>,
    pub closed_at: Option<String>,
    pub county_code: Option<String>,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
    pub name: Option<String>,
    pub opened_at: Option<String>,
    pub project: Option<String>,
    pub refugees: Option<i64>,
    pub refugees_total: Option<i64>,
    pub reported_at: Option<String>,
    pub shelter_id: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tsunami {
    pub content: Option<String>,
    pub depth_km: Option<f64>,
    pub issued_at: Option<String>,
    pub lat: Option<f64>,
    pub location: Option<String>,
    pub lon: Option<f64>,
    pub magnitude: Option<f64>,
    pub origin_time: Option<String>,
    pub report_color: Option<String>,
    pub report_seq: Option<i64>,
    pub report_type: Option<String>,
    pub report_url: Option<String>,
    pub source: Option<String>,
    pub tsunami_no: Option<i64>,
    pub valid_until: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TyphoonTrack {
    pub forecast_hour: Option<i64>,
    pub issued_at: Option<String>,
    pub kind: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub max_gust_ms: Option<i64>,
    pub max_wind_ms: Option<i64>,
    pub moving_dir: Option<String>,
    pub moving_speed_kmh: Option<i64>,
    pub name_en: Option<String>,
    pub name_zh: Option<String>,
    pub note: Option<String>,
    pub pressure_hpa: Option<i64>,
    pub radius10_km: Option<i64>,
    pub radius70_km: Option<i64>,
    pub radius7_km: Option<i64>,
    pub ty_no: Option<i64>,
    pub typhoon_id: Option<String>,
    pub valid_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TyphoonWarning {
    pub alert: Option<String>,
    pub areas: Option<String>,
    pub effective_at: Option<String>,
    pub expires_at: Option<String>,
    pub name_en: Option<String>,
    pub name_zh: Option<String>,
    pub sections: Option<String>,
    pub ty_no: Option<i64>,
    pub url: Option<String>,
    pub warning_no: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeatherAdvisory {
    pub areas: Option<String>,
    pub color: Option<String>,
    pub description: Option<String>,
    pub effective: Option<String>,
    pub event: Option<String>,
    pub expires: Option<String>,
    pub headline: Option<String>,
    pub instruction: Option<String>,
    pub level: Option<String>,
    pub onset: Option<String>,
    pub web: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeatherWarning {
    pub county_code: Option<String>,
    pub ends_at: Option<String>,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
    pub phenomena: Option<String>,
    pub significance: Option<String>,
    pub starts_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WorkClosure {
    pub announced_at: Option<String>,
    pub county_code: Option<String>,
    pub day: Option<String>,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
    pub level: Option<i64>,
    pub status: Option<String>,
}

pub const TYPHOON_TRACK_ID: &str = "typhoon_track";

pub type TyphoonTrackLatestResponse = super::common::LatestResponse<super::disaster::TyphoonTrack>;

pub type TyphoonTrackHistoryResponse =
    super::common::HistoryResponse<super::disaster::TyphoonTrack>;

pub const TYPHOON_WARNING_ID: &str = "typhoon_warning";

pub type TyphoonWarningLatestResponse =
    super::common::LatestResponse<super::disaster::TyphoonWarning>;

pub type TyphoonWarningHistoryResponse =
    super::common::HistoryResponse<super::disaster::TyphoonWarning>;

pub const WEATHER_WARNING_ID: &str = "weather_warning";

pub type WeatherWarningLatestResponse =
    super::common::LatestResponse<super::disaster::WeatherWarning>;

pub type WeatherWarningHistoryResponse =
    super::common::HistoryResponse<super::disaster::WeatherWarning>;

pub const EARTHQUAKE_ID: &str = "earthquake";

pub type EarthquakeLatestResponse = super::common::LatestResponse<super::disaster::Earthquake>;

pub type EarthquakeHistoryResponse = super::common::HistoryResponse<super::disaster::Earthquake>;

pub const EARTHQUAKE_LOCAL_ID: &str = "earthquake_local";

pub type EarthquakeLocalLatestResponse =
    super::common::LatestResponse<super::disaster::EarthquakeLocal>;

pub type EarthquakeLocalHistoryResponse =
    super::common::HistoryResponse<super::disaster::EarthquakeLocal>;

pub const DISASTER_ALERT_ID: &str = "disaster_alert";

pub type DisasterAlertLatestResponse =
    super::common::LatestResponse<super::disaster::DisasterAlert>;

pub type DisasterAlertHistoryResponse =
    super::common::HistoryResponse<super::disaster::DisasterAlert>;

pub const DEBRIS_ALERT_ID: &str = "debris_alert";

pub type DebrisAlertLatestResponse = super::common::LatestResponse<super::disaster::DebrisAlert>;

pub type DebrisAlertHistoryResponse = super::common::HistoryResponse<super::disaster::DebrisAlert>;

pub const FLOOD_SENSOR_ID: &str = "flood_sensor";

pub type FloodSensorLatestResponse = super::common::LatestResponse<super::disaster::FloodSensor>;

pub type FloodSensorHistoryResponse = super::common::HistoryResponse<super::disaster::FloodSensor>;

pub type FloodSensorSitesResponse = super::common::SitesResponse<super::disaster::FloodSensorSite>;

pub const WORK_CLOSURE_ID: &str = "work_closure";

pub type WorkClosureLatestResponse = super::common::LatestResponse<super::disaster::WorkClosure>;

pub type WorkClosureHistoryResponse = super::common::HistoryResponse<super::disaster::WorkClosure>;

pub const SHELTER_ID: &str = "shelter";

pub type ShelterLatestResponse = super::common::LatestResponse<super::disaster::Shelter>;

pub const SHELTER_REPORT_ID: &str = "shelter_report";

pub type ShelterReportLatestResponse =
    super::common::LatestResponse<super::disaster::ShelterReport>;

pub type ShelterReportHistoryResponse =
    super::common::HistoryResponse<super::disaster::ShelterReport>;

pub const FIRE_INCIDENT_ID: &str = "fire_incident";

pub type FireIncidentLatestResponse = super::common::LatestResponse<super::disaster::FireIncident>;

pub type FireIncidentHistoryResponse =
    super::common::HistoryResponse<super::disaster::FireIncident>;

pub const TSUNAMI_ID: &str = "tsunami";

pub type TsunamiLatestResponse = super::common::LatestResponse<super::disaster::Tsunami>;

pub type TsunamiHistoryResponse = super::common::HistoryResponse<super::disaster::Tsunami>;

pub const WEATHER_ADVISORY_ID: &str = "weather_advisory";

pub type WeatherAdvisoryLatestResponse =
    super::common::LatestResponse<super::disaster::WeatherAdvisory>;

pub type WeatherAdvisoryHistoryResponse =
    super::common::HistoryResponse<super::disaster::WeatherAdvisory>;
