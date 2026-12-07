//! Card state: what a card shows, carried in its components' `custom_id`s.

use twdash_core::{datasets::Endpoint, schema::COUNTIES};
use twdash_render::chart::ChartKind;

pub(super) const PREFIX: &str = "ds";

pub(super) fn county_code(input: Option<String>) -> Result<Option<String>, &'static str> {
    let Some(input) = input
        .map(|s| s.trim().replace('台', "臺"))
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };
    COUNTIES
        .iter()
        .find(|(name, code)| input == *name || input == *code)
        .map(|(_, code)| Some((*code).to_owned()))
        .ok_or("請輸入有效的縣市名稱或代碼，例如臺北市、63000。")
}

/// Everything a card needs to redraw itself, carried in `custom_id`s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    pub dataset: String,
    pub endpoint: Endpoint,
    pub county: Option<String>,
    pub site: Option<String>,
    pub page: u32,
    /// Index into the chart's measure list.
    pub measure: Option<usize>,
    pub chart: Option<ChartKind>,
    /// Who may change the card in place; anyone else gets a private copy.
    pub owner: u64,
}

impl State {
    pub fn new(
        dataset: &str,
        endpoint: Endpoint,
        county: Option<String>,
        site: Option<String>,
        page: u32,
        owner: u64,
    ) -> Self {
        Self {
            dataset: dataset.to_owned(),
            endpoint,
            county,
            site,
            page,
            measure: None,
            chart: None,
            owner,
        }
    }

    /// `ds|action|dataset|l/s|county|page|measure|chart|owner|site`, or `None` past Discord's 100 characters.
    pub fn id(&self, action: &str) -> Option<String> {
        let id = format!(
            "{PREFIX}|{action}|{}|{}|{}|{}|{}|{}|{}|{}",
            self.dataset,
            if matches!(self.endpoint, Endpoint::Sites) {
                's'
            } else {
                'l'
            },
            self.county.as_deref().unwrap_or("-"),
            self.page,
            self.measure.map_or("-".to_owned(), |m| m.to_string()),
            self.chart.map_or('-', ChartKind::code),
            self.owner,
            self.site.as_deref().unwrap_or(""),
        );
        (id.chars().count() <= 100).then_some(id)
    }

    pub fn parse(id: &str) -> Option<(String, Self)> {
        let mut parts = id.splitn(10, '|');
        if parts.next()? != PREFIX {
            return None;
        }
        let action = parts.next()?.to_owned();
        let dataset = parts.next()?.to_owned();
        if dataset.is_empty()
            || !dataset
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return None;
        }
        let endpoint = match parts.next()? {
            "s" => Endpoint::Sites,
            "l" => Endpoint::Latest,
            _ => return None,
        };
        let county = Some(parts.next()?).filter(|c| *c != "-").map(str::to_owned);
        let page = parts.next()?.parse().ok().filter(|p| *p > 0)?;
        let measure = parts.next()?.parse().ok();
        let chart = parts.next()?.chars().next().and_then(ChartKind::from_code);
        let owner = parts.next()?.parse().ok()?;
        let site = parts.next().filter(|s| !s.is_empty()).map(str::to_owned);
        Some((
            action,
            Self {
                dataset,
                endpoint,
                county,
                site,
                page,
                measure,
                chart,
                owner,
            },
        ))
    }

    pub(super) fn with(&self, change: impl FnOnce(&mut Self)) -> Self {
        let mut next = self.clone();
        change(&mut next);
        next
    }
}
