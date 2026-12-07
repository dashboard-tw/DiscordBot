#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Election {
    pub area: Option<String>,
    pub cand_no: Option<String>,
    pub elected: Option<bool>,
    pub election_id: Option<String>,
    pub name: Option<String>,
    pub party: Option<String>,
    pub pct: Option<f64>,
    pub votes: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ElectionLive {
    pub cand_no: Option<i64>,
    pub county_code: Option<String>,
    pub elected: Option<bool>,
    pub name: Option<String>,
    pub party: Option<String>,
    pub pct: Option<f64>,
    pub votes: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Referendum {
    pub agree: Option<f64>,
    pub agree_pct: Option<f64>,
    pub case_no: Option<i64>,
    pub disagree: Option<f64>,
    pub electorate: Option<f64>,
    pub passed: Option<bool>,
    pub title: Option<String>,
    pub turnout_pct: Option<f64>,
    pub year: Option<i64>,
}

pub const ELECTION_ID: &str = "election";

pub type ElectionLatestResponse = super::common::LatestResponse<super::election::Election>;

pub const REFERENDUM_ID: &str = "referendum";

pub type ReferendumLatestResponse = super::common::LatestResponse<super::election::Referendum>;

pub const ELECTION_LIVE_ID: &str = "election_live";

pub type ElectionLiveLatestResponse = super::common::LatestResponse<super::election::ElectionLive>;
