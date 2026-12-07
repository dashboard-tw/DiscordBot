#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrudeOil {
    pub benchmark: Option<String>,
    pub day: Option<String>,
    pub usd_per_barrel: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EnergyConsumption {
    pub breakdown: Option<String>,
    pub item: Option<String>,
    pub ktoe: Option<f64>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EvLive {
    pub broken: Option<i64>,
    pub county_code: Option<String>,
    pub free: Option<i64>,
    pub in_use: Option<i64>,
    pub observed_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EvLiveNow {
    pub broken: Option<i64>,
    pub fetched_at: Option<String>,
    pub free: Option<i64>,
    pub in_use: Option<i64>,
    pub station_id: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EvLiveSite {
    pub ac_connectors: Option<i64>,
    pub charging_points: Option<i64>,
    pub charging_rate: Option<String>,
    pub connector_types: Option<String>,
    pub county_code: Option<String>,
    pub dc_connectors: Option<i64>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub operation_type: Option<i64>,
    pub parking_rate: Option<String>,
    pub service_time: Option<String>,
    pub spaces: Option<i64>,
    pub station_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FuelPrice {
    pub effective_at: Option<String>,
    pub price: Option<f64>,
    pub product: Option<String>,
    pub unit: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FuelStation {
    pub address: Option<String>,
    pub county_code: Option<String>,
    pub freeway: Option<bool>,
    pub has_98: Option<bool>,
    pub has_diesel: Option<bool>,
    pub kind: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub open_hours: Option<String>,
    pub operating: Option<bool>,
    pub self_service: Option<bool>,
    pub station_id: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerGen {
    pub capacity_mw: Option<f64>,
    pub net_gen_mw: Option<f64>,
    pub observed_at: Option<String>,
    pub remark: Option<String>,
    pub unit_id: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerGenSite {
    pub county_code: Option<String>,
    pub fuel_type: Option<String>,
    pub is_private: Option<bool>,
    pub plant_name: Option<String>,
    pub unit_id: Option<i64>,
    pub unit_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerLoad {
    pub fore_indicator: Option<String>,
    pub fore_peak_hours: Option<String>,
    pub fore_peak_load_mw: Option<f64>,
    pub fore_reserve_mw: Option<f64>,
    pub fore_reserve_pct: Option<f64>,
    pub fore_supply_mw: Option<f64>,
    pub load_mw: Option<f64>,
    pub observed_at: Option<String>,
    pub util_pct: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerPeakDaily {
    pub date: Option<String>,
    pub indicator: Option<String>,
    pub peak_load_mw: Option<f64>,
    pub reserve_mw: Option<f64>,
    pub reserve_pct: Option<f64>,
    pub supply_mw: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerRegion {
    pub gen_mw: Option<f64>,
    pub load_mw: Option<f64>,
    pub observed_at: Option<String>,
    pub region: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerSales {
    pub county_code: Option<String>,
    pub kwh: Option<i64>,
    pub month: Option<String>,
    pub sector: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerSupplyDaily {
    pub date: Option<String>,
    pub industrial_gwh: Option<f64>,
    pub net_peak_capacity_mw: Option<f64>,
    pub peak_load_mw: Option<f64>,
    pub reserve_mw: Option<f64>,
    pub reserve_pct: Option<f64>,
    pub residential_gwh: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PowerSupplyForecast {
    pub forecast_date: Option<String>,
    pub net_peak_capacity_mw: Option<f64>,
    pub peak_load_mw: Option<f64>,
    pub published_on: Option<String>,
    pub reserve_mw: Option<f64>,
    pub reserve_pct: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RenewableCounty {
    pub capacity_kw: Option<f64>,
    pub cases: Option<i64>,
    pub county_code: Option<String>,
    pub purchased_kwh: Option<i64>,
    pub source: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RenewableMonth {
    pub gen_mwh: Option<f64>,
    pub month: Option<String>,
    pub source: Option<String>,
}

pub const POWER_GEN_ID: &str = "power_gen";

pub type PowerGenLatestResponse = super::common::LatestResponse<super::energy::PowerGen>;

pub type PowerGenHistoryResponse = super::common::HistoryResponse<super::energy::PowerGen>;

pub type PowerGenSitesResponse = super::common::SitesResponse<super::energy::PowerGenSite>;

pub const POWER_REGION_ID: &str = "power_region";

pub type PowerRegionLatestResponse = super::common::LatestResponse<super::energy::PowerRegion>;

pub type PowerRegionHistoryResponse = super::common::HistoryResponse<super::energy::PowerRegion>;

pub const POWER_LOAD_ID: &str = "power_load";

pub type PowerLoadLatestResponse = super::common::LatestResponse<super::energy::PowerLoad>;

pub type PowerLoadHistoryResponse = super::common::HistoryResponse<super::energy::PowerLoad>;

pub const POWER_PEAK_DAILY_ID: &str = "power_peak_daily";

pub type PowerPeakDailyLatestResponse =
    super::common::LatestResponse<super::energy::PowerPeakDaily>;

pub type PowerPeakDailyHistoryResponse =
    super::common::HistoryResponse<super::energy::PowerPeakDaily>;

pub const POWER_SUPPLY_DAILY_ID: &str = "power_supply_daily";

pub type PowerSupplyDailyLatestResponse =
    super::common::LatestResponse<super::energy::PowerSupplyDaily>;

pub type PowerSupplyDailyHistoryResponse =
    super::common::HistoryResponse<super::energy::PowerSupplyDaily>;

pub const POWER_SUPPLY_FORECAST_ID: &str = "power_supply_forecast";

pub type PowerSupplyForecastLatestResponse =
    super::common::LatestResponse<super::energy::PowerSupplyForecast>;

pub type PowerSupplyForecastHistoryResponse =
    super::common::HistoryResponse<super::energy::PowerSupplyForecast>;

pub const RENEWABLE_MONTH_ID: &str = "renewable_month";

pub type RenewableMonthLatestResponse =
    super::common::LatestResponse<super::energy::RenewableMonth>;

pub type RenewableMonthHistoryResponse =
    super::common::HistoryResponse<super::energy::RenewableMonth>;

pub const POWER_SALES_ID: &str = "power_sales";

pub type PowerSalesLatestResponse = super::common::LatestResponse<super::energy::PowerSales>;

pub type PowerSalesHistoryResponse = super::common::HistoryResponse<super::energy::PowerSales>;

pub const FUEL_PRICE_ID: &str = "fuel_price";

pub type FuelPriceLatestResponse = super::common::LatestResponse<super::energy::FuelPrice>;

pub type FuelPriceHistoryResponse = super::common::HistoryResponse<super::energy::FuelPrice>;

pub const FUEL_STATION_ID: &str = "fuel_station";

pub type FuelStationLatestResponse = super::common::LatestResponse<super::energy::FuelStation>;

pub const EV_LIVE_ID: &str = "ev_live";

pub type EvLiveLatestResponse = super::common::LatestResponse<super::energy::EvLiveNow>;

pub type EvLiveHistoryResponse = super::common::HistoryResponse<super::energy::EvLive>;

pub type EvLiveSitesResponse = super::common::SitesResponse<super::energy::EvLiveSite>;

pub const CRUDE_OIL_ID: &str = "crude_oil";

pub type CrudeOilLatestResponse = super::common::LatestResponse<super::energy::CrudeOil>;

pub type CrudeOilHistoryResponse = super::common::HistoryResponse<super::energy::CrudeOil>;

pub const ENERGY_CONSUMPTION_ID: &str = "energy_consumption";

pub type EnergyConsumptionLatestResponse =
    super::common::LatestResponse<super::energy::EnergyConsumption>;

pub type EnergyConsumptionHistoryResponse =
    super::common::HistoryResponse<super::energy::EnergyConsumption>;

pub const RENEWABLE_COUNTY_ID: &str = "renewable_county";

pub type RenewableCountyLatestResponse =
    super::common::LatestResponse<super::energy::RenewableCounty>;

pub type RenewableCountyHistoryResponse =
    super::common::HistoryResponse<super::energy::RenewableCounty>;
