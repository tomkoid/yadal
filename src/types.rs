use std::fmt::Display;

#[derive(Copy, Debug, Clone, PartialEq, Eq)]
pub enum MediaType {
    Track,
    Album,
    Playlist,
    Artist,
}

impl Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MediaType::Track => write!(f, "track"),
            MediaType::Album => write!(f, "album"),
            MediaType::Playlist => write!(f, "playlist"),
            MediaType::Artist => write!(f, "artist"),
        }
    }
}
