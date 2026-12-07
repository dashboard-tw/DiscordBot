#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AgriDisasterCrop {
    pub area_ha: Option<f64>,
    pub county_code: Option<String>,
    pub crop: Option<String>,
    pub disaster: Option<String>,
    pub kind: Option<String>,
    pub loss_area_ha: Option<f64>,
    pub month: Option<i64>,
    pub tons: Option<f64>,
    pub value_k: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CropOutput {
    pub crop: Option<String>,
    pub output: Option<f64>,
    pub value: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FarmPrice {
    pub avg_price: Option<f64>,
    pub category: Option<String>,
    pub crop: Option<String>,
    pub markets: Option<i64>,
    pub trade_date: Option<String>,
    pub volume: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Fishery {
    pub area: Option<String>,
    pub fishery: Option<String>,
    pub tons: Option<f64>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct HogTrade {
    pub day: Option<String>,
    pub head: Option<i64>,
    pub market: Option<String>,
    pub price: Option<f64>,
    pub weight_kg: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PoultryPrice {
    pub broiler_large: Option<f64>,
    pub broiler_retail: Option<f64>,
    pub broiler_small: Option<f64>,
    pub day: Option<String>,
    pub egg_farm: Option<f64>,
    pub egg_transport: Option<f64>,
}

pub const FARM_PRICE_ID: &str = "farm_price";

pub type FarmPriceLatestResponse = super::common::LatestResponse<super::agriculture::FarmPrice>;

pub type FarmPriceHistoryResponse = super::common::HistoryResponse<super::agriculture::FarmPrice>;

pub const POULTRY_PRICE_ID: &str = "poultry_price";

pub type PoultryPriceLatestResponse =
    super::common::LatestResponse<super::agriculture::PoultryPrice>;

pub type PoultryPriceHistoryResponse =
    super::common::HistoryResponse<super::agriculture::PoultryPrice>;

pub const HOG_TRADE_ID: &str = "hog_trade";

pub type HogTradeLatestResponse = super::common::LatestResponse<super::agriculture::HogTrade>;

pub type HogTradeHistoryResponse = super::common::HistoryResponse<super::agriculture::HogTrade>;

pub const CROP_OUTPUT_ID: &str = "crop_output";

pub type CropOutputLatestResponse = super::common::LatestResponse<super::agriculture::CropOutput>;

pub const FISHERY_ID: &str = "fishery";

pub type FisheryLatestResponse = super::common::LatestResponse<super::agriculture::Fishery>;

pub const AGRI_DISASTER_CROP_ID: &str = "agri_disaster_crop";

pub type AgriDisasterCropLatestResponse =
    super::common::LatestResponse<super::agriculture::AgriDisasterCrop>;

pub type AgriDisasterCropHistoryResponse =
    super::common::HistoryResponse<super::agriculture::AgriDisasterCrop>;
