//! Sending cards to Discord and handling their buttons and menus.

use super::{
    detail::build_detail,
    error::build_error,
    render::render,
    state::{State, county_code},
};
use crate::app::{Context, Data, Error};
use poise::serenity_prelude::{
    self as serenity, ComponentInteraction, ComponentInteractionDataKind, CreateAttachment,
    LightMethod, Request, Route,
};
use serde_json::{Value, json};
use twdash_core::datasets::{Endpoint, Query};
use twdash_render::format;

pub(super) const FLAG_EPHEMERAL: u64 = 1 << 6;
pub(super) const FLAG_COMPONENTS_V2: u64 = 1 << 15;

/// Edits the original interaction response without parsing the reply: serenity 0.12 cannot
/// read Components V2 messages back.
pub(super) async fn edit_original(
    http: &serenity::Http,
    token: &str,
    components: Value,
    attachment: Option<CreateAttachment>,
) -> Result<(), Error> {
    let application_id = http
        .application_id()
        .ok_or("Application ID is not known yet")?;
    let attachments: Vec<Value> = attachment
        .iter()
        .map(|a| json!({"id": 0, "filename": a.filename}))
        .collect();
    let payload = json!({
        "flags": FLAG_COMPONENTS_V2,
        "components": components,
        "attachments": attachments,
        "allowed_mentions": {"parse": []},
    });
    let route = Route::WebhookOriginalInteractionResponse {
        application_id,
        token,
    };
    let mut request = Request::new(route, LightMethod::Patch);
    request = match attachment {
        Some(file) => request.multipart(Some(serenity::Multipart {
            upload: serenity::MultipartUpload::Attachments(vec![file]),
            payload_json: Some(payload.to_string()),
            fields: vec![],
        })),
        None => request.body(Some(serde_json::to_vec(&payload)?)),
    };
    http.request(request).await?;
    Ok(())
}

pub(super) async fn send_rendered(
    http: &serenity::Http,
    data: &Data,
    token: &str,
    state: &mut State,
) -> Result<(), Error> {
    match render(data, state).await {
        Ok(rendered) => edit_original(http, token, rendered.components, rendered.attachment).await,
        Err(message) => edit_original(http, token, build_error(&message), None).await,
    }
}

pub async fn send_dataset(
    ctx: Context<'_>,
    dataset: &str,
    endpoint: Endpoint,
    county: Option<String>,
    site: Option<String>,
    page: Option<u32>,
) -> Result<(), Error> {
    let poise::Context::Application(app) = ctx else {
        ctx.say("請使用斜線指令查詢。").await?;
        return Ok(());
    };
    ctx.defer().await?;
    let token = app.interaction.token.as_str();
    let county = match county_code(county) {
        Ok(county) => county,
        Err(message) => return edit_original(ctx.http(), token, build_error(message), None).await,
    };
    let site = site.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    if site
        .as_ref()
        .is_some_and(|s| s.chars().count() > 100 || s.chars().any(|c| c.is_control() || c == '|'))
        || page == Some(0)
    {
        return edit_original(ctx.http(), token, build_error("測站代碼或頁碼錯誤。"), None).await;
    }
    let site = if matches!(endpoint, Endpoint::Sites) {
        None
    } else {
        site
    };
    let mut state = State::new(
        dataset,
        endpoint,
        county,
        site,
        page.unwrap_or(1),
        ctx.author().id.get(),
    );
    send_rendered(ctx.http(), ctx.data(), token, &mut state).await
}

pub(super) async fn acknowledge(
    http: &serenity::Http,
    interaction: &ComponentInteraction,
    private: bool,
) -> Result<(), Error> {
    let body = if private {
        json!({"type": 5, "data": {"flags": FLAG_EPHEMERAL}})
    } else {
        json!({"type": 6})
    };
    http.create_interaction_response(interaction.id, &interaction.token, &body, vec![])
        .await?;
    Ok(())
}

/// Handles buttons and menus on dataset cards. Returns `false` for other components.
pub async fn handle_component(
    http: &serenity::Http,
    data: &Data,
    interaction: &ComponentInteraction,
) -> Result<bool, Error> {
    let Some((action, mut state)) = State::parse(&interaction.data.custom_id) else {
        return Ok(false);
    };
    let selected = match &interaction.data.kind {
        ComponentInteractionDataKind::StringSelect { values } => values.first().cloned(),
        _ => None,
    };
    let user = interaction.user.id.get();

    if let Some(index) = action
        .strip_prefix('d')
        .and_then(|i| i.parse::<usize>().ok())
    {
        acknowledge(http, interaction, true).await?;
        let response = data
            .datasets
            .request::<Value>(
                &state.dataset,
                state.endpoint,
                Query {
                    county: state.county.clone(),
                    site: state.site.clone(),
                },
            )
            .await;
        let components = match response {
            Ok(response) => build_detail(&state, &response, index).unwrap_or_else(build_error),
            Err(_) => build_error("目前無法取得資訊，請稍後再試。"),
        };
        return edit_original(http, &interaction.token, components, None)
            .await
            .map(|()| true);
    }

    match action.as_str() {
        "c" => {
            state.county = selected.filter(|v| v != "all" && format::county_name(v).is_some());
            state.page = 1;
            state.measure = None;
        }
        "m" => state.measure = selected.and_then(|v| v.parse().ok()),
        _ => {}
    }
    let private = state.owner != user;
    if private {
        state.owner = user;
    }
    acknowledge(http, interaction, private).await?;
    send_rendered(http, data, &interaction.token, &mut state).await?;
    Ok(true)
}
