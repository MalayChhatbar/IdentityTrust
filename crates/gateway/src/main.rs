use std::{net::SocketAddr, sync::Arc};

use anyhow::Context;
use axum::{
    Json, Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::Method,
    response::IntoResponse,
    routing::{get, post},
};
use common::{DashboardEvent, RiskAssessment, SignalEvent};
use futures_util::{SinkExt, StreamExt};
use risk_engine::RiskEngine;
use tokio::sync::{RwLock, broadcast};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing::{info, warn};

#[derive(Clone)]
struct AppState {
    engine: Arc<RiskEngine>,
    events: Arc<RwLock<Vec<DashboardEvent>>>,
    tx: broadcast::Sender<DashboardEvent>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "gateway=info,tower_http=info".into()),
        )
        .init();

    let (tx, _) = broadcast::channel(512);
    let state = AppState {
        engine: Arc::new(RiskEngine::new()),
        events: Arc::new(RwLock::new(Vec::new())),
        tx,
    };

    let cors = CorsLayer::new()
        .allow_origin(tower_http::cors::Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(tower_http::cors::Any);

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/events", post(ingest_event))
        .route("/v1/events/recent", get(recent_events))
        .route("/ws/dashboard", get(dashboard_ws))
        .nest_service("/assets", ServeDir::new("dashboard/assets"))
        .fallback_service(ServeFile::new("dashboard/index.html"))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let addr: SocketAddr = format!("0.0.0.0:{port}")
        .parse()
        .context("parsing bind address")?;
    info!("identity trust gateway listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .context("binding gateway listener")?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "identity-trust-gateway"
    }))
}

async fn ingest_event(
    State(state): State<AppState>,
    Json(event): Json<SignalEvent>,
) -> Json<RiskAssessment> {
    let assessment = state.engine.assess(&event);
    let dashboard_event = DashboardEvent {
        event,
        assessment: assessment.clone(),
    };

    {
        let mut events = state.events.write().await;
        events.push(dashboard_event.clone());
        if events.len() > 200 {
            let overflow = events.len() - 200;
            events.drain(0..overflow);
        }
    }

    if let Err(error) = state.tx.send(dashboard_event) {
        warn!(%error, "no dashboard subscribers received assessment");
    }

    Json(assessment)
}

async fn recent_events(State(state): State<AppState>) -> Json<Vec<DashboardEvent>> {
    Json(state.events.read().await.clone())
}

async fn dashboard_ws(State(state): State<AppState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(move |socket| stream_dashboard(socket, state))
}

async fn stream_dashboard(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    let existing = state.events.read().await.clone();
    for event in existing {
        match serde_json::to_string(&event) {
            Ok(payload) => {
                if sender.send(Message::Text(payload)).await.is_err() {
                    return;
                }
            }
            Err(error) => warn!(%error, "failed to serialize existing dashboard event"),
        }
    }

    loop {
        tokio::select! {
            message = rx.recv() => {
                match message {
                    Ok(event) => match serde_json::to_string(&event) {
                        Ok(payload) => {
                            if sender.send(Message::Text(payload)).await.is_err() {
                                return;
                            }
                        }
                        Err(error) => warn!(%error, "failed to serialize dashboard event"),
                    },
                    Err(error) => {
                        warn!(%error, "dashboard broadcast receive failed");
                        return;
                    }
                }
            }
            client_message = receiver.next() => {
                match client_message {
                    Some(Ok(Message::Close(_))) | None => return,
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        warn!(%error, "dashboard websocket client error");
                        return;
                    }
                }
            }
        }
    }
}
