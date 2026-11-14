# Kinda working soundcloud downloader
:rocket::rocket: written in rust btw
(please dont be a dick, this is the first thing ive made in rust)

## USAGE
|Command composition                        | Description                    |
|----|----|
|`sc-downloader help`                 | Prints out help information
|`sc-downloader keygen`               | Fetches a new public SoundCloud key (and exports it to soundcloud_key.txt)
|`sc-downloader searchup [name]`      | Searches soundcloud for the specified name
|`sc-downloader dlaac [name] (dlaac)` | Downloads an m3u playlist of a track and assembless it using ffmpeg. You can add noffmpeg argument to disable the assembly and keep only the m3u file
|`sc-downloader dlmp3 [name]`         | Downloads an mp3 of a track

---
