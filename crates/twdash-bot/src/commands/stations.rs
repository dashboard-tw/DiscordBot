use crate::app::{Context, Error};
use twdash_core::datasets::Endpoint;

#[derive(Debug, Clone, Copy, poise::ChoiceParameter)]
pub enum StationDataset {
    #[name = "氣象站平年值與每日雨量"]
    Climate,
    #[name = "健康氣象"]
    HealthWeather,
    #[name = "浮標與潮位站海況"]
    Marine,
    #[name = "潮汐預報"]
    Tide,
    #[name = "鄉鎮三天天氣預報"]
    Town,
    #[name = "鄉鎮一週天氣預報"]
    TownWeek,
}

impl StationDataset {
    fn id(self) -> &'static str {
        match self {
            Self::Climate => "climate",
            Self::HealthWeather => "health_weather",
            Self::Marine => "marine_obs",
            Self::Tide => "tide_forecast",
            Self::Town => "town_forecast",
            Self::TownWeek => "town_forecast_week",
        }
    }
}

#[doc = "查詢氣候、健康氣象、海況、潮汐與鄉鎮預報的測站清單"]
#[poise::command(rename = "測站清單", slash_command)]
pub async fn stations(
    ctx: Context<'_>,
    #[description = "測站資料類型"] dataset: StationDataset,
    #[description = "縣市名稱或五位數代碼（氣象站平年值不支援）"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    crate::cards::send_dataset(ctx, dataset.id(), Endpoint::Sites, county, None, page).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{Extras, State, build_view};
    use serde_json::json;
    use std::time::Duration;
    use twdash_core::{datasets::DatasetResponse, models::stations};

    #[test]
    fn station_choices_have_labels_fields_and_paginated_cards() {
        let choices = [
            StationDataset::Climate,
            StationDataset::HealthWeather,
            StationDataset::Marine,
            StationDataset::Tide,
            StationDataset::Town,
            StationDataset::TownWeek,
        ];
        assert_eq!(choices.len(), stations::DATASETS.len());
        for choice in choices {
            let id = choice.id();
            let (_, fields) = stations::metadata(id).unwrap();
            assert!(!fields.is_empty());
            let title = twdash_core::presentation::presentation(id).title;
            let fields = twdash_core::presentation::presentation(id).site_fields;
            let row: serde_json::Map<String, serde_json::Value> = fields
                .iter()
                .map(|field| (field.key.into(), json!("測試資料")))
                .collect();
            let response = DatasetResponse {
                body: json!({"data": [row.clone(), row.clone(), row.clone(), row]}),
                cached: true,
                stale: false,
                age: Duration::from_secs(10),
                version: 1,
            };
            let extras = Extras {
                chart: None,
                media: None,
                media_alt: String::new(),
            };
            let state = State::new(id, Endpoint::Sites, None, None, 2, 1);
            let view = build_view(&state, &response, &extras).unwrap().to_string();
            assert!(view.contains(&format!("{title}｜測站清單")), "{view}");
            assert!(build_view(&State { page: 3, ..state }, &response, &extras).is_err());
        }
    }
}
