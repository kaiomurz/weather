use crate::alert_structures::{Alert, Period};
use anyhow::Result;
use serde::de::DeserializeOwned;
use serde::Serialize;
use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, tool::schema_for_output, wrapper::Parameters},
    model::*,
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
    transport::stdio,
};
const USER_AGENT: &str = "weather-app/0.1";

pub async fn make_nws_request<T: DeserializeOwned>(url: &str) -> Result<T> {
    let client = reqwest::Client::new();
    let rsp = client
        .get(url)
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .header(reqwest::header::ACCEPT, "application/geo+json")
        .send()
        .await?
        .error_for_status()?;

    Ok(rsp.json::<T>().await?)
}

pub fn format_alert(alert: &Alert) -> String {
    format!(
        "Event: {}\nArea: {}\nSeverity: {}\nDescription: {}\nInstructions: {}",
        alert.event, alert.area, alert.severity, alert.description, alert.instructions
    )
}

pub fn format_period(period: &Period) -> String {
    format!(
        "{}:\nTemperature: {}°{}\nWind: {} {}\nForecast: {}",
        period.name,
        period.temperature,
        period.temperature_unit,
        period.wind_speed,
        period.wind_direction,
        period.detailed_forecast
    )
}


/// Build a result carrying both channels.
pub fn dual_channel_result(
    text: String,
    structured: impl Serialize,
) -> Result<CallToolResult, ErrorData> {
    let value = serde_json::to_value(structured).map_err(|e| {
        ErrorData::internal_error(format!("failed to serialize structured content: {e}"), None)
    })?;
    let mut result = CallToolResult::success(vec![ContentBlock::text(text)]);
    result.structured_content = Some(value);
    Ok(result)
}
