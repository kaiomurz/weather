use anyhow::Result;
use rmcp::{ServiceExt, transport::stdio};

mod alert_structures;
mod weather_server;
mod helpers;

use crate::weather_server::Weather;

#[tokio::main]
async fn main() -> Result<()> {
    let service = Weather::new().serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}


// use anyhow::Result;
// use rmcp::{
//     ErrorData, ServerHandler, ServiceExt,
//     handler::server::{router::tool::ToolRouter, tool::schema_for_output, wrapper::Parameters},
//     model::*,
//     schemars::{self, JsonSchema},
//     tool, tool_handler, tool_router,
//     transport::stdio,
// };
// use serde::Deserialize;
// use serde::de::DeserializeOwned;
// use serde::Serialize;