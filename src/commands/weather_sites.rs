use crate::{
    bot::{Context, Error},
    http::datasets::Endpoint,
};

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
#[poise::command(slash_command)]
pub async fn stations(
    ctx: Context<'_>,
    #[description = "測站資料類型"] dataset: StationDataset,
    #[description = "縣市名稱或五位數代碼（氣象站平年值不支援）"] county: Option<String>,
    #[description = "顯示頁碼"] page: Option<u32>,
) -> Result<(), Error> {
    super::datasets::send_dataset(ctx, dataset.id(), Endpoint::Sites, county, None, page).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        commands::datasets::build_embed, http::datasets::DatasetResponse, models::stations,
    };
    use serde_json::json;
    use std::time::Duration;

    #[test]
    fn station_choices_have_labels_fields_and_paginated_embeds() {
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
            let (title, fields) = stations::metadata(id).unwrap();
            assert!(!fields.is_empty());
            let row: serde_json::Map<String, serde_json::Value> = fields
                .iter()
                .map(|(key, _, _)| ((*key).into(), json!("測試資料")))
                .collect();
            let response = DatasetResponse {
                body: json!({"data": [row.clone(), row.clone(), row.clone(), row]}),
                cached: true,
                age: Duration::from_secs(10),
            };
            let embed =
                serde_json::to_value(build_embed(id, Endpoint::Sites, &response, 2).unwrap())
                    .unwrap();
            assert_eq!(embed["title"], format!("{title}｜測站清單"));
            assert!(!embed["fields"].as_array().unwrap().is_empty());
            assert!(build_embed(id, Endpoint::Sites, &response, 3).is_err());
        }
    }
}
