use regex::Regex;
use std::{cmp::Reverse, fmt::format, ops::Deref, println, str::FromStr};

use serde::Deserialize;
// const SC_KEY: &str = "Pb72ranhoyt6gw7hM7TkzUItXlMWSNSo";
const SC_API: &str = "https://api-v2.soundcloud.com";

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
pub struct SCSimplifiedTrack {
    pub id: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCTrack {
    pub id: u64,
    pub title: String,
    pub artwork_url: Option<String>,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub media: SCMedia,
    pub user: SCUser,
    pub full_duration: u64,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCPlaylist {
    pub id: u64,
    pub title: String,
    pub artwork_url: Option<String>,
    pub description: Option<String>,
    pub genre: Option<String>,
    pub user: SCUser,
    pub tracks: Vec<SCSimplifiedTrack>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct SCDlResult {
    pub url: String,
}

pub enum SCResolveResult {
    Track(SCTrack),
    Playlist(SCPlaylist),
}

fn preset_bitrate(preset: &str) -> Option<u32> {
    preset
        .split(|c: char| !c.is_ascii_alphanumeric())
        .map(|token| token.strip_suffix(['k', 'K']).unwrap_or(token))
        .filter(|token| !token.is_empty() && token.chars().all(|c| c.is_ascii_digit()))
        .filter_map(|token| token.parse::<u32>().ok())
        .max()
}

impl SCTrack {
    pub async fn getaac_dl(&self, sc_key: &str) -> Option<(String, u64)> {
        let mut tt: Vec<SCTranscoding> = self
            .media
            .transcodings
            .iter()
            .filter(|v| v.preset.contains("aac"))
            .cloned()
            .collect();

        if tt.is_empty() {
            println!(
                "No AAC transcoding found for track {} ({}), skipping",
                self.id, self.title
            );
            return None;
        }

        tt.sort_by_key(|a| Reverse(preset_bitrate(&a.preset).unwrap_or(0)));
        let best = tt.first().unwrap();
        println!(
            "Chosen transcoding {} ({} kbps)",
            best.preset,
            preset_bitrate(&best.preset).unwrap_or(0)
        );

        let response = match reqwest::get(best.url.clone() + &format!("?client_id={sc_key}")).await
        {
            Ok(v) => v,
            Err(e) => {
                println!("Request error for track {}: {}", self.id, e);
                return None;
            }
        };

        let response: String = match response.text().await {
            Ok(v) => v,
            Err(e) => {
                println!("Cant get text for track {}: {}", self.id, e);
                return None;
            }
        };

        let dl = match serde_json::from_str::<SCDlResult>(&response) {
            Ok(v) => v,
            Err(e) => {
                println!("JSON err for track {}: {}", self.id, e);
                return None;
            }
        };

        Some((dl.url, best.duration))
    }

    pub fn getmp3_dl(&self, sc_key: &str) -> (String, u64) {
        let tt = self
            .media
            .transcodings
            .clone()
            .into_iter()
            .find(|v| v.format.protocol == "progressive" && v.preset.contains("mp3"))
            .expect("No mp3 dl link found!");

        let response: String = reqwest::blocking::get(tt.url + &(format!("?client_id={sc_key}")))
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

pub fn searchup(sc_key: &str, query: &str, max_len: u32) -> Option<SCResponse> {
    let query = urlencoding::encode(query);
    let url = format!("{SC_API}/search/tracks?client_id={sc_key}&q={query}&limit={max_len}");
    // println!("Requesting track list...");
    let response = reqwest::blocking::get(&url).ok()?;
    let response_str: String = response.text().expect("Cant get text");

    serde_json::from_str::<SCResponse>(&response_str).ok()
}

pub fn searchup_track(sc_key: &str, query: &str) -> Option<SCTrack> {
    let res = searchup(sc_key, query, 1)?;
    res.collection.into_iter().next()
}

pub async fn sc_resolve_url(sc_key: &str, url: &str) -> Option<SCResolveResult> {
    let url_enc = urlencoding::encode(url);
    let url = format!("{SC_API}/resolve?url={url_enc}&client_id={sc_key}");
    println!("{url}");
    let response = reqwest::get(&url).await.ok()?;
    let response_str: String = response.text().await.expect("Cant get text");

    let v: serde_json::Value = serde_json::from_str(&response_str).unwrap();
    let kind = v.get("kind").and_then(|val| val.as_str())?;

    match kind {
        k if k == "track" => Some(SCResolveResult::Track(
            serde_json::from_str::<SCTrack>(&response_str).expect("Malformed JSON"),
        )),
        k if k == "playlist" => Some(SCResolveResult::Playlist(
            serde_json::from_str::<SCPlaylist>(&response_str).expect("Malformed JSON"),
        )),
        _ => None,
    }
}

pub async fn get_track_by_id(sc_key: &str, id: u64) -> Option<SCTrack> {
    let url = format!("{SC_API}/tracks/{id}?client_id={sc_key}");
    let response = reqwest::get(&url).await.ok()?;
    let response_str: String = response.text().await.expect("Cant get text");

    let res = serde_json::from_str::<SCTrack>(&response_str);
    if res.is_err() {
        println!("Failed to decode track at {}!", url);
        println!("Error: {}", res.as_ref().err().unwrap());
    }
    res.ok()
}

fn find_last_crossorigin(body: &str) -> Option<String> {
    let mut start_char = body.rfind("<script crossorigin src=\"").unwrap();
    start_char = start_char + body[start_char..body.len()].find("https").unwrap();
    let end_char = start_char + body[start_char..body.len()].find("\"").unwrap();
    Some(body[start_char..end_char].to_string())
}

fn find_client_id(body: &str) -> Option<String> {
    let mut start_char = body.find("client_id:\"").unwrap();
    let end_char = start_char + body[start_char + 12..body.len()].find("\"").unwrap() + 12;

    start_char = start_char + body[start_char..body.len()].find("\"").unwrap() + 1;

    Some(body[start_char..end_char].to_string())
}

pub fn generate_key() -> Option<String> {
    let req = reqwest::blocking::get("https://soundcloud.com/").expect("Request failed");
    let txt = req.text().unwrap();
    let crossorigin = find_last_crossorigin(&txt)?;
    let crs_txt = reqwest::blocking::get(crossorigin)
        .ok()?
        .text()
        .expect("Failed to get text from request");
    find_client_id(&crs_txt)
}
