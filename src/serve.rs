use axum::{
    Router,
    extract::{FromRef, Query, State},
    http::StatusCode,
    routing::get,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    download_queue::{
        self, Job,
        JobStatus::{self, InProgress, None},
        JobTrack::{self, Playlist, SimpleTrack, Track},
        QueueState,
    },
    downloader::{DlOutcome, dl_aac, dl_aac_from_simple, dl_playlist_aac},
    scapi::{self, sc_resolve_url},
};

#[derive(Deserialize)]
struct DownloadParams {
    url: String,
    client_id: Option<String>,
    noffmpeg: Option<String>,
}

#[derive(Clone)]
struct AppState {
    client_id: String,
    tx: UnboundedSender<download_queue::Job>,
}

pub async fn serve_server(client_id: &str, port: u16) {
    // Download queue
    let queue = Arc::new(download_queue::QueueState::new());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<download_queue::Job>();
    let tx_inside = tx.clone();
    let queue_inside = queue.clone();
    tokio::spawn(async move {
        while let Some(mut job) = rx.recv().await {
            let id = job.id();
            {
                let mut j = queue_inside.jobs.lock().unwrap();
                if j.contains_key(&job.id()) {
                    match j[&job.id()].status {
                        JobStatus::Queued | JobStatus::InProgress => {
                            println!("Tried to queue an already queued track.");
                            continue;
                        }
                        _ => {}
                    }
                }
                println!("Sending {} to queue...", job.id());
                job.status = InProgress;
                j.insert(id, job.clone());
            }
            let outcome = match &job.track {
                SimpleTrack(track) => {
                    dl_aac_from_simple(job.client_id.as_str(), track, job.no_ffmpeg).await
                }
                Track(track) => dl_aac(job.client_id.as_str(), track, job.no_ffmpeg).await,
                // TODO: (maybe) make tracks go through the queue
                Playlist(playlist) => {
                    let total = playlist.tracks.len() as u64;
                    let mut done = 0;
                    for (i, t) in playlist.tracks.iter().enumerate() {
                        {
                            let mut j = queue_inside.jobs.lock().unwrap();
                            if let Some(job) = j.get_mut(&id) {
                                job.progress = i as u64;
                            }
                            if j.get(&t.id)
                                .is_some_and(|e| matches!(e.status, JobStatus::InProgress))
                            {
                                continue;
                            }
                        }
                        match dl_aac_from_simple(job.client_id.as_str(), t, job.no_ffmpeg).await {
                            DlOutcome::Done => done += 1,
                            DlOutcome::Skipped => {}
                            DlOutcome::Fatal => break,
                        }
                    }
                    if done > 0 {
                        DlOutcome::Done
                    } else {
                        DlOutcome::Skipped
                    }
                }
            };
            let mut j = queue_inside.jobs.lock().unwrap();
            j.get_mut(&id).unwrap().status = match &outcome {
                DlOutcome::Done => JobStatus::Done,
                DlOutcome::Fatal => JobStatus::Fail,
                DlOutcome::Skipped => JobStatus::Skip,
            }
        }
    });

    // Настройка маршрутов
    let app = Router::new()
        .route("/dl_by_url", get(download_handler))
        .with_state(AppState {
            client_id: String::from(client_id),
            tx,
        })
        .route("/queue", get(queue_handler))
        .with_state(queue.clone())
        .route("/health", get(|| async { "OK" }));
    let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{port}"))
        .await
        .unwrap();
    println!("Server started at 127.0.0.1:{port}");
    axum::serve(listener, app).await.unwrap();
}

async fn download_handler(
    State(appstate): State<AppState>,
    Query(params): Query<DownloadParams>,
) -> Result<String, (StatusCode, String)> {
    println!("Got request!");
    let cur_noffmpeg = params.noffmpeg.as_ref().unwrap_or(&String::from("false")) == "true";
    let cur_clid = params.client_id.as_ref().unwrap_or(&appstate.client_id);
    let url = &params.url;
    let trc = sc_resolve_url(cur_clid.as_str(), url).await;
    if trc.is_none() {
        return Err((StatusCode::NOT_FOUND, "Not found".to_string()));
    }
    println!("ClID: {cur_clid}   URL: {url}");
    match trc.unwrap() {
        scapi::SCResolveResult::Track(track) => {
            // dl_aac(cur_clid, &track, cur_noffmpeg).await;
            match appstate.tx.send(Job::new(
                JobTrack::Track(track),
                cur_clid.clone(),
                cur_noffmpeg,
            )) {
                Ok(_) => {}
                Err(error) => {
                    println!("Error: {}", error);
                }
            };
        }
        scapi::SCResolveResult::Playlist(playlist) => {
            match appstate.tx.send(Job::new(
                JobTrack::Playlist(playlist),
                cur_clid.clone(),
                cur_noffmpeg,
            )) {
                Ok(_) => {}
                Err(error) => {
                    println!("Error: {}", error);
                }
            };
        }
    }
    Ok(String::from("Ok"))
}

async fn queue_handler(
    State(queue_state): State<Arc<QueueState>>,
) -> Result<String, (StatusCode, String)> {
    let mut response = format!("Total tracks: {}\n", queue_state.jobs.lock().unwrap().len());
    for (i, (id, job)) in queue_state.jobs.lock().unwrap().iter().enumerate() {
        response += format!("{}: ", id).as_str();
        response += match job.status {
            JobStatus::None => "unholy state of nothingness",
            JobStatus::Queued => "queued",
            JobStatus::Done => "done",
            JobStatus::InProgress => "downloading",
            JobStatus::Skip => "skipped",
            JobStatus::Fail => "fail",
        };
        response += "\n"
    }
    Ok(response)
}
