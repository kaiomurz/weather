# Weather MCP Server

A Rust [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) server that provides US weather data through the [National Weather Service API](https://www.weather.gov/documentation/services-web-api).

The server communicates over standard input/output (stdio), making it suitable for MCP-compatible desktop and CLI clients.

## Features

- Fetch active weather alerts for a US state
- Fetch the next five forecast periods for geographic coordinates
- Return human-readable text and structured JSON content
- Send the required User-Agent and GeoJSON headers to the NWS API

## Available tools

### `get_alerts`

Returns active National Weather Service alerts for a US state.

**Parameters**

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `state` | string | Yes | Two-letter US state code, such as `CA`, `NY`, or `TX` |

**Example**

```json
{
  "state": "CA"
}
```

### `get_forecast`

Returns up to five forecast periods for a latitude and longitude.

**Parameters**

| Name | Type | Required | Description |
| --- | --- | --- | --- |
| `latitude` | number | Yes | Latitude of the location |
| `longitude` | number | Yes | Longitude of the location |

**Example**

```json
{
  "latitude": 37.7749,
  "longitude": -122.4194
}
```

## Requirements

- Rust and Cargo (edition 2024)
- Network access to `https://api.weather.gov`

## Run

Build and start the server:

```bash
cargo run
```

The executable reads MCP requests from stdin and writes MCP responses to stdout. Do not write unrelated logs or prompts to stdout, because they may interfere with protocol messages.

## Development

Check and compile the project:

```bash
cargo check
```

Run tests:

```bash
cargo test
```

Format the source:

```bash
cargo fmt
```

Build an executable:

```bash
cargo build
```

The binary will be available at `target/debug/weather`.

## MCP client configuration

Configure an MCP-compatible client to launch the compiled binary over stdio:

```json
{
  "mcpServers": {
    "weather": {
      "command": "/absolute/path/to/weather",
      "args": []
    }
  }
}
```

Before using the configuration, replace `/absolute/path/to/weather` with the absolute path to `target/debug/weather` or a release build.

Example:

```json
{
  "mcpServers": {
    "weather": {
      "command": "/Users/your-name/projects/weather/target/debug/weather",
      "args": []
    }
  }
}
```

## Project structure

```text
src/
├── main.rs              # Starts the MCP stdio service
├── weather_server.rs    # Tool definitions and server implementation
├── alert_structures.rs  # NWS and MCP response data structures
└── helpers.rs           # HTTP requests and result formatting
```

## How it works

`get_alerts` requests active alerts from:

```text
https://api.weather.gov/alerts/active/area/{STATE}
```

`get_forecast` first resolves a forecast endpoint with:

```text
https://api.weather.gov/points/{LATITUDE},{LONGITUDE}
```

It then requests that forecast endpoint and returns the five earliest periods.

Both tools provide formatted text content and structured content, allowing clients to display the response or process it as JSON.

## Dependencies

- [`rmcp`](https://crates.io/crates/rmcp) — MCP server framework
- [`tokio`](https://crates.io/crates/tokio) — asynchronous runtime
- [`reqwest`](https://crates.io/crates/reqwest) — HTTP client
- [`serde`](https://crates.io/crates/serde) / [`serde_json`](https://crates.io/crates/serde_json) — JSON serialization
- [`anyhow`](https://crates.io/crates/anyhow) — error handling

## License

Add your preferred license here before distributing the project.
