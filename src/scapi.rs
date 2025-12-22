use regex::Regex;
use std::{fmt::format, ops::Deref};

use serde::Deserialize;
const SC_KEY: &str = "dH1Xed1fpITYonugor6sw39jvdq58M3h";
const SC_API: &str = "https://api-v2.soundcloud.com/search/tracks";

#[derive(Debug, Deserialize, Clone)]
pub struct SCUser {
    pub avatar_url: String,
    pub username: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCTranscodingFormat {
    pub protocol: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCTranscoding {
    pub url: String,
    pub preset: String,
    pub duration: u64,
    pub format: SCTranscodingFormat,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCMedia {
    pub transcodings: Vec<SCTranscoding>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCTrack {
    pub title: String,
    pub artwork_url: String,
    pub description: String,
    pub genre: String,
    pub media: SCMedia,
    pub user: SCUser,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCDlResult {
    pub url: String,
}

impl SCTrack {
    pub fn getmp3_dl(&self) -> (String, u64) {
        let tt = self
            .media
            .transcodings
            .clone()
            .into_iter()
            .find(|v| v.format.protocol == "progressive" && v.preset.contains("mp3"))
            .expect("No mp3 dl link found!");

        let response: String = reqwest::blocking::get(tt.url + &(format!("?client_id={SC_KEY}")))
            .expect("Request error")
            .text()
            .expect("Cant get text");

        (
            serde_json::from_str::<SCDlResult>(&response)
                .expect("JSON err")
                .url,
            tt.duration,
        )
    }
    pub fn gen_filename(&self) -> String {
        let re = Regex::new("[a-z0-9- !@#$%^()]").unwrap();
        let artist = &self.user.username;
        let title = &self.title;
        format!("{artist}-{title}")
            .to_lowercase()
            .chars()
            .filter(|v| re.is_match(&v.to_string()))
            .collect()
    }
}

#[derive(Debug, Deserialize)]
pub struct SCResponse {
    pub collection: Vec<SCTrack>,
    pub total_results: u64,
    pub next_href: String,
    pub query_urn: String,
}

pub fn searchup(query: &str, max_len: u32) -> SCResponse {
    let query = urlencoding::encode(query);
    let url = format!("{SC_API}?client_id={SC_KEY}&q={query}&limit={max_len}");
    println!("Requesting track list...");
    let response: String = reqwest::blocking::get(&url)
        .expect("Request error")
        .text()
        .expect("Cant get text");

    serde_json::from_str::<SCResponse>(&response).unwrap_or_else(|err| {
        panic!(
            "JSON was not well-formatted\nURL:{}\nJSON:\n{}\nError:{}",
            &url, response, err
        )
    })
}

pub fn searchup_track(query: &str) -> Option<SCTrack> {
    let res = searchup(query, 1).collection;
    res.into_iter().next()
}
