#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BuildingPermit {
    pub area: Option<String>,
    pub cases: Option<f64>,
    pub floor_area: Option<f64>,
    pub home_cases: Option<f64>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RealEstate {
    pub area_m2: Option<f64>,
    pub building_type: Option<String>,
    pub county_code: Option<String>,
    pub deal_date: Option<String>,
    pub district: Option<String>,
    pub kind: Option<String>,
    pub main_use: Option<String>,
    pub rooms: Option<i64>,
    pub season: Option<String>,
    pub serial: Option<String>,
    pub special: Option<bool>,
    pub target: Option<String>,
    pub total_price: Option<i64>,
    pub unit_price: Option<f64>,
}

pub const REAL_ESTATE_ID: &str = "real_estate";

pub type RealEstateLatestResponse = super::common::LatestResponse<super::land::RealEstate>;

pub type RealEstateHistoryResponse = super::common::HistoryResponse<super::land::RealEstate>;

pub const BUILDING_PERMIT_ID: &str = "building_permit";

pub type BuildingPermitLatestResponse = super::common::LatestResponse<super::land::BuildingPermit>;
