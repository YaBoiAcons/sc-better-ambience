//! Reads what an audio file tells about its song.

use std::path::Path;

use base64::{Engine, prelude::BASE64_STANDARD};
use lofty::{
    config::ParseOptions,
    file::TaggedFileExt,
    picture::{MimeType, Picture, PictureType},
    probe::Probe,
    tag::Accessor,
};
use serde::Serialize;

/// Larger pictures would only slow the window down, which shows them small.
const MAX_COVER_BYTES: usize = 12 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Song {
    title: Option<String>,
    artist: Option<String>,
    /// The picture as a `data:` address.
    cover: Option<String>,
}

/// Files without readable tags give an empty song.
pub fn read(path: &Path) -> Song {
    let options = ParseOptions::new().read_properties(false);
    let file = Probe::open(path)
        .and_then(|probe| probe.options(options).guess_file_type().map_err(Into::into))
        .and_then(Probe::read);
    let Ok(file) = file else { return Song::default() };
    let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) else {
        return Song::default();
    };
    let pictures = tag.pictures();
    let front = pictures.iter().find(|picture| picture.pic_type() == PictureType::CoverFront);
    Song {
        title: text(tag.title().as_deref()),
        artist: text(tag.artist().as_deref()),
        cover: front.or(pictures.first()).and_then(address),
    }
}

fn text(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn address(picture: &Picture) -> Option<String> {
    let kind = picture.mime_type().map_or("image/jpeg", MimeType::as_str);
    let data = picture.data();
    (!data.is_empty() && data.len() <= MAX_COVER_BYTES)
        .then(|| format!("data:{kind};base64,{}", BASE64_STANDARD.encode(data)))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// An ID3v2.3 frame.
    fn frame(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let size = u32::try_from(content.len()).expect("is small").to_be_bytes();
        [name.as_slice(), &size, &[0, 0], content].concat()
    }

    #[test]
    fn it_reads_the_tags_of_a_song() {
        let frames = [
            frame(b"TIT2", b"\0 Night Shift "),
            frame(b"TPE1", b"\0The Haulers"),
            frame(b"APIC", b"\0image/png\0\x03\0picture"),
        ]
        .concat();
        let size = u8::try_from(frames.len()).expect("fits into seven bits");
        // One silent MP3 frame with 128 kbit/s and 44.1 kHz follows the tags.
        let mut audio = vec![0xff, 0xfb, 0x90, 0x00];
        audio.resize(417 * 4, 0);
        for start in [417, 834, 1251] {
            audio.copy_within(0..4, start);
        }
        let path = std::env::temp_dir().join(format!("ambience-song-{}.mp3", std::process::id()));
        let head = [b"ID3\x03\0\0\0\0\0".as_slice(), &[size]].concat();
        fs::write(&path, [head, frames, audio].concat()).expect("writes the file");
        let song = read(&path);
        fs::write(&path, b"no music").expect("writes the file");
        let unreadable = read(&path);
        fs::remove_file(&path).expect("removes the file");

        assert_eq!(song.title.as_deref(), Some("Night Shift"));
        assert_eq!(song.artist.as_deref(), Some("The Haulers"));
        assert_eq!(song.cover.as_deref(), Some("data:image/png;base64,cGljdHVyZQ=="));
        assert_eq!(unreadable, Song::default());
    }
}
