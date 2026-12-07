#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChildcareCenter {
    pub address: Option<String>,
    pub county_code: Option<String>,
    pub facility_id: Option<String>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dependency {
    pub aging_index: Option<f64>,
    pub area: Option<String>,
    pub child_ratio: Option<f64>,
    pub dependency_ratio: Option<f64>,
    pub elderly_ratio: Option<f64>,
    pub month: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ForeignResident {
    pub county_code: Option<String>,
    pub nationality: Option<String>,
    pub residents: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MigrationMonth {
    pub county_code: Option<String>,
    pub month: Option<String>,
    pub moved_in: Option<i64>,
    pub moved_out: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PopulationYear {
    pub county_code: Option<String>,
    pub female: Option<i64>,
    pub households: Option<i64>,
    pub male: Option<i64>,
    pub population: Option<i64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct School {
    pub address: Option<String>,
    pub code: Option<String>,
    pub county_code: Option<String>,
    pub is_public: Option<bool>,
    pub level: Option<String>,
    pub name: Option<String>,
    pub school_id: Option<String>,
    pub school_year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SchoolStudents {
    pub classes: Option<i64>,
    pub county_code: Option<String>,
    pub level: Option<String>,
    pub school_year: Option<i64>,
    pub students: Option<i64>,
    pub teachers: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VitalMonth {
    pub births: Option<i64>,
    pub county_code: Option<String>,
    pub deaths: Option<i64>,
    pub divorces: Option<i64>,
    pub marriages: Option<i64>,
    pub month: Option<String>,
}

pub const POPULATION_YEAR_ID: &str = "population_year";

pub type PopulationYearLatestResponse =
    super::common::LatestResponse<super::population::PopulationYear>;

pub type PopulationYearHistoryResponse =
    super::common::HistoryResponse<super::population::PopulationYear>;

pub const VITAL_MONTH_ID: &str = "vital_month";

pub type VitalMonthLatestResponse = super::common::LatestResponse<super::population::VitalMonth>;

pub type VitalMonthHistoryResponse = super::common::HistoryResponse<super::population::VitalMonth>;

pub const SCHOOL_ID: &str = "school";

pub type SchoolLatestResponse = super::common::LatestResponse<super::population::School>;

pub const CHILDCARE_CENTER_ID: &str = "childcare_center";

pub type ChildcareCenterLatestResponse =
    super::common::LatestResponse<super::population::ChildcareCenter>;

pub const FOREIGN_RESIDENT_ID: &str = "foreign_resident";

pub type ForeignResidentLatestResponse =
    super::common::LatestResponse<super::population::ForeignResident>;

pub type ForeignResidentHistoryResponse =
    super::common::HistoryResponse<super::population::ForeignResident>;

pub const SCHOOL_STUDENTS_ID: &str = "school_students";

pub type SchoolStudentsLatestResponse =
    super::common::LatestResponse<super::population::SchoolStudents>;

pub type SchoolStudentsHistoryResponse =
    super::common::HistoryResponse<super::population::SchoolStudents>;

pub const DEPENDENCY_ID: &str = "dependency";

pub type DependencyLatestResponse = super::common::LatestResponse<super::population::Dependency>;

pub type DependencyHistoryResponse = super::common::HistoryResponse<super::population::Dependency>;

pub const MIGRATION_MONTH_ID: &str = "migration_month";

pub type MigrationMonthLatestResponse =
    super::common::LatestResponse<super::population::MigrationMonth>;

pub type MigrationMonthHistoryResponse =
    super::common::HistoryResponse<super::population::MigrationMonth>;
