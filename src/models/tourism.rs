#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TourismAttraction {
    pub address: Option<String>,
    pub attraction_id: Option<String>,
    pub classes: Option<String>,
    pub county_code: Option<String>,
    pub description: Option<String>,
    pub free: Option<bool>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub status: Option<i64>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TourismHotel {
    pub address: Option<String>,
    pub capacity: Option<i64>,
    pub class: Option<i64>,
    pub county_code: Option<String>,
    pub highest_price: Option<i64>,
    pub hotel_id: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub lowest_price: Option<i64>,
    pub name: Option<String>,
    pub rooms: Option<i64>,
    pub stars: Option<i64>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TourismSpotVisitors {
    pub category: Option<String>,
    pub county_code: Option<String>,
    pub month: Option<i64>,
    pub spot: Option<String>,
    pub visitors: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VisitorArrival {
    pub country: Option<String>,
    pub region: Option<String>,
    pub visitors: Option<f64>,
    pub year: Option<i64>,
}

pub const TOURISM_ATTRACTION_ID: &str = "tourism_attraction";

pub type TourismAttractionLatestResponse =
    super::common::LatestResponse<super::tourism::TourismAttraction>;

pub const TOURISM_HOTEL_ID: &str = "tourism_hotel";

pub type TourismHotelLatestResponse = super::common::LatestResponse<super::tourism::TourismHotel>;

pub const VISITOR_ARRIVAL_ID: &str = "visitor_arrival";

pub type VisitorArrivalLatestResponse =
    super::common::LatestResponse<super::tourism::VisitorArrival>;

pub const TOURISM_SPOT_VISITORS_ID: &str = "tourism_spot_visitors";

pub type TourismSpotVisitorsLatestResponse =
    super::common::LatestResponse<super::tourism::TourismSpotVisitors>;
