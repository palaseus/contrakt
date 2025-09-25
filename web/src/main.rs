//! Contrakt Web IDE and Explorer

use warp::Filter;
use std::sync::Arc;
use tokio::sync::RwLock;
use anyhow::Result;
use contrakt_runtime::Blockchain;

/// Web server for Contrakt IDE and Explorer
pub struct WebServer {
    blockchain: Arc<RwLock<Blockchain>>,
    port: u16,
}

impl WebServer {
    /// Create a new web server
    pub fn new(port: u16) -> Self {
        Self {
            blockchain: Arc::new(RwLock::new(Blockchain::new().unwrap())),
            port,
        }
    }
    
    /// Start the web server
    pub async fn start(&self) -> Result<()> {
        println!("Starting Contrakt Web IDE on port {}", self.port);
        
        // CORS filter
        let cors = warp::cors()
            .allow_any_origin()
            .allow_headers(vec!["content-type"])
            .allow_methods(vec!["GET", "POST", "PUT", "DELETE"]);
        
        // API routes
        let api_routes = self.create_api_routes();
        
        // Static file serving
        let static_files = warp::fs::dir("web/static");
        
        // Combine all routes
        let routes = api_routes
            .or(static_files)
            .with(cors);
        
        // Start server
        warp::serve(routes)
            .run(([0, 0, 0, 0], self.port))
            .await;
        
        Ok(())
    }
    
    /// Create API routes
    fn create_api_routes(&self) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
        let _blockchain = Arc::clone(&self.blockchain);
        
        // Health check
        let health = warp::path("health")
            .and(warp::get())
            .map(|| warp::reply::json(&serde_json::json!({"status": "ok"})));
        
        // Get contracts
        let get_contracts = warp::path("api")
            .and(warp::path("contracts"))
            .and(warp::get())
            .map(|| {
                let contracts = serde_json::json!([
                    {
                        "id": "contract_1",
                        "address": "0x123...",
                        "language": "rust",
                        "functions": ["get_value", "increment", "decrement"],
                        "deployed_at": "2024-01-01T00:00:00Z"
                    }
                ]);
                warp::reply::json(&contracts)
            });
        
        // Deploy contract
        let deploy_contract = warp::path("api")
            .and(warp::path("contracts"))
            .and(warp::post())
            .and(warp::body::json())
            .map(|_request: DeployRequest| {
                let result = serde_json::json!({
                    "success": true,
                    "contract_id": "contract_123",
                    "compilation": {
                        "language": "rust",
                        "functions": ["get_value", "increment", "decrement"],
                        "size": 1024,
                        "compilation_time_ms": 500
                    }
                });
                warp::reply::json(&result)
            });
        
        // Call contract function
        let call_contract = warp::path("api")
            .and(warp::path("contracts"))
            .and(warp::path::param::<String>())
            .and(warp::path("call"))
            .and(warp::post())
            .and(warp::body::json())
            .map(|_contract_id: String, _request: CallRequest| {
                let result = serde_json::json!({
                    "success": true,
                    "result": 42
                });
                warp::reply::json(&result)
            });
        
        // Get contract storage
        let get_storage = warp::path("api")
            .and(warp::path("contracts"))
            .and(warp::path::param::<String>())
            .and(warp::path("storage"))
            .and(warp::get())
            .map(|_contract_id: String| {
                let storage = serde_json::json!({
                    "contract_id": "contract_1",
                    "storage": {
                        "counter": "42",
                        "owner": "0xabc...",
                        "balance": "1000"
                    }
                });
                warp::reply::json(&storage)
            });
        
        // Get events
        let get_events = warp::path("api")
            .and(warp::path("events"))
            .and(warp::get())
            .map(|| {
                let events: Vec<serde_json::Value> = vec![];
                warp::reply::json(&events)
            });
        
        // Compile contract
        let compile_contract = warp::path("api")
            .and(warp::path("compile"))
            .and(warp::post())
            .and(warp::body::json())
            .map(|_request: CompileRequest| {
                let result = serde_json::json!({
                    "success": true,
                    "metadata": {
                        "language": "rust",
                        "functions": ["get_value", "increment", "decrement"],
                        "size": 1024,
                        "compilation_time_ms": 500
                    },
                    "wasm_size": 1024
                });
                warp::reply::json(&result)
            });
        
        health
            .or(get_contracts)
            .or(deploy_contract)
            .or(call_contract)
            .or(get_storage)
            .or(get_events)
            .or(compile_contract)
    }
}

/// Request types
#[derive(serde::Deserialize)]
struct DeployRequest {
    _language: String,
    _source: String,
    _address: String,
}

#[derive(serde::Deserialize)]
struct CallRequest {
    _function: String,
    _args: serde_json::Value,
}

#[derive(serde::Deserialize)]
struct CompileRequest {
    _language: String,
    _source: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let port = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3000);
    
    let server = WebServer::new(port);
    server.start().await?;
    
    Ok(())
}