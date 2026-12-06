use anyhow::Result;
use rmcp::{
    ErrorData, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, tool::schema_for_output, wrapper::Parameters},
    model::*,
    schemars::{self, JsonSchema},
    tool, tool_handler, tool_router,
    transport::stdio,
};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde::Serialize;


use crate::alert_structures::*;
use crate::helpers::*;

const NWS_API_BASE: &str = "https://api.weather.gov";

#[derive(serde::Deserialize, JsonSchema)]
pub struct MCPForecastRequest {
    /// Latitude of the location.
    pub latitude: f32,
    /// Longitude of the location.
    pub longitude: f32,
}

#[derive(serde::Deserialize, JsonSchema)]
pub struct MCPAlertRequest {
    /// Two-letter US state code (e.g. CA, NY).
    pub state: String,
}

#[derive(Clone)]
pub struct Weather {
    pub tool_router: ToolRouter<Weather>,
}

#[tool_router(router = tool_router)]
impl Weather {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(
        description = "Get weather alerts for a US state.",
        output_schema = schema_for_output::<Vec<Alert>>()
    )]
    pub async fn get_alerts(
        &self,
        Parameters(MCPAlertRequest { state }): Parameters<MCPAlertRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let state = state.to_uppercase();
        let url = format!("{NWS_API_BASE}/alerts/active/area/{state}");

        let Ok(data) = make_nws_request::<AlertsResponse>(&url).await else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(format!(
                "Unable to fetch alerts for {state}."
            ))]));
        };

        // An empty result is an empty array, not an error.
        let alerts: Vec<Alert> = data
            .features
            .into_iter()
            .map(|feature| {
                let props = feature.properties;
                Alert {
                    event: props.event.unwrap_or_else(|| "Unknown".into()),
                    area: props.area_desc.unwrap_or_else(|| "Unknown".into()),
                    severity: props.severity.unwrap_or_else(|| "Unknown".into()),
                    description: props
                        .description
                        .unwrap_or_else(|| "No description available".into()),
                    instructions: props
                        .instruction
                        .unwrap_or_else(|| "No specific instructions provided".into()),
                }
            })
            .collect();

        let text = if alerts.is_empty() {
            "No active alerts for this state.".to_string()
        } else {
            alerts
                .iter()
                .map(format_alert)
                .collect::<Vec<_>>()
                .join("\n---\n")
        };

        dual_channel_result(text, &alerts)
    }

    #[tool(
        description = "Get weather forecast for a location.",
        output_schema = schema_for_output::<Forecast>()
    )]
    pub async fn get_forecast(
        &self,
        Parameters(MCPForecastRequest {
            latitude,
            longitude,
        }): Parameters<MCPForecastRequest>,
    ) -> Result<CallToolResult, ErrorData> {
        let points_url = format!("{NWS_API_BASE}/points/{latitude},{longitude}");
        let Ok(points_data) = make_nws_request::<PointsResponse>(&points_url).await else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(
                "Unable to fetch forecast data for this location.",
            )]));
        };

        let forecast_url = points_data.properties.forecast;
        let Ok(forecast_data) = make_nws_request::<ForecastResponse>(&forecast_url).await else {
            return Ok(CallToolResult::error(vec![ContentBlock::text(
                "Unable to fetch detailed forecast.",
            )]));
        };

        let forecast = Forecast {
            latitude,
            longitude,
            periods: forecast_data
                .properties
                .periods
                .into_iter()
                .take(5) // Next 5 periods only
                .map(|p| Period {
                    name: p.name,
                    temperature: p.temperature,
                    temperature_unit: p.temperature_unit,
                    wind_speed: p.wind_speed,
                    wind_direction: p.wind_direction,
                    detailed_forecast: p.detailed_forecast,
                })
                .collect(),
        };

        let text = forecast
            .periods
            .iter()
            .map(format_period)
            .collect::<Vec<_>>()
            .join("\n---\n");

        dual_channel_result(text, &forecast)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Weather {
    fn get_info(&self) -> ServerConfig {
        let mut info = ServerConfig::default();
        // Without this the server reports rmcp's own crate name and version
        // rather than its own.
        info.server_info = Implementation::new("weather", "1.0.0");
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info
    }
}