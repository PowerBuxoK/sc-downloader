use std::{
    env, fs,
    io::{self, Write},
    println,
    process::{Command, exit},
};

use crate::{
    downloader::dl_aac, downloader::print_track_metadata, downloader::sc_key, scapi::SCTrack,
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
            println!("Explode yo dick and small your ass,\nget bent loser\nPENIS BLAST!");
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
sc-downloader keygen            - Fetches a new public SoundCloud key (and exports it to soundcloud_key.txt)
sc-downloader searchup [name]   - Searches soundcloud for the specified name
sc-downloader dlaac [name]      - Downloads an m3u playlist of a track and assembless it using ffmpeg.
                                  You can add noffmpeg argument to disable the assembly and keep only the m3u file
sc-downloader dlmp3 [name]      - Downloads an mp3 of a track
"
            )
        }
        s if s == "keygen" => {
            let result = scapi::generate_key().unwrap();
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
            let track = scapi::get_track_by_id(
                &sc_key(SCKEY_PATH),
                args.get(2).unwrap().parse::<u64>().unwrap(),
            )
            .expect("Failed to get track by id");
            println!("Metadata: ");
            print_track_metadata(&track);
        }
        s if s == "byurl" => {
            let rt = tokio::runtime::Runtime::new().unwrap();
            let track = rt
                .block_on(scapi::get_track_by_url(
                    &sc_key(SCKEY_PATH),
                    args.get(2).unwrap(),
                ))
                .expect("Failed to get track by url");
            println!("Metadata: ");
            print_track_metadata(&track);
        }
        s if s == "searchup" => {
            let result = scapi::searchup_track(&sc_key(SCKEY_PATH), args.get(2).unwrap())
                .expect("No track found or key expired!");
            println!("Found track:");
            print_track_metadata(&result);
        }
        s if s == "dlaac" => {
            let result = scapi::searchup_track(&sc_key(SCKEY_PATH), args.get(2).unwrap())
                .expect("No track found or key expired!");
            println!("Found track!");
            print_track_metadata(&result);
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(dl_aac(
                &sc_key(SCKEY_PATH),
                &result,
                args.get(3).is_some_and(|arg| arg == "noffmpeg"),
            ));
        }
        s if s == "dlmp3" => {
            println!(
                "[WARNING][WARNING][WARNING]\nSoundcloud probably got rid of mp3 encoding, so this option probably doesnt work!\n[WARNING][WARNING][WARNING]"
            );
            let result = scapi::searchup_track(&sc_key(SCKEY_PATH), args.get(2).unwrap())
                .expect("No track found or key expired!");
            let filename = result.gen_filename();
            let mp3_link = result.getmp3_dl(&sc_key(SCKEY_PATH));
            println!("Found track:");
            print_track_metadata(&result);
            println!("Downloading track..");
            let result = reqwest::blocking::get(mp3_link.0)
                .expect("Download failed!")
                .bytes()
                .expect("Download failed!");
            println!("Writing...");
            let mut out =
                fs::File::create(format!("./{filename}.mp3")).expect("failed to create file");
            out.write_all(&result).expect("Failed to write balls");
        }
        _ => {
            println!("Invalid mode!");
            exit(-1);
        }
    }
}
