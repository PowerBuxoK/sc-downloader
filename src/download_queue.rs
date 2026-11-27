use std::{
    collections::HashMap,
    sync::{Mutex, mpsc},
};

use crate::{
    download_queue::JobTrack::{Playlist, SimpleTrack, Track},
    scapi,
};

#[derive(Clone)]
pub enum JobTrack {
    SimpleTrack(scapi::SCSimplifiedTrack),
    Track(scapi::SCTrack),
    Playlist(scapi::SCPlaylist),
}

#[derive(Clone)]
pub enum JobStatus {
    None,
    Queued,
    InProgress,
    Done,
    Fail,
    Skip,
}

#[derive(Clone)]
pub struct Job {
    pub track: JobTrack,
    pub client_id: String,
    pub no_ffmpeg: bool,
    pub status: JobStatus,
    pub progress: u64,
}

impl Job {
    pub fn new(track: JobTrack, client_id: String, no_ffmpeg: bool) -> Self {
        Self {
            track,
            client_id,
            no_ffmpeg,
            status: JobStatus::None,
            progress: 0,
        }
    }
    pub fn id(&self) -> u64 {
        match &self.track {
            SimpleTrack(track) => track.id,
            Track(track) => track.id,
            Playlist(playlist) => playlist.id,
        }
    }
}

// TODO: Separate track IDs and playlist IDs
pub struct QueueState {
    pub jobs: Mutex<HashMap<u64, Job>>,
}

impl QueueState {
    pub fn new() -> Self {
        Self {
            jobs: Mutex::new(HashMap::new()),
        }
    }
}
