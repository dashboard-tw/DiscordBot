#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrimeMonth {
    pub cases: Option<i64>,
    pub category: Option<String>,
    pub county_code: Option<String>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DrugProsecutionMonth {
    pub cases: Option<i64>,
    pub month: Option<String>,
    pub offense: Option<String>,
    pub outcome: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ElderHomeCounty {
    pub area: Option<String>,
    pub beds: Option<i64>,
    pub dementia_beds: Option<i64>,
    pub homes: Option<i64>,
    pub ltc_beds: Option<i64>,
    pub nursing_beds: Option<i64>,
    pub period: Option<String>,
    pub residents: Option<i64>,
    pub settle_beds: Option<i64>,
    pub tube_beds: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LowIncome {
    pub li_households: Option<f64>,
    pub li_persons: Option<f64>,
    pub mli_households: Option<f64>,
    pub mli_persons: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ParentalLeave {
    pub female: Option<f64>,
    pub female_amount: Option<f64>,
    pub male: Option<f64>,
    pub male_amount: Option<f64>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProtectionCase {
    pub cases: Option<i64>,
    pub county_code: Option<String>,
    pub gender: Option<String>,
    pub kind: Option<String>,
    pub relation: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShelterAnimal {
    pub age: Option<String>,
    pub animal_id: Option<i64>,
    pub body_type: Option<String>,
    pub colour: Option<String>,
    pub county_code: Option<String>,
    pub fetched_at: Option<String>,
    pub kind: Option<String>,
    pub open_date: Option<String>,
    pub sex: Option<String>,
    pub shelter: Option<String>,
    pub sterilized: Option<bool>,
    pub variety: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ShelterStats {
    pub accepted: Option<i64>,
    pub adopted: Option<i64>,
    pub county_code: Option<String>,
    pub died: Option<i64>,
    pub euthanized: Option<i64>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct WelfareFacility {
    pub address: Option<String>,
    pub category: Option<String>,
    pub code: Option<String>,
    pub county_code: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub name: Option<String>,
    pub subcategory: Option<String>,
}

pub const SHELTER_ANIMAL_ID: &str = "shelter_animal";

pub type ShelterAnimalLatestResponse = super::common::LatestResponse<super::society::ShelterAnimal>;

pub const SHELTER_STATS_ID: &str = "shelter_stats";

pub type ShelterStatsLatestResponse = super::common::LatestResponse<super::society::ShelterStats>;

pub type ShelterStatsHistoryResponse = super::common::HistoryResponse<super::society::ShelterStats>;

pub const CRIME_MONTH_ID: &str = "crime_month";

pub type CrimeMonthLatestResponse = super::common::LatestResponse<super::society::CrimeMonth>;

pub type CrimeMonthHistoryResponse = super::common::HistoryResponse<super::society::CrimeMonth>;

pub const LOW_INCOME_ID: &str = "low_income";

pub type LowIncomeLatestResponse = super::common::LatestResponse<super::society::LowIncome>;

pub const WELFARE_FACILITY_ID: &str = "welfare_facility";

pub type WelfareFacilityLatestResponse =
    super::common::LatestResponse<super::society::WelfareFacility>;

pub const PARENTAL_LEAVE_ID: &str = "parental_leave";

pub type ParentalLeaveLatestResponse = super::common::LatestResponse<super::society::ParentalLeave>;

pub const PROTECTION_CASE_ID: &str = "protection_case";

pub type ProtectionCaseLatestResponse =
    super::common::LatestResponse<super::society::ProtectionCase>;

pub const ELDER_HOME_COUNTY_ID: &str = "elder_home_county";

pub type ElderHomeCountyLatestResponse =
    super::common::LatestResponse<super::society::ElderHomeCounty>;

pub type ElderHomeCountyHistoryResponse =
    super::common::HistoryResponse<super::society::ElderHomeCounty>;

pub const DRUG_PROSECUTION_MONTH_ID: &str = "drug_prosecution_month";

pub type DrugProsecutionMonthLatestResponse =
    super::common::LatestResponse<super::society::DrugProsecutionMonth>;

pub type DrugProsecutionMonthHistoryResponse =
    super::common::HistoryResponse<super::society::DrugProsecutionMonth>;
