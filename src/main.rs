use std::{
    env, fs,
    io::{self, Write},
    println,
    process::{Command, exit},
};

mod scapi;

const SCKEY_PATH: &str = "soundcloud_key.txt";

fn main() {
    let args: Vec<String> = env::args().collect();

    fn sc_key() -> String {
        let sc_key_full = fs::read_to_string(SCKEY_PATH)
            .ok()
            .expect("NO SOUNDCLOUD KEY FOUND, RUN sc-downloader keygen\n");
        sc_key_full.trim().to_string()
    }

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
        s if s == "searchup" => {
            let result = scapi::searchup_track(&sc_key(), args.get(2).unwrap())
                .expect("No track found or key expired!");
            let mp3_link = result.getmp3_dl(&sc_key());
            println!("Found track:");
            println!("Title: {}", result.title);
            println!("Author: {}", result.user.username);
            println!("Description: {}", result.description);
            println!("Duration: {}sec", mp3_link.1 / 1000);
            println!("Author PFP: {}", result.user.avatar_url);
            println!("Artwork link: {}", result.artwork_url);
            println!("Download link: {}", mp3_link.0);
        }
        s if s == "dlaac" => {
            let result = scapi::searchup_track(&sc_key(), args.get(2).unwrap())
                .expect("No track found or key expired!");
            let filename = result.gen_filename();
            let mp3_link = result.getaac_dl(&sc_key());
            println!("Found track:");
            println!("Title: {}", result.title);
            println!("Author: {}", result.user.username);
            println!("Duration: {}sec", mp3_link.1 / 1000);
            println!("Downloading track..");
            let result = reqwest::blocking::get(mp3_link.0)
                .expect("Download failed!")
                .bytes()
                .expect("Download failed!");
            println!("Writing...");
            let out_path_m3u = format!("./{filename}.m3u");
            let mut out = fs::File::create(&out_path_m3u).expect("failed to create file");
            out.write_all(&result).expect("Failed to write balls");
            let out_path_aac = format!("./{filename}.aac");
            if args.get(3).is_some() && args.get(3).unwrap() == "noffmpeg" {
                println!("Skipping AAC stitcing");
            }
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
        s if s == "dlmp3" => {
            println!(
                "[WARNING][WARNING][WARNING]\nSoundcloud probably got rid of mp3 encoding, so this option probably doesnt work!\n[WARNING][WARNING][WARNING]"
            );
            let result = scapi::searchup_track(&sc_key(), args.get(2).unwrap())
                .expect("No track found or key expired!");
            let filename = result.gen_filename();
            let mp3_link = result.getmp3_dl(&sc_key());
            println!("Found track:");
            println!("Title: {}", result.title);
            println!("Author: {}", result.user.username);
            println!("Duration: {}sec", mp3_link.1 / 1000);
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
