use std::{
    env, fs,
    io::{self, Write},
    println,
    process::{Command, exit},
};

use crate::{
    downloader::{dl_aac, dl_playlist_aac, print_playlist_metadata, print_track_metadata, sc_key},
    scapi::{
        SCResolveResult::{self, Playlist, Track},
        SCTrack,
    },
    serve::serve_server,
};

mod download_queue;
mod downloader;
mod scapi;
mod serve;

const SCKEY_PATH: &str = "soundcloud_key.txt";

fn need_arg(program: &str, mode: &str, hint: &str) -> ! {
    println!("No argument for {mode}: {hint}");
    println!("Run {program} help");
    exit(-1);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let program = args[0].split("/").last().expect("Somehow no program?!?!?");
    let mode = match args.get(1) {
        None => {
            println!("No argument");
            exit(-1);
        }
        Some(v) => v,
    };

    match mode {
        s if s == "help" || s == "--help" || s == "-h" => {
            println!(
                "
Usage: 
{program} help              - Prints out this information
{program} serve             - Starts up a download server at port 61112
{program} keygen            - Fetches a new public SoundCloud key (and exports it to soundcloud_key.txt)
{program} searchup [name]   - Searches soundcloud for the specified name
{program} dlaac [name/url]  - Downloads a track to AAC (m3u playlist stitched with ffmpeg).
                              A playlist url downloads every track in it.
                              Add the noffmpeg argument to skip the stitching and keep the m3u file
{program} byurl [url]       - Gets track information from URL
{program} byid [id]         - Gets track information from its ID
"
            )
        }
        s if s == "keygen" => {
            let result = scapi::generate_key().expect("Key generation failure");
            println!("Key: {}", result);
            let mut out = fs::File::create(SCKEY_PATH).expect("failed to create file");
            write!(out, "{}", result);
            println!("Key saved to {SCKEY_PATH}");
        }
        s if s == "serve" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                println!("Starting server...");
                serve_server(sc_key(SCKEY_PATH).as_str(), 61112).await;
            });
        }
        s if s == "byid" => {
            let Some(id) = args.get(2).and_then(|v| v.parse::<u64>().ok()) else {
                need_arg(program, "byid", "expected a numeric track id");
            };
            let rt = tokio::runtime::Runtime::new().unwrap();
            let track = rt
                .block_on(scapi::get_track_by_id(&sc_key(SCKEY_PATH), id))
                .expect("Failed to get track by id");
            println!("Metadata: ");
            print_track_metadata(&track);
        }
        s if s == "byurl" => {
            let Some(url) = args.get(2) else {
                need_arg(program, "byurl", "expected a soundcloud url");
            };
            let rt = tokio::runtime::Runtime::new().unwrap();
            let response = rt
                .block_on(scapi::sc_resolve_url(&sc_key(SCKEY_PATH), url))
                .expect("Failed to get track/playlist by url");
            println!("Metadata: ");
            match response {
                Playlist(playlist) => {
                    print_playlist_metadata(&playlist);
                }
                Track(track) => {
                    print_track_metadata(&track);
                }
            }
        }
        s if s == "searchup" => {
            let Some(name) = args.get(2) else {
                need_arg(program, "searchup", "expected a track name");
            };
            let result = scapi::searchup_track(&sc_key(SCKEY_PATH), name)
                .expect("No track found or key expired!");
            println!("Found track:");
            print_track_metadata(&result);
        }
        s if s == "dlaac" => {
            let Some(query) = args.get(2) else {
                need_arg(program, "dlaac", "expected a track name or url");
            };
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = match query {
                url if url.starts_with("https://soundcloud") => {
                    rt.block_on(scapi::sc_resolve_url(&sc_key(SCKEY_PATH), url))
                }
                name => scapi::searchup_track(&sc_key(SCKEY_PATH), name)
                    .map(scapi::SCResolveResult::Track),
            }
            .expect("No track found or key expired!");

            match result {
                Playlist(playlist) => {
                    println!("Found playlist!");
                    print_playlist_metadata(&playlist);
                    let rt = tokio::runtime::Runtime::new().unwrap();
                    rt.block_on(dl_playlist_aac(
                        &sc_key(SCKEY_PATH),
                        &playlist,
                        args.get(3).is_some_and(|arg| arg == "noffmpeg"),
                    ));
                }
                Track(track) => {
                    println!("Found track!");
                    print_track_metadata(&track);
                    let rt = tokio::runtime::Runtime::new().unwrap();
                    rt.block_on(dl_aac(
                        &sc_key(SCKEY_PATH),
                        &track,
                        args.get(3).is_some_and(|arg| arg == "noffmpeg"),
                    ));
                }
            }
        }
        _ => {
            println!("Invalid mode!");
            exit(-1);
        }
    }
}
