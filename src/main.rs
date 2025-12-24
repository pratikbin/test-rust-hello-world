use axum::{
    response::{Html, IntoResponse, Json},
    routing::get,
    Router,
};
use serde::Serialize;

#[derive(Serialize)]
struct Message {
    message: String,
    timestamp: u64,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // build our application with a route
    let app = Router::new()
        .route("/", get(handler_home))
        .route("/api/hello", get(handler_api));

    // run it
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    
    println!("Listening on {}", addr);
    axum::serve(listener, app).await.unwrap();
}

async fn handler_home() -> impl IntoResponse {
    Html(r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <meta name="viewport" content="width=device-width, initial-scale=1.0">
            <title>Rust Hello World</title>
            <style>
                body {
                    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
                    display: flex;
                    justify-content: center;
                    align-items: center;
                    height: 100vh;
                    margin: 0;
                    background-color: #f0f0f0;
                    color: #333;
                }
                .container {
                    text-align: center;
                    padding: 2rem;
                    background: white;
                    border-radius: 8px;
                    box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
                }
                code {
                    background: #eee;
                    padding: 0.2rem 0.4rem;
                    border-radius: 4px;
                }
            </style>
        </head>
        <body>
            <div class="container">
                <h1>Hello from Rust! 🦀</h1>
                <p>This is a web page served by Axum.</p>
                <p>Try the API endpoint: <code><a href="/api/hello">/api/hello</a></code></p>
            </div>
        </body>
        </html>
    "#)
}

async fn handler_api() -> impl IntoResponse {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let response = Message {
        message: "Hello World from Rust API!".to_string(),
        timestamp: now,
    };

    Json(response)
}
