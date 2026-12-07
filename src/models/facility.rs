#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Aed {
    pub address: Option<String>,
    pub aed_id: Option<String>,
    pub category: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub place: Option<String>,
    pub spot: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Library {
    pub address: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LibraryCounty {
    pub books: Option<i64>,
    pub borrowers: Option<i64>,
    pub county_code: Option<String>,
    pub ebook_loans: Option<i64>,
    pub event_attendance: Option<i64>,
    pub events: Option<i64>,
    pub libraries: Option<i64>,
    pub loans: Option<i64>,
    pub population: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PublicToilet {
    pub county_code: Option<String>,
    pub diaper: Option<bool>,
    pub grade: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub number: Option<String>,
    pub place_type: Option<String>,
    pub r#type: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SportsVenue {
    pub category: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub open_status: Option<String>,
    pub town: Option<String>,
}

pub const AED_ID: &str = "aed";

pub type AedLatestResponse = super::common::LatestResponse<super::facility::Aed>;

pub const PUBLIC_TOILET_ID: &str = "public_toilet";

pub type PublicToiletLatestResponse = super::common::LatestResponse<super::facility::PublicToilet>;

pub const LIBRARY_ID: &str = "library";

pub type LibraryLatestResponse = super::common::LatestResponse<super::facility::Library>;

pub const SPORTS_VENUE_ID: &str = "sports_venue";

pub type SportsVenueLatestResponse = super::common::LatestResponse<super::facility::SportsVenue>;

pub const LIBRARY_COUNTY_ID: &str = "library_county";

pub type LibraryCountyLatestResponse =
    super::common::LatestResponse<super::facility::LibraryCounty>;

pub type LibraryCountyHistoryResponse =
    super::common::HistoryResponse<super::facility::LibraryCounty>;
