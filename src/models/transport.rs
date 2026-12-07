#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BikeAvailability {
    pub bikes: Option<i64>,
    pub county_code: Option<String>,
    pub docks: Option<i64>,
    pub empty_stations: Option<i64>,
    pub full_stations: Option<i64>,
    pub observed_at: Option<String>,
    pub stations: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BikeAvailabilityNow {
    pub bikes: Option<i64>,
    pub docks: Option<i64>,
    pub ebikes: Option<i64>,
    pub fetched_at: Option<String>,
    pub station_uid: Option<String>,
    pub status: Option<i64>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BikeAvailabilitySite {
    pub address: Option<String>,
    pub capacity: Option<i64>,
    pub city: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub service_type: Option<i64>,
    pub station_uid: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BusStop {
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub station_id: Option<String>,
    pub stop_uid: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CarPark {
    pub address: Option<String>,
    pub car_park_id: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub total_spaces: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Flight {
    pub actual_at: Option<String>,
    pub airline_id: Option<String>,
    pub airline_name: Option<String>,
    pub airport_id: Option<String>,
    pub cargo: Option<bool>,
    pub direction: Option<String>,
    pub estimated_at: Option<String>,
    pub flight_date: Option<String>,
    pub flight_no: Option<String>,
    pub last_seen_at: Option<String>,
    pub other_airport: Option<String>,
    pub remark: Option<String>,
    pub scheduled_at: Option<String>,
    pub status: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FlightSite {
    pub airport_id: Option<String>,
    pub city: Option<String>,
    pub country: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FreewayTraffic {
    pub level: Option<i64>,
    pub observed_at: Option<String>,
    pub section_id: Option<String>,
    pub speed_kmh: Option<i64>,
    pub travel_time_s: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FreewayTrafficSite {
    pub county_code: Option<String>,
    pub direction: Option<String>,
    pub end_name: Option<String>,
    pub length_km: Option<f64>,
    pub name: Option<String>,
    pub road_name: Option<String>,
    pub section_id: Option<String>,
    pub speed_limit: Option<i64>,
    pub start_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RailAlert {
    pub alert_id: Option<String>,
    pub description: Option<String>,
    pub ends_at: Option<String>,
    pub first_seen_at: Option<String>,
    pub last_seen_at: Option<String>,
    pub level: Option<i64>,
    pub lines: Option<String>,
    pub operator: Option<String>,
    pub published_at: Option<String>,
    pub reason: Option<String>,
    pub starts_at: Option<String>,
    pub stations: Option<String>,
    pub status: Option<i64>,
    pub title: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TraLive {
    pub avg_delay_min: Option<f64>,
    pub delayed: Option<i64>,
    pub max_delay_min: Option<i64>,
    pub observed_at: Option<String>,
    pub running: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TraLiveNow {
    pub delay_min: Option<i64>,
    pub station_id: Option<String>,
    pub station_name: Option<String>,
    pub station_status: Option<i64>,
    pub train_no: Option<String>,
    pub train_type: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TraLiveSite {
    pub address: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub station_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TrafficAccident {
    pub accident_id: Option<String>,
    pub accident_type: Option<String>,
    pub cause: Option<String>,
    pub county_code: Option<String>,
    pub deaths: Option<i64>,
    pub injuries: Option<i64>,
    pub lat: Option<f64>,
    pub light: Option<String>,
    pub lon: Option<f64>,
    pub occurred_at: Option<String>,
    pub place: Option<String>,
    pub police: Option<String>,
    pub road_class: Option<String>,
    pub speed_limit: Option<i64>,
    pub vehicle: Option<String>,
    pub weather: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TrafficEnforcement {
    pub cases: Option<i64>,
    pub county_code: Option<String>,
    pub item: Option<String>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VehicleCounty {
    pub area: Option<String>,
    pub buses_trucks: Option<i64>,
    pub cars: Option<i64>,
    pub motorcycles: Option<i64>,
    pub passenger_cars: Option<i64>,
    pub year: Option<i64>,
}

pub const FREEWAY_TRAFFIC_ID: &str = "freeway_traffic";

pub type FreewayTrafficLatestResponse =
    super::common::LatestResponse<super::transport::FreewayTraffic>;

pub type FreewayTrafficHistoryResponse =
    super::common::HistoryResponse<super::transport::FreewayTraffic>;

pub type FreewayTrafficSitesResponse =
    super::common::SitesResponse<super::transport::FreewayTrafficSite>;

pub const RAIL_ALERT_ID: &str = "rail_alert";

pub type RailAlertLatestResponse = super::common::LatestResponse<super::transport::RailAlert>;

pub type RailAlertHistoryResponse = super::common::HistoryResponse<super::transport::RailAlert>;

pub const TRA_LIVE_ID: &str = "tra_live";

pub type TraLiveLatestResponse = super::common::LatestResponse<super::transport::TraLiveNow>;

pub type TraLiveHistoryResponse = super::common::HistoryResponse<super::transport::TraLive>;

pub type TraLiveSitesResponse = super::common::SitesResponse<super::transport::TraLiveSite>;

pub const BIKE_AVAILABILITY_ID: &str = "bike_availability";

pub type BikeAvailabilityLatestResponse =
    super::common::LatestResponse<super::transport::BikeAvailabilityNow>;

pub type BikeAvailabilityHistoryResponse =
    super::common::HistoryResponse<super::transport::BikeAvailability>;

pub type BikeAvailabilitySitesResponse =
    super::common::SitesResponse<super::transport::BikeAvailabilitySite>;

pub const FLIGHT_ID: &str = "flight";

pub type FlightLatestResponse = super::common::LatestResponse<super::transport::Flight>;

pub type FlightHistoryResponse = super::common::HistoryResponse<super::transport::Flight>;

pub type FlightSitesResponse = super::common::SitesResponse<super::transport::FlightSite>;

pub const TRAFFIC_ACCIDENT_ID: &str = "traffic_accident";

pub type TrafficAccidentLatestResponse =
    super::common::LatestResponse<super::transport::TrafficAccident>;

pub type TrafficAccidentHistoryResponse =
    super::common::HistoryResponse<super::transport::TrafficAccident>;

pub const CAR_PARK_ID: &str = "car_park";

pub type CarParkLatestResponse = super::common::LatestResponse<super::transport::CarPark>;

pub const BUS_STOP_ID: &str = "bus_stop";

pub type BusStopLatestResponse = super::common::LatestResponse<super::transport::BusStop>;

pub const VEHICLE_COUNTY_ID: &str = "vehicle_county";

pub type VehicleCountyLatestResponse =
    super::common::LatestResponse<super::transport::VehicleCounty>;

pub const TRAFFIC_ENFORCEMENT_ID: &str = "traffic_enforcement";

pub type TrafficEnforcementLatestResponse =
    super::common::LatestResponse<super::transport::TrafficEnforcement>;

pub type TrafficEnforcementHistoryResponse =
    super::common::HistoryResponse<super::transport::TrafficEnforcement>;
