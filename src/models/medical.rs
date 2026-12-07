#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CancerIncidence {
    pub area: Option<String>,
    pub asr: Option<f64>,
    pub cancer: Option<String>,
    pub cases: Option<f64>,
    pub sex: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CdcWeekly {
    pub cases: Option<i64>,
    pub county_code: Option<String>,
    pub disease: Option<String>,
    pub week: Option<i64>,
    pub week_start: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DeathCause {
    pub cause: Option<String>,
    pub county_code: Option<String>,
    pub deaths: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DengueDaily {
    pub cases: Option<i64>,
    pub county_code: Option<String>,
    pub imported: Option<bool>,
    pub onset_date: Option<String>,
    pub town: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DrugClaim {
    pub months: Option<i64>,
    pub name: Option<String>,
    pub qty: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DrugRecall {
    pub batch: Option<String>,
    pub grade: Option<String>,
    pub holder: Option<String>,
    pub license_no: Option<String>,
    pub product: Option<String>,
    pub reason: Option<String>,
    pub recalled_on: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EmsMonth {
    pub county_code: Option<String>,
    pub item: Option<String>,
    pub kind: Option<String>,
    pub month: Option<String>,
    pub value: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ErCrowding {
    pub county_code: Option<String>,
    pub hosp_id: Option<String>,
    pub hosp_name: Option<String>,
    pub national_pct: Option<f64>,
    pub quarter: Option<String>,
    pub ratio_pct: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FoodRejection {
    pub disposal: Option<String>,
    pub hs_code: Option<String>,
    pub origin: Option<String>,
    pub product: Option<String>,
    pub published_on: Option<String>,
    pub reason: Option<String>,
    pub received_on: Option<String>,
    pub rejection_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HomeCare {
    pub county_code: Option<String>,
    pub hosp_id: Option<String>,
    pub hosp_name: Option<String>,
    pub lead: Option<bool>,
    pub team_code: Option<String>,
    pub team_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImagingDevice {
    pub age_years: Option<i64>,
    pub brand: Option<String>,
    pub county_code: Option<String>,
    pub hosp_id: Option<String>,
    pub hosp_name: Option<String>,
    pub kind: Option<String>,
    pub model: Option<String>,
    pub spec: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LtcFacility {
    pub abc: Option<String>,
    pub address: Option<String>,
    pub beds: Option<i64>,
    pub county_code: Option<String>,
    pub facility_id: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
    pub residents: Option<i64>,
    pub services: Option<String>,
    pub town_code: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MedicalFacility {
    pub address: Option<String>,
    pub contract_end: Option<String>,
    pub county_code: Option<String>,
    pub departments: Option<String>,
    pub facility_id: Option<String>,
    pub kind: Option<String>,
    pub level: Option<String>,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub services: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NhiIndicator {
    pub county_code: Option<String>,
    pub hosp_id: Option<String>,
    pub hosp_name: Option<String>,
    pub indicator: Option<String>,
    pub quarter: Option<String>,
    pub value_pct: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NhiVisit {
    pub county_code: Option<String>,
    pub disease: Option<String>,
    pub total: Option<i64>,
    pub visit_type: Option<String>,
    pub visits: Option<i64>,
    pub week: Option<i64>,
    pub week_start: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SelfPayItem {
    pub category: Option<String>,
    pub county_code: Option<String>,
    pub func_class: Option<String>,
    pub hosp_id: Option<String>,
    pub hosp_name: Option<String>,
    pub item_code: Option<String>,
    pub name: Option<String>,
    pub nhi_points: Option<f64>,
    pub price: Option<f64>,
}

pub const MEDICAL_FACILITY_ID: &str = "medical_facility";

pub type MedicalFacilityLatestResponse =
    super::common::LatestResponse<super::medical::MedicalFacility>;

pub const LTC_FACILITY_ID: &str = "ltc_facility";

pub type LtcFacilityLatestResponse = super::common::LatestResponse<super::medical::LtcFacility>;

pub const FOOD_REJECTION_ID: &str = "food_rejection";

pub type FoodRejectionLatestResponse = super::common::LatestResponse<super::medical::FoodRejection>;

pub type FoodRejectionHistoryResponse =
    super::common::HistoryResponse<super::medical::FoodRejection>;

pub const DENGUE_DAILY_ID: &str = "dengue_daily";

pub type DengueDailyLatestResponse = super::common::LatestResponse<super::medical::DengueDaily>;

pub type DengueDailyHistoryResponse = super::common::HistoryResponse<super::medical::DengueDaily>;

pub const NHI_VISIT_ID: &str = "nhi_visit";

pub type NhiVisitLatestResponse = super::common::LatestResponse<super::medical::NhiVisit>;

pub type NhiVisitHistoryResponse = super::common::HistoryResponse<super::medical::NhiVisit>;

pub const ER_CROWDING_ID: &str = "er_crowding";

pub type ErCrowdingLatestResponse = super::common::LatestResponse<super::medical::ErCrowding>;

pub const NHI_INDICATOR_ID: &str = "nhi_indicator";

pub type NhiIndicatorLatestResponse = super::common::LatestResponse<super::medical::NhiIndicator>;

pub const IMAGING_DEVICE_ID: &str = "imaging_device";

pub type ImagingDeviceLatestResponse = super::common::LatestResponse<super::medical::ImagingDevice>;

pub const SELF_PAY_ITEM_ID: &str = "self_pay_item";

pub type SelfPayItemLatestResponse = super::common::LatestResponse<super::medical::SelfPayItem>;

pub const HOME_CARE_ID: &str = "home_care";

pub type HomeCareLatestResponse = super::common::LatestResponse<super::medical::HomeCare>;

pub const DRUG_CLAIM_ID: &str = "drug_claim";

pub type DrugClaimLatestResponse = super::common::LatestResponse<super::medical::DrugClaim>;

pub const DEATH_CAUSE_ID: &str = "death_cause";

pub type DeathCauseLatestResponse = super::common::LatestResponse<super::medical::DeathCause>;

pub const CANCER_INCIDENCE_ID: &str = "cancer_incidence";

pub type CancerIncidenceLatestResponse =
    super::common::LatestResponse<super::medical::CancerIncidence>;

pub const CDC_WEEKLY_ID: &str = "cdc_weekly";

pub type CdcWeeklyLatestResponse = super::common::LatestResponse<super::medical::CdcWeekly>;

pub type CdcWeeklyHistoryResponse = super::common::HistoryResponse<super::medical::CdcWeekly>;

pub const DRUG_RECALL_ID: &str = "drug_recall";

pub type DrugRecallLatestResponse = super::common::LatestResponse<super::medical::DrugRecall>;

pub type DrugRecallHistoryResponse = super::common::HistoryResponse<super::medical::DrugRecall>;

pub const EMS_MONTH_ID: &str = "ems_month";

pub type EmsMonthLatestResponse = super::common::LatestResponse<super::medical::EmsMonth>;

pub type EmsMonthHistoryResponse = super::common::HistoryResponse<super::medical::EmsMonth>;
