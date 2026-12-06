
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Deserialize)]
pub struct AlertsResponse {
    pub features: Vec<AlertFeature>,
}

#[derive(Debug, Deserialize)]
pub struct AlertFeature {
    pub properties: AlertsProperties,
}

#[derive(Debug, Deserialize)]
pub struct AlertsProperties {
    pub event: Option<String>,
    #[serde(rename = "areaDesc")]
    pub area_desc: Option<String>,
    pub severity: Option<String>,
    pub description: Option<String>,
    pub instruction: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PointsResponse {
    pub properties: PointsProperties,
}

#[derive(Debug, Deserialize)]
pub struct PointsProperties {
    pub forecast: String,
}

#[derive(Debug, Deserialize)]
pub struct ForecastResponse {
    pub properties: ForecastProperties,
}

#[derive(Debug, Deserialize)]
pub struct ForecastProperties {
    pub periods: Vec<ForecastPeriod>,
}

#[derive(Debug, Deserialize)]
pub struct ForecastPeriod {
    pub name: String,
    pub temperature: i32,
    #[serde(rename = "temperatureUnit")]
    pub temperature_unit: String,
    #[serde(rename = "windSpeed")]
    pub wind_speed: String,
    #[serde(rename = "windDirection")]
    pub wind_direction: String,
    #[serde(rename = "detailedForecast")]
    pub detailed_forecast: String,
}

/// One element of `get_alerts`' structured content. Declaring `Vec<Alert>` as
/// the output schema makes `structuredContent` a top-level JSON array rather
/// than an object wrapping one, which revision 2026-07-28 is the first to allow.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Alert {
    /// The kind of weather event.
    pub event: String,
    /// The area the alert covers.
    pub area: String,
    /// How severe the event is.
    pub severity: String,
    /// What is happening.
    pub description: String,
    /// What people in the area should do.
    pub instructions: String,
}

/// `get_forecast`' structured content: the object case.
#[derive(Debug, Serialize, JsonSchema)]
pub struct Forecast {
    /// Latitude the forecast is for.
    pub latitude: f32,
    /// Longitude the forecast is for.
    pub longitude: f32,
    /// The forecast periods, soonest first.
    pub periods: Vec<Period>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Period {
    pub name: String,
    pub temperature: i32,
    pub temperature_unit: String,
    pub wind_speed: String,
    pub wind_direction: String,
    pub detailed_forecast: String,
}
