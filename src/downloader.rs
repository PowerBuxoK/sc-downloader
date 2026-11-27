use axum::extract::Path;

use crate::scapi::{SCPlaylist, SCSimplifiedTrack, SCTrack, get_track_by_id};

use std::{
    env, fs,
    io::{self, Write},
    println,
    process::{Command, exit},
};

pub fn sc_key(path: &str) -> String {
    let sc_key_full = fs::read_to_string(path)
        .ok()
        .expect("NO SOUNDCLOUD KEY FOUND, RUN sc-downloader keygen\n");
    sc_key_full.trim().to_string()
}

pub fn print_track_metadata(track: &SCTrack) {
    println!("Title: {}", track.title);
    println!("Author: {}", track.user.username);
    println!(
        "Description: {}",
        track.description.as_deref().unwrap_or("None")
    );
    println!("Duration: {}sec", track.full_duration / 1000);
    println!("Author PFP: {}", track.user.avatar_url);
    println!(
        "Artwork link: {}",
        track.artwork_url.as_deref().unwrap_or("None")
    );
}

pub fn print_playlist_metadata(playlist: &SCPlaylist) {
    println!("Title: {}", playlist.title);
    println!("Author: {}", playlist.user.username);
    println!(
        "Description: {}",
        playlist.description.as_deref().unwrap_or("None")
    );
    println!("Author PFP: {}", playlist.user.avatar_url);
    println!(
        "Artwork link: {}",
        playlist.artwork_url.as_deref().unwrap_or("None")
    );
}

pub enum DlOutcome {
    Done,
    Skipped,
    Fatal,
}

pub async fn dl_aac(key: &str, track: &SCTrack, no_ffmpeg: bool) -> DlOutcome {
    let filename = track.gen_filename();
    let ext = if no_ffmpeg { "m3u" } else { "aac" };
    let out_path_aac = format!("./{filename}.{ext}");
    if std::path::Path::new(&out_path_aac).exists() {
        println!("Track {filename} already exists, skipping");
        return DlOutcome::Skipped;
    }
    let Some((m3u_link, _)) = track.getaac_dl(key).await else {
        return DlOutcome::Skipped;
    };
    println!("Downloading track to m3u...");
    let response = match reqwest::get(m3u_link).await {
        Ok(v) => v,
        Err(e) => {
            println!("Download failed: {e}");
            return DlOutcome::Skipped;
        }
    };
    let result = match response.bytes().await {
        Ok(v) => v,
        Err(e) => {
            println!("Download failed: {e}");
            return DlOutcome::Skipped;
        }
    };
    println!("Writing...");
    let out_path_m3u = format!("./{filename}.m3u");
    let mut out = match fs::File::create(&out_path_m3u) {
        Ok(v) => v,
        Err(e) => {
            println!("Failed to create {out_path_m3u}: {e}");
            return DlOutcome::Skipped;
        }
    };
    if let Err(e) = out.write_all(&result) {
        println!("Failed to write {out_path_m3u}: {e}");
        fs::remove_file(&out_path_m3u).ok();
        return DlOutcome::Skipped;
    }
    if no_ffmpeg {
        println!("Skipping AAC stitching, keeping m3u playlist at {out_path_m3u}");
        return DlOutcome::Done;
    }
    let out_path_aac = format!("./{filename}.aac");
    println!("Stitching an AAC together using FFMPEG");
    let ffmpeg = match Command::new("ffmpeg")
        .args([
            "-protocol_whitelist",
            "file,http,https,tcp,tls",
            "-i",
            &out_path_m3u,
            "-c:a",
            "copy",
            &out_path_aac,
        ])
        .output()
    {
        Ok(v) => v,
        Err(e) => {
            println!("FFMPEG could not be started: {e}");
            println!("Keeping the m3u playlist at {out_path_m3u}, stopping the download.");
            return DlOutcome::Fatal;
        }
    };
    if !ffmpeg.status.success() {
        println!("FFMPEG stitching failed with {}!", ffmpeg.status);
        println!(
            "FFMPEG said: {}",
            String::from_utf8_lossy(&ffmpeg.stderr).trim()
        );
        println!("Deleting the broken aac and the m3u playlist.");
        fs::remove_file(&out_path_aac).ok();
        fs::remove_file(out_path_m3u).ok();
        return DlOutcome::Skipped;
    }
    println!("Stitching successful, deleting m3u playlist.");
    if let Err(e) = fs::remove_file(&out_path_m3u) {
        println!("Removing m3u playlist {out_path_m3u} failed: {e}");
    }
    DlOutcome::Done
}

pub async fn dl_aac_from_simple(
    key: &str,
    track: &SCSimplifiedTrack,
    no_ffmpeg: bool,
) -> DlOutcome {
    println!("Simplified track gotten, requesting full track!");
    let Some(full_track) = get_track_by_id(key, track.id).await else {
        println!(
            "Failed to get full track ({}) from its id, skipping",
            track.id
        );
        return DlOutcome::Skipped;
    };
    print_track_metadata(&full_track);
    dl_aac(key, &full_track, no_ffmpeg).await
}

pub async fn dl_playlist_aac(key: &str, playlist: &SCPlaylist, no_ffmpeg: bool) {
    println!("Downloading playlist to aac's!");
    let total = playlist.tracks.len();
    let mut done = 0;
    let mut skipped = 0;
    for (i, track) in playlist.tracks.iter().enumerate() {
        println!("[{} of {total}, track {}]", i + 1, track.id);
        match dl_aac_from_simple(key, track, no_ffmpeg).await {
            DlOutcome::Done => done += 1,
            DlOutcome::Skipped => skipped += 1,
            DlOutcome::Fatal => {
                skipped += 1;
                println!("Stopping, {} tracks left undownloaded.", total - i - 1);
                break;
            }
        }
    }
    println!("Playlist done: {done} downloaded, {skipped} skipped, out of {total}.");
}
