#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LaborViolation {
    pub authority: Option<String>,
    pub content: Option<String>,
    pub county_code: Option<String>,
    pub decided_on: Option<String>,
    pub doc_no: Option<String>,
    pub fine: Option<f64>,
    pub law: Option<String>,
    pub law_articles: Option<String>,
    pub published_on: Option<String>,
    pub unit_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MigrantCounty {
    pub county_code: Option<String>,
    pub nationality: Option<String>,
    pub workers: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OccInjury {
    pub company: Option<String>,
    pub county_code: Option<String>,
    pub date: Option<String>,
    pub disaster_type: Option<String>,
    pub industry: Option<String>,
    pub victims: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnempCounty {
    pub area: Option<String>,
    pub period: Option<String>,
    pub rate: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WageMonth {
    pub industry: Option<String>,
    pub month: Option<String>,
    pub wage: Option<f64>,
}

pub const UNEMP_COUNTY_ID: &str = "unemp_county";

pub type UnempCountyLatestResponse = super::common::LatestResponse<super::labor::UnempCounty>;

pub const WAGE_MONTH_ID: &str = "wage_month";

pub type WageMonthLatestResponse = super::common::LatestResponse<super::labor::WageMonth>;

pub const OCC_INJURY_ID: &str = "occ_injury";

pub type OccInjuryLatestResponse = super::common::LatestResponse<super::labor::OccInjury>;

pub const LABOR_VIOLATION_ID: &str = "labor_violation";

pub type LaborViolationLatestResponse = super::common::LatestResponse<super::labor::LaborViolation>;

pub type LaborViolationHistoryResponse =
    super::common::HistoryResponse<super::labor::LaborViolation>;

pub const MIGRANT_COUNTY_ID: &str = "migrant_county";

pub type MigrantCountyLatestResponse = super::common::LatestResponse<super::labor::MigrantCounty>;

pub type MigrantCountyHistoryResponse = super::common::HistoryResponse<super::labor::MigrantCounty>;
