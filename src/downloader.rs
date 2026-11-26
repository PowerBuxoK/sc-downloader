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

pub async fn dl_aac(key: &str, track: &SCTrack, no_ffmpeg: bool) {
    let filename = track.gen_filename();
    let m3u_link = track.getaac_dl(key).await;
    println!("Downloading track to m3u...");
    let result = reqwest::get(m3u_link.0)
        .await
        .expect("Download failed!")
        .bytes()
        .await
        .expect("Download failed!");
    println!("Writing...");
    let out_path_m3u = format!("./{filename}.m3u");
    let mut out = fs::File::create(&out_path_m3u).expect("failed to create file");
    out.write_all(&result).expect("Failed to write balls");
    if no_ffmpeg {
        println!("Skipping AAC stitching, keeping m3u playlist at {out_path_m3u}");
        return;
    }
    let out_path_aac = format!("./{filename}.aac");
    println!("Stitching an AAC together using FFMPEG");
    Command::new("ffmpeg")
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
        .expect("FFMPEG export failed, keeping m3u playlist.");
    println!("Stitching successful, deleting m3u playlist.");
    fs::remove_file(out_path_m3u).expect("Removing m3u playlist somehow failed!");
}

pub async fn dl_aac_from_simple(key: &str, track: &SCSimplifiedTrack, no_ffmpeg: bool) {
    println!("Simplified track gotten, requesting full track!");
    let full_track = get_track_by_id(key, track.id).await;
    if full_track.is_none() {
        println!(
            "Failed to get full track ({}) from its id, skipping",
            track.id
        );
        return;
    }
    print_track_metadata(full_track.as_ref().unwrap());
    dl_aac(key, &full_track.unwrap(), no_ffmpeg).await
}

pub async fn dl_playlist_aac(key: &str, playlist: &SCPlaylist, no_ffmpeg: bool) {
    println!("Downloading playlist to aac's!");
    for track in &playlist.tracks {
        dl_aac_from_simple(key, track, no_ffmpeg).await
    }
}
