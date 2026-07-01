use std::fmt::Display;

use crate::error::SpotifiersError;

#[derive(Clone, Debug)]
pub enum SpotifyEntityType {
    Track,
    Album,
    Artist,
    Playlist,
    Episode,
    Show,
}

impl Display for SpotifyEntityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Track => "track",
                Self::Album => "album",
                Self::Artist => "artist",
                Self::Playlist => "playlist",
                Self::Episode => "episode",
                Self::Show => "show",
            }
        )
    }
}

impl SpotifyEntityType {
    pub const ALL: [Self; 5] = [
        Self::Track,
        Self::Album,
        Self::Artist,
        Self::Playlist,
        Self::Show,
    ];
}

pub struct SpotifyEntity {
    pub entity_type: SpotifyEntityType,
    pub id: String,
}

impl SpotifyEntity {
    pub fn parse(
        mut value: String,
        type_hint: Option<SpotifyEntityType>,
    ) -> Result<Self, SpotifiersError> {
        value = value.trim().to_string();
        if value.is_empty() {
            Err(SpotifiersError::Url("Inputted url was empty".to_string()))
        } else if let Some(x) = SpotifyEntityType::ALL
            .iter()
            .find(|x| value.contains(&x.to_string()))
        {
            Ok(Self {
                entity_type: x.clone(),
                id: if value.starts_with("spotify:") {
                    // TODO
                    value
                } else {
                    // TODO
                    value
                },
            })
        } else if let Some(x) = type_hint {
            Ok(Self {
                entity_type: x,
                id: value,
            })
        } else {
            Err(SpotifiersError::Url(
                "Type hint is required for a bare Id".to_string(),
            ))
        }
    }

    pub fn as_uri(&self) -> String {
        format!("spotify:{}:{}", self.entity_type, self.id)
    }

    pub fn as_url(&self) -> String {
        format!("https://open.spotify.com/{}/{}", self.entity_type, self.id)
    }

    pub fn as_embed_url(&self) -> String {
        format!(
            "https://open.spotify.com/embed/{}/{}",
            self.entity_type, self.id
        )
    }
}
