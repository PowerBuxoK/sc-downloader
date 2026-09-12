use std::{
    env,
    fs::File,
    io::{self, Write},
    process::exit,
};

mod scapi;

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

    let argument = match args.get(2) {
        None => {
            println!("Bruh");
            exit(-1);
        }
        Some(v) => v,
    };

    match mode {
        s if s == "searchup" => {
            let result = scapi::searchup_track(argument).expect("No track found!");
            let mp3_link = result.getmp3_dl();
            println!("Found track:");
            println!("Title: {}", result.title);
            println!("Author: {}", result.user.username);
            println!("Description: {}", result.description);
            println!("Duration: {}sec", mp3_link.1 / 1000);
            println!("Author PFP: {}", result.user.avatar_url);
            println!("Artwork link: {}", result.artwork_url);
            println!("Download link: {}", mp3_link.0);
        }
        s if s == "dlm3u" => {
            let result = scapi::searchup_track(argument).expect("No track found!");
            let filename = result.gen_filename();
            let mp3_link = result.getaac_dl();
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
            let mut out = File::create(format!("./{filename}.m3u")).expect("failed to create file");
            out.write_all(&result).expect("Failed to write balls");
        }
        s if s == "dl" => {
            let result = scapi::searchup_track(argument).expect("No track found!");
            let filename = result.gen_filename();
            let mp3_link = result.getmp3_dl();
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
            let mut out = File::create(format!("./{filename}.mp3")).expect("failed to create file");
            out.write_all(&result).expect("Failed to write balls");
        }
        _ => {
            println!("Invalid mode!");
            exit(-1);
        }
    }
}
