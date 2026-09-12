use regex::Regex;
use std::{fmt::format, ops::Deref};

use serde::Deserialize;
const SC_KEY: &str = "Pb72ranhoyt6gw7hM7TkzUItXlMWSNSo";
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

fn get_last_number(s: &str) -> Option<&str> {
    // Find the end byte index of the last digit block
    let end = s.rfind(|c: char| c.is_ascii_digit())? + 1;

    // Find the start byte index of that same digit block
    let start = s[..end]
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|idx| idx + 1)
        .unwrap_or(0); // If no non-digit before it, start is 0

    Some(&s[start..end])
}

impl SCTrack {
    pub fn getaac_dl(&self) -> (String, u64) {
        let mut tt: Vec<SCTranscoding> = self
            .media
            .transcodings
            .iter()
            .filter(|v| v.preset.contains("aac"))
            .cloned()
            .collect();
        tt.sort_by_key(|a| -get_last_number(&a.preset).unwrap().parse::<i32>().unwrap());

        let response: String = reqwest::blocking::get(
            tt.first().unwrap().clone().url + &(format!("?client_id={SC_KEY}")),
        )
        .expect("Request error")
        .text()
        .expect("Cant get text");

        (
            serde_json::from_str::<SCDlResult>(&response)
                .expect("JSON err")
                .url,
            tt.first().unwrap().duration,
        )
    }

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
    // pub next_href: String,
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

    println!("{url}");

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

pub fn obtain_api_key() -> String {
    let response: String = reqwest::blocking::get("https://soundcloud.com/")
        .expect("Request error")
        .text()
        .expect("Cant extract text from response");

    let res = response.split("<script crossorigin src=\"");

    let urlreg = Regex::new(r"^https?:\/\/(www\.)?[-a-zA-Z0-9@:%._\+~#=]{1,256}\.[a-zA-Z0-9()]{1,6}\b([-a-zA-Z0-9()@:%_\+.~#?&//=]*)$").unwrap();
    for v in res {
        let url = v.replace("\"></script>", "");
        let res = url.split("\n").next().unwrap();
    }

    String::new()
}
