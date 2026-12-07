#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BusinessCount {
    pub count: Option<f64>,
    pub county_code: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CompanyCounty {
    pub area: Option<String>,
    pub closed_capital: Option<f64>,
    pub closed_count: Option<f64>,
    pub month: Option<String>,
    pub new_capital: Option<f64>,
    pub new_count: Option<f64>,
    pub total_capital: Option<f64>,
    pub total_count: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cpi {
    pub idx: Option<f64>,
    pub item: Option<String>,
    pub level: Option<i64>,
    pub month: Option<String>,
    pub parent: Option<String>,
    pub yoy: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EconIndicator {
    pub month: Option<String>,
    pub series: Option<String>,
    pub value: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IncomeTown {
    pub county_code: Option<String>,
    pub households: Option<i64>,
    pub income_k: Option<i64>,
    pub mean_k: Option<i64>,
    pub median_k: Option<i64>,
    pub town: Option<String>,
    pub year: Option<i64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IndustryStat {
    pub industry: Option<String>,
    pub month: Option<String>,
    pub value: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InvoicePrizeCounty {
    pub county_code: Option<String>,
    pub invoices: Option<i64>,
    pub period: Option<String>,
    pub prize_code: Option<String>,
    pub prize_name: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MarketDaily {
    pub date: Option<String>,
    pub series: Option<String>,
    pub value: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TaxRevenue {
    pub amount: Option<f64>,
    pub month: Option<String>,
    pub tax: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Trade {
    pub exports: Option<f64>,
    pub imports: Option<f64>,
    pub month: Option<String>,
}

pub const ECON_INDICATOR_ID: &str = "econ_indicator";

pub type EconIndicatorLatestResponse =
    super::common::LatestResponse<super::business::EconIndicator>;

pub type EconIndicatorHistoryResponse =
    super::common::HistoryResponse<super::business::EconIndicator>;

pub const INCOME_TOWN_ID: &str = "income_town";

pub type IncomeTownLatestResponse = super::common::LatestResponse<super::business::IncomeTown>;

pub type IncomeTownHistoryResponse = super::common::HistoryResponse<super::business::IncomeTown>;

pub const TAX_REVENUE_ID: &str = "tax_revenue";

pub type TaxRevenueLatestResponse = super::common::LatestResponse<super::business::TaxRevenue>;

pub const COMPANY_COUNTY_ID: &str = "company_county";

pub type CompanyCountyLatestResponse =
    super::common::LatestResponse<super::business::CompanyCounty>;

pub const MARKET_DAILY_ID: &str = "market_daily";

pub type MarketDailyLatestResponse = super::common::LatestResponse<super::business::MarketDaily>;

pub const TRADE_ID: &str = "trade";

pub type TradeLatestResponse = super::common::LatestResponse<super::business::Trade>;

pub const INDUSTRY_STAT_ID: &str = "industry_stat";

pub type IndustryStatLatestResponse = super::common::LatestResponse<super::business::IndustryStat>;

pub const CPI_ID: &str = "cpi";

pub type CpiLatestResponse = super::common::LatestResponse<super::business::Cpi>;

pub type CpiHistoryResponse = super::common::HistoryResponse<super::business::Cpi>;

pub const BUSINESS_COUNT_ID: &str = "business_count";

pub type BusinessCountLatestResponse =
    super::common::LatestResponse<super::business::BusinessCount>;

pub type BusinessCountHistoryResponse =
    super::common::HistoryResponse<super::business::BusinessCount>;

pub const INVOICE_PRIZE_COUNTY_ID: &str = "invoice_prize_county";

pub type InvoicePrizeCountyLatestResponse =
    super::common::LatestResponse<super::business::InvoicePrizeCounty>;

pub type InvoicePrizeCountyHistoryResponse =
    super::common::HistoryResponse<super::business::InvoicePrizeCounty>;
