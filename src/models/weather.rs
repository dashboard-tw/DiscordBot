#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Climate {
    pub date: Option<String>,
    pub rain_mm: Option<f64>,
    pub station_id: Option<String>,
    pub station_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ClimateSite {
    pub end_year: Option<i64>,
    pub month: Option<i64>,
    pub rain_days: Option<f64>,
    pub rain_mm: Option<f64>,
    pub start_year: Option<i64>,
    pub station_id: Option<String>,
    pub station_name: Option<String>,
    pub temp_max_c: Option<f64>,
    pub temp_mean_c: Option<f64>,
    pub temp_min_c: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CloudLayer {
    pub east: Option<f64>,
    pub height: Option<i64>,
    pub north: Option<f64>,
    pub observed_at: Option<String>,
    pub south: Option<f64>,
    pub url: Option<String>,
    pub west: Option<f64>,
    pub width: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CountyForecast {
    pub comfort: Option<String>,
    pub county_code: Option<String>,
    pub ends_at: Option<String>,
    pub max_temp_c: Option<i64>,
    pub min_temp_c: Option<i64>,
    pub rain_chance_pct: Option<i64>,
    pub starts_at: Option<String>,
    pub weather: Option<String>,
    pub weather_code: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HealthWeatherNow {
    pub ends_at: Option<String>,
    pub geocode: Option<String>,
    pub index_value: Option<i64>,
    pub kind: Option<String>,
    pub max_temp_c: Option<i64>,
    pub min_temp_c: Option<i64>,
    pub starts_at: Option<String>,
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HealthWeatherSite {
    pub county_code: Option<String>,
    pub geocode: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MarineObs {
    pub air_temp_c: Option<f64>,
    pub observed_at: Option<String>,
    pub pressure_hpa: Option<f64>,
    pub sea_temp_c: Option<f64>,
    pub station_id: Option<String>,
    pub tide_height_m: Option<f64>,
    pub tide_level: Option<String>,
    pub wave_dir: Option<String>,
    pub wave_height_m: Option<f64>,
    pub wave_period_s: Option<f64>,
    pub wind_dir: Option<String>,
    pub wind_ms: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MarineObsSite {
    pub area: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub station_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RadarImage {
    pub height: Option<i64>,
    pub observed_at: Option<String>,
    pub url: Option<String>,
    pub width: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RadarLayer {
    pub east: Option<f64>,
    pub height: Option<i64>,
    pub north: Option<f64>,
    pub observed_at: Option<String>,
    pub south: Option<f64>,
    pub url: Option<String>,
    pub west: Option<f64>,
    pub width: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RainObs {
    pub observed_at: Option<String>,
    pub past10min_mm: Option<f64>,
    pub past12hr_mm: Option<f64>,
    pub past1hr_mm: Option<f64>,
    pub past24hr_mm: Option<f64>,
    pub past2days_mm: Option<f64>,
    pub past3days_mm: Option<f64>,
    pub past3hr_mm: Option<f64>,
    pub past6hr_mm: Option<f64>,
    pub station_id: Option<String>,
    pub today_mm: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RainObsSite {
    pub altitude_m: Option<f64>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub maintainer: Option<String>,
    pub name: Option<String>,
    pub station_id: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SatelliteImage {
    pub height: Option<i64>,
    pub observed_at: Option<String>,
    pub url: Option<String>,
    pub width: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SunMoon {
    pub civil_dawn: Option<String>,
    pub civil_dusk: Option<String>,
    pub county_code: Option<String>,
    pub date: Option<String>,
    pub moon_transit: Option<String>,
    pub moon_transit_alt: Option<String>,
    pub moonrise: Option<String>,
    pub moonrise_az: Option<i64>,
    pub moonset: Option<String>,
    pub moonset_az: Option<i64>,
    pub sun_transit: Option<String>,
    pub sun_transit_alt: Option<String>,
    pub sunrise: Option<String>,
    pub sunrise_az: Option<i64>,
    pub sunset: Option<String>,
    pub sunset_az: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TideForecastNow {
    pub at: Option<String>,
    pub height_cm: Option<i64>,
    pub lunar_date: Option<String>,
    pub station_id: Option<String>,
    pub tide: Option<String>,
    pub tide_range: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TideForecastSite {
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub station_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TownForecastNow {
    pub apparent_c: Option<i64>,
    pub beaufort: Option<i64>,
    pub comfort: Option<String>,
    pub ends_at: Option<String>,
    pub geocode: Option<String>,
    pub humidity_pct: Option<i64>,
    pub rain_chance_pct: Option<i64>,
    pub starts_at: Option<String>,
    pub temp_c: Option<i64>,
    pub weather: Option<String>,
    pub weather_code: Option<i64>,
    pub wind_dir: Option<String>,
    pub wind_ms: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TownForecastSite {
    pub county_code: Option<String>,
    pub geocode: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TownForecastWeekNow {
    pub beaufort: Option<i64>,
    pub description: Option<String>,
    pub ends_at: Option<String>,
    pub geocode: Option<String>,
    pub humidity_pct: Option<i64>,
    pub max_apparent_c: Option<i64>,
    pub max_temp_c: Option<i64>,
    pub min_apparent_c: Option<i64>,
    pub min_temp_c: Option<i64>,
    pub rain_chance_pct: Option<i64>,
    pub starts_at: Option<String>,
    pub uv_level: Option<String>,
    pub uvi: Option<i64>,
    pub weather: Option<String>,
    pub weather_code: Option<i64>,
    pub wind_dir: Option<String>,
    pub wind_ms: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TownForecastWeekSite {
    pub county_code: Option<String>,
    pub geocode: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UvObs {
    pub observed_at: Option<String>,
    pub site_id: Option<i64>,
    pub uvi: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UvObsSite {
    pub agency: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub site_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeatherObs {
    pub gust_ms: Option<f64>,
    pub high_c: Option<f64>,
    pub humidity_pct: Option<f64>,
    pub low_c: Option<f64>,
    pub observed_at: Option<String>,
    pub pressure_hpa: Option<f64>,
    pub station_id: Option<String>,
    pub temp_c: Option<f64>,
    pub weather: Option<String>,
    pub wind_dir_deg: Option<f64>,
    pub wind_ms: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WeatherObsSite {
    pub altitude_m: Option<f64>,
    pub county_code: Option<String>,
    pub kind: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub station_id: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WindLayer {
    pub east: Option<f64>,
    pub height: Option<i64>,
    pub north: Option<f64>,
    pub observed_at: Option<String>,
    pub south: Option<f64>,
    pub url: Option<String>,
    pub west: Option<f64>,
    pub width: Option<i64>,
}

pub const UV_OBS_ID: &str = "uv_obs";

pub type UvObsLatestResponse = super::common::LatestResponse<super::weather::UvObs>;

pub type UvObsHistoryResponse = super::common::HistoryResponse<super::weather::UvObs>;

pub type UvObsSitesResponse = super::common::SitesResponse<super::weather::UvObsSite>;

pub const RAIN_OBS_ID: &str = "rain_obs";

pub type RainObsLatestResponse = super::common::LatestResponse<super::weather::RainObs>;

pub type RainObsHistoryResponse = super::common::HistoryResponse<super::weather::RainObs>;

pub type RainObsSitesResponse = super::common::SitesResponse<super::weather::RainObsSite>;

pub const WEATHER_OBS_ID: &str = "weather_obs";

pub type WeatherObsLatestResponse = super::common::LatestResponse<super::weather::WeatherObs>;

pub type WeatherObsHistoryResponse = super::common::HistoryResponse<super::weather::WeatherObs>;

pub type WeatherObsSitesResponse = super::common::SitesResponse<super::weather::WeatherObsSite>;

pub const COUNTY_FORECAST_ID: &str = "county_forecast";

pub type CountyForecastLatestResponse =
    super::common::LatestResponse<super::weather::CountyForecast>;

pub type CountyForecastHistoryResponse =
    super::common::HistoryResponse<super::weather::CountyForecast>;

pub const RADAR_IMAGE_ID: &str = "radar_image";

pub type RadarImageLatestResponse = super::common::LatestResponse<super::weather::RadarImage>;

pub type RadarImageHistoryResponse = super::common::HistoryResponse<super::weather::RadarImage>;

pub const SATELLITE_IMAGE_ID: &str = "satellite_image";

pub type SatelliteImageLatestResponse =
    super::common::LatestResponse<super::weather::SatelliteImage>;

pub type SatelliteImageHistoryResponse =
    super::common::HistoryResponse<super::weather::SatelliteImage>;

pub const RADAR_LAYER_ID: &str = "radar_layer";

pub type RadarLayerLatestResponse = super::common::LatestResponse<super::weather::RadarLayer>;

pub type RadarLayerHistoryResponse = super::common::HistoryResponse<super::weather::RadarLayer>;

pub const CLOUD_LAYER_ID: &str = "cloud_layer";

pub type CloudLayerLatestResponse = super::common::LatestResponse<super::weather::CloudLayer>;

pub type CloudLayerHistoryResponse = super::common::HistoryResponse<super::weather::CloudLayer>;

pub const WIND_LAYER_ID: &str = "wind_layer";

pub type WindLayerLatestResponse = super::common::LatestResponse<super::weather::WindLayer>;

pub type WindLayerHistoryResponse = super::common::HistoryResponse<super::weather::WindLayer>;

pub const TOWN_FORECAST_ID: &str = "town_forecast";

pub type TownForecastLatestResponse =
    super::common::LatestResponse<super::weather::TownForecastNow>;

pub type TownForecastSitesResponse = super::common::SitesResponse<super::weather::TownForecastSite>;

pub const TOWN_FORECAST_WEEK_ID: &str = "town_forecast_week";

pub type TownForecastWeekLatestResponse =
    super::common::LatestResponse<super::weather::TownForecastWeekNow>;

pub type TownForecastWeekSitesResponse =
    super::common::SitesResponse<super::weather::TownForecastWeekSite>;

pub const TIDE_FORECAST_ID: &str = "tide_forecast";

pub type TideForecastLatestResponse =
    super::common::LatestResponse<super::weather::TideForecastNow>;

pub type TideForecastSitesResponse = super::common::SitesResponse<super::weather::TideForecastSite>;

pub const SUN_MOON_ID: &str = "sun_moon";

pub type SunMoonLatestResponse = super::common::LatestResponse<super::weather::SunMoon>;

pub type SunMoonHistoryResponse = super::common::HistoryResponse<super::weather::SunMoon>;

pub const HEALTH_WEATHER_ID: &str = "health_weather";

pub type HealthWeatherLatestResponse =
    super::common::LatestResponse<super::weather::HealthWeatherNow>;

pub type HealthWeatherSitesResponse =
    super::common::SitesResponse<super::weather::HealthWeatherSite>;

pub const CLIMATE_ID: &str = "climate";

pub type ClimateLatestResponse = super::common::LatestResponse<super::weather::Climate>;

pub type ClimateHistoryResponse = super::common::HistoryResponse<super::weather::Climate>;

pub type ClimateSitesResponse = super::common::SitesResponse<super::weather::ClimateSite>;

pub const MARINE_OBS_ID: &str = "marine_obs";

pub type MarineObsLatestResponse = super::common::LatestResponse<super::weather::MarineObs>;

pub type MarineObsHistoryResponse = super::common::HistoryResponse<super::weather::MarineObs>;

pub type MarineObsSitesResponse = super::common::SitesResponse<super::weather::MarineObsSite>;
