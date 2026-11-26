use axum::{
    Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;

use crate::{
    downloader::{dl_aac, dl_playlist_aac},
    scapi::{self, sc_resolve_url},
};

#[derive(Deserialize)]
struct DownloadParams {
    url: String,
    client_id: Option<String>,
    noffmpeg: Option<String>,
}

pub async fn serve_server(client_id: &str, port: u16) {
    // Настройка маршрутов
    let app = Router::new()
        .route("/dl_by_url", get(download_handler))
        .with_state(String::from(client_id))
        .route("/health", get(|| async { "OK" }));
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    println!("Server started at 127.0.0.1:{port}");
    axum::serve(listener, app).await.unwrap();
}

async fn download_handler(
    State(client_id): State<String>,
    Query(params): Query<DownloadParams>,
) -> Result<String, (StatusCode, String)> {
    println!("Got request!");
    let cur_noffmpeg = params.noffmpeg.as_ref().unwrap_or(&String::from("false")) == "true";
    let cur_clid = params.client_id.as_ref().unwrap_or(&client_id);
    let url = &params.url;
    let trc = sc_resolve_url(cur_clid.as_str(), url).await;
    if trc.is_none() {
        return Err((StatusCode::NOT_FOUND, "Not found".to_string()));
    }
    println!("ClID: {cur_clid}   URL: {url}");
    match trc.unwrap() {
        scapi::SCResolveResult::Track(track) => {
            dl_aac(cur_clid, &track, cur_noffmpeg).await;
        }
        scapi::SCResolveResult::Playlist(playlist) => {
            dl_playlist_aac(cur_clid, &playlist, cur_noffmpeg).await;
        }
    }
    Ok(String::from("Ok"))
}
