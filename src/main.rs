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

mod downloader;
mod scapi;
mod serve;

const SCKEY_PATH: &str = "soundcloud_key.txt";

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
sc-downloader help              - Prints out this information
sc-downloader serve             - Starts up a download server at port 61112
sc-downloader keygen            - Fetches a new public SoundCloud key (and exports it to soundcloud_key.txt)
sc-downloader searchup [name]   - Searches soundcloud for the specified name
sc-downloader dlaac [name/url]  - Downloads an m3u playlist of a track and assembless it using ffmpeg.
                                  You can add noffmpeg argument to disable the assembly and keep only the m3u file
sc-downloader byurl [url]       - Gets track information from URL
sc-downloader byid [url]        - Gets track information from its ID
"
            )
        }
        s if s == "keygen" => {
            let result = scapi::generate_key().expect("Key generation failure");
            println!("Key: {}", result);
            println!("Key saved to {SCKEY_PATH}");
            let mut out = fs::File::create(SCKEY_PATH).expect("failed to create file");
            write!(out, "{}", result);
        }
        s if s == "serve" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                println!("Starting server...");
                serve_server(sc_key(SCKEY_PATH).as_str(), 61112).await;
            });
        }
        s if s == "byid" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let track = rt
                .block_on(scapi::get_track_by_id(
                    &sc_key(SCKEY_PATH),
                    args.get(2).unwrap().parse::<u64>().unwrap(),
                ))
                .expect("Failed to get track by id");
            println!("Metadata: ");
            print_track_metadata(&track);
        }
        s if s == "byurl" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let track = rt
                .block_on(scapi::sc_resolve_url(
                    &sc_key(SCKEY_PATH),
                    args.get(2).unwrap(),
                ))
                .expect("Failed to get track/playlist by url");
            println!("Metadata: ");
            match track {
                Playlist(playlist) => {
                    print_playlist_metadata(&playlist);
                }
                Track(track) => {
                    print_track_metadata(&track);
                }
            }
        }
        s if s == "searchup" => {
            let result = scapi::searchup_track(&sc_key(SCKEY_PATH), args.get(2).unwrap())
                .expect("No track found or key expired!");
            println!("Found track:");
            print_track_metadata(&result);
        }
        s if s == "dlaac" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let result = match args.get(2).unwrap() {
                url if url.starts_with("https://soundcloud") => {
                    rt.block_on(scapi::sc_resolve_url(&sc_key(SCKEY_PATH), url))
                }
                url => scapi::searchup_track(&sc_key(SCKEY_PATH), url)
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
