use std::sync::LazyLock;

use regex::Regex;

use crate::types::MediaType;

const TIDAL_REGEX_UUID: &str = r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}";
static TIDAL_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?xi)
        ^(?:
            (?:https?://)?(?:www\.|listen\.)?tidal\.com/(?:browse/)?
            (?P<kind>track|album|playlist|artist)(/(?<album_name>[[[:alnum:]]-%]+))?/(?P<id>\d+|{TIDAL_REGEX_UUID})
            (?:/u|\?.*)?/?
          |
            (?P<raw>\d+|{TIDAL_REGEX_UUID})
        )$"
    ))
    .unwrap()
});

pub struct Target {
    pub id: String,
    pub media_type: Option<MediaType>,
    #[allow(dead_code)]
    pub album_name: Option<String>,
}

impl Target {
    pub fn new(id: String, media_type: Option<MediaType>, album_name: Option<String>) -> Self {
        Self {
            id,
            media_type,
            album_name,
        }
    }
}

fn parse_one(value: &str) -> Option<Target> {
    let caps = TIDAL_REGEX.captures(value)?;

    if let Some(raw) = caps.name("raw") {
        let typ = if raw.as_str().contains('-') {
            Some(MediaType::Playlist)
        } else {
            None
        };

        return Some(Target::new(raw.as_str().to_owned(), typ, None));
    }

    let typ = match caps["kind"].to_ascii_lowercase().as_str() {
        "track" => Some(MediaType::Track),
        "album" => Some(MediaType::Album),
        "playlist" => Some(MediaType::Playlist),
        "artist" => Some(MediaType::Artist),
        _ => None,
    };
    let album_name = caps.name("album_name").map(|x| x.as_str().to_string());

    Some(Target::new(caps["id"].to_owned(), typ, album_name))
}

/// Parses TIDAL input (URL or ID) and returns Vec<Media>
///
/// Supports nearly all formats in a TIDAL URL, as well as a raw ID/UUID
pub fn parse_id_input<S: AsRef<str>>(input: &[S]) -> Option<Vec<Target>> {
    input.iter().map(|s| parse_one(s.as_ref().trim())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_track_url() {
        let targets = parse_id_input(&["https://tidal.com/track/437468401"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "437468401");
        assert!(matches!(target.media_type, Some(MediaType::Track)));
    }

    #[test]
    fn test_parse_track_url_with_universal_marker_slash() {
        let targets = parse_id_input(&["https://tidal.com/track/437468401/u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "437468401");
        assert!(matches!(target.media_type, Some(MediaType::Track)));
    }

    #[test]
    fn test_parse_track_url_with_universal_marker_question_mark() {
        let targets = parse_id_input(&["https://tidal.com/track/437468401?u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "437468401");
        assert!(matches!(target.media_type, Some(MediaType::Track)));
    }

    #[test]
    fn test_parse_album_url() {
        let targets = parse_id_input(&["https://tidal.com/album/55130630"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "55130630");
        assert!(matches!(target.media_type, Some(MediaType::Album)));
    }

    #[test]
    fn test_parse_artist_url() {
        let targets = parse_id_input(&["https://tidal.com/artist/28026079/u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].id, "28026079");
        assert!(matches!(targets[0].media_type, Some(MediaType::Artist)));
    }

    #[test]
    fn test_parse_album_url_with_name() {
        let targets = parse_id_input(&["https://tidal.com/album/music-2/269899035"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "269899035");
        assert_eq!(target.album_name, Some("music-2".to_string()));
        assert!(matches!(target.media_type, Some(MediaType::Album)));
    }
    #[test]
    fn test_parse_album_url_with_name_complex() {
        let targets = parse_id_input(&[
            "https://tidal.com/album/%E6%AE%AF-%E6%AD%BB%E3%81%B8%E8%80%BD%E3%82%8B%E6%83%B3%E3%81%84%E3%81%AF%E6%88%AE%E8%BE%B1%E3%81%99%E3%82%89%E5%96%B0%E3%82%89%E3%81%84-%E5%BD%BC%E6%96%B9%E3%81%AE%E7%94%9F%E3%82%92%E6%84%9B%E3%81%99%E3%82%8B%E7%82%BA%E3%81%AB%E5%91%BD%E3%82%92%E8%AE%83%E3%81%88%E3%82%8B/301122737",
        ]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "301122737");
        assert_eq!(target.album_name, Some("%E6%AE%AF-%E6%AD%BB%E3%81%B8%E8%80%BD%E3%82%8B%E6%83%B3%E3%81%84%E3%81%AF%E6%88%AE%E8%BE%B1%E3%81%99%E3%82%89%E5%96%B0%E3%82%89%E3%81%84-%E5%BD%BC%E6%96%B9%E3%81%AE%E7%94%9F%E3%82%92%E6%84%9B%E3%81%99%E3%82%8B%E7%82%BA%E3%81%AB%E5%91%BD%E3%82%92%E8%AE%83%E3%81%88%E3%82%8B".to_string()));
        assert!(matches!(target.media_type, Some(MediaType::Album)));
    }

    #[test]
    fn test_parse_album_url_with_universal_marker_slash() {
        let targets = parse_id_input(&["https://tidal.com/album/55130630/u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "55130630");
        assert!(matches!(target.media_type, Some(MediaType::Album)));
    }

    #[test]
    fn test_parse_album_url_with_universal_marker_question_mark() {
        let targets = parse_id_input(&["https://tidal.com/album/55130630?u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "55130630");
        assert!(matches!(target.media_type, Some(MediaType::Album)));
    }

    #[test]
    fn test_parse_playlist_url() {
        let targets =
            parse_id_input(&["https://tidal.com/playlist/aa692128-2954-4fe1-b5a1-4ede1add485d"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "aa692128-2954-4fe1-b5a1-4ede1add485d");
        assert!(matches!(target.media_type, Some(MediaType::Playlist)));
    }

    #[test]
    fn test_parse_playlist_url_with_universal_marker_question_mark() {
        let targets =
            parse_id_input(&["https://tidal.com/playlist/aa692128-2954-4fe1-b5a1-4ede1add485d?u"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "aa692128-2954-4fe1-b5a1-4ede1add485d");
        assert!(matches!(target.media_type, Some(MediaType::Playlist)));
    }

    #[test]
    fn test_parse_numeric_id() {
        let targets = parse_id_input(&["437468401"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "437468401");
        assert!(target.media_type.is_none());
    }

    #[test]
    fn test_parse_uuid_id() {
        let targets = parse_id_input(&["aa692128-2954-4fe1-b5a1-4ede1add485d"]);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 1);
        let target = &targets[0];
        assert_eq!(target.id, "aa692128-2954-4fe1-b5a1-4ede1add485d");
        assert!(matches!(target.media_type, Some(MediaType::Playlist)));
    }

    #[test]
    fn test_parse_multiple_targets() {
        let input = [
            "437468401",
            "aa692128-2954-4fe1-b5a1-4ede1add485d",
            "https://tidal.com/album/55130630",
        ];
        let targets = parse_id_input(&input);
        assert!(targets.is_some());
        let targets = targets.unwrap();
        assert_eq!(targets.len(), 3);

        assert_eq!(targets[0].id, "437468401");
        assert!(targets[0].media_type.is_none());

        assert_eq!(targets[1].id, "aa692128-2954-4fe1-b5a1-4ede1add485d");
        assert!(matches!(targets[1].media_type, Some(MediaType::Playlist)));

        assert_eq!(targets[2].id, "55130630");
        assert!(matches!(targets[2].media_type, Some(MediaType::Album)));
    }
}
