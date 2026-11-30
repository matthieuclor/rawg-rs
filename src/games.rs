use std::collections::HashMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::{
    Client, Developer, Error, Genre, Id, ListQuery, Page, Publisher, Reference, Store, Tag,
    client::NONE,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rating {
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub count: u64,
    #[serde(default)]
    pub percent: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Requirements {
    pub minimum: Option<String>,
    pub recommended: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GamePlatform {
    pub platform: Reference,
    #[serde(default, deserialize_with = "crate::serde_helpers::date")]
    pub released_at: Option<NaiveDate>,
    pub requirements: Option<Requirements>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameParentPlatform {
    pub platform: Reference,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameStoreLink {
    pub id: Option<u64>,
    pub url: Option<String>,
    pub store: Store,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShortScreenshot {
    pub id: i64,
    pub image: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MetacriticPlatform {
    #[serde(default)]
    pub metascore: u32,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub id: u64,
    #[serde(default)]
    pub slug: String,
    pub name: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::date")]
    pub released: Option<NaiveDate>,
    #[serde(default)]
    pub tba: bool,
    pub background_image: Option<String>,
    #[serde(default)]
    pub rating: f64,
    #[serde(default)]
    pub rating_top: u32,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub ratings: Vec<Rating>,
    #[serde(default)]
    pub ratings_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::count")]
    pub reviews_text_count: u64,
    #[serde(default)]
    pub added: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub added_by_status: HashMap<String, u64>,
    pub metacritic: Option<u32>,
    #[serde(default)]
    pub playtime: u32,
    #[serde(default)]
    pub suggestions_count: u64,
    pub updated: Option<String>,
    pub esrb_rating: Option<Reference>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub platforms: Vec<GamePlatform>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub parent_platforms: Vec<GameParentPlatform>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub genres: Vec<Genre>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub stores: Vec<GameStoreLink>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub tags: Vec<Tag>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub short_screenshots: Vec<ShortScreenshot>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameDetails {
    pub id: u64,
    #[serde(default)]
    pub slug: String,
    pub name: String,
    pub name_original: Option<String>,
    pub description: Option<String>,
    pub description_raw: Option<String>,
    pub metacritic: Option<u32>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub metacritic_platforms: Vec<MetacriticPlatform>,
    pub metacritic_url: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::date")]
    pub released: Option<NaiveDate>,
    #[serde(default)]
    pub tba: bool,
    pub updated: Option<String>,
    pub background_image: Option<String>,
    pub background_image_additional: Option<String>,
    pub website: Option<String>,
    #[serde(default)]
    pub rating: f64,
    #[serde(default)]
    pub rating_top: u32,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub ratings: Vec<Rating>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub reactions: HashMap<String, u64>,
    #[serde(default)]
    pub added: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub added_by_status: HashMap<String, u64>,
    #[serde(default)]
    pub playtime: u32,
    #[serde(default)]
    pub screenshots_count: u64,
    #[serde(default)]
    pub movies_count: u64,
    #[serde(default)]
    pub creators_count: u64,
    #[serde(default)]
    pub achievements_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::count")]
    pub parent_achievements_count: u64,
    pub reddit_url: Option<String>,
    pub reddit_name: Option<String>,
    pub reddit_description: Option<String>,
    pub reddit_logo: Option<String>,
    #[serde(default)]
    pub reddit_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::count")]
    pub twitch_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::count")]
    pub youtube_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::count")]
    pub reviews_text_count: u64,
    #[serde(default)]
    pub ratings_count: u64,
    #[serde(default)]
    pub suggestions_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub alternative_names: Vec<String>,
    #[serde(default)]
    pub parents_count: u64,
    #[serde(default)]
    pub additions_count: u64,
    #[serde(default)]
    pub game_series_count: u64,
    pub esrb_rating: Option<Reference>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub platforms: Vec<GamePlatform>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub parent_platforms: Vec<GameParentPlatform>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub genres: Vec<Genre>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub stores: Vec<GameStoreLink>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub tags: Vec<Tag>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub developers: Vec<Developer>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub publishers: Vec<Publisher>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamMember {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    pub image: Option<String>,
    pub image_background: Option<String>,
    #[serde(default)]
    pub games_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub positions: Vec<Reference>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Screenshot {
    pub id: i64,
    pub image: String,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub is_deleted: bool,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameStore {
    pub id: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::string_or_number")]
    pub game_id: String,
    #[serde(default, deserialize_with = "crate::serde_helpers::string_or_number")]
    pub store_id: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Achievement {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub image: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::string_or_number")]
    pub percent: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trailer {
    pub id: u64,
    pub name: String,
    pub preview: Option<String>,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub data: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RedditPost {
    pub id: u64,
    pub name: String,
    pub text: Option<String>,
    pub image: Option<String>,
    pub url: Option<String>,
    pub username: Option<String>,
    pub username_url: Option<String>,
    pub created: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TwitchStream {
    pub id: u64,
    #[serde(default)]
    pub external_id: u64,
    pub name: String,
    pub description: Option<String>,
    pub created: Option<String>,
    pub published: Option<String>,
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub view_count: u64,
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thumbnail {
    pub url: String,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YoutubeVideo {
    pub id: u64,
    #[serde(default)]
    pub external_id: String,
    pub channel_id: Option<String>,
    pub channel_title: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub created: Option<String>,
    #[serde(default)]
    pub view_count: u64,
    #[serde(default)]
    pub comments_count: u64,
    #[serde(default)]
    pub like_count: u64,
    #[serde(default)]
    pub dislike_count: u64,
    #[serde(default)]
    pub favorite_count: u64,
    #[serde(default, deserialize_with = "crate::serde_helpers::or_default")]
    pub thumbnails: HashMap<String, Thumbnail>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct GamesQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_precise: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_exact: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_platforms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platforms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stores: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub developers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publishers: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genres: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creators: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dates: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platforms_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metacritic: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_collection: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_additions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_parents: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_game_series: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_stores: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<String>,
}

impl GamesQuery {
    pub fn search(query: impl Into<String>) -> Self {
        Self {
            search: Some(query.into()),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct GamesApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn game(&self, id: impl Into<Id>) -> GameApi<'_> {
        GameApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn games(&self) -> GamesApi<'_> {
        GamesApi { client: self }
    }
}

impl GameApi<'_> {
    pub async fn details(&self) -> Result<GameDetails, Error> {
        self.client.get(&self.path(""), NONE).await
    }

    pub async fn additions(&self, query: &ListQuery) -> Result<Page<Game>, Error> {
        self.client.get(&self.path("/additions"), query).await
    }

    pub async fn development_team(&self, query: &ListQuery) -> Result<Page<TeamMember>, Error> {
        self.client
            .get(&self.path("/development-team"), query)
            .await
    }

    pub async fn game_series(&self, query: &ListQuery) -> Result<Page<Game>, Error> {
        self.client.get(&self.path("/game-series"), query).await
    }

    pub async fn parent_games(&self, query: &ListQuery) -> Result<Page<Game>, Error> {
        self.client.get(&self.path("/parent-games"), query).await
    }

    pub async fn screenshots(&self, query: &ListQuery) -> Result<Page<Screenshot>, Error> {
        self.client.get(&self.path("/screenshots"), query).await
    }

    pub async fn stores(&self, query: &ListQuery) -> Result<Page<GameStore>, Error> {
        self.client.get(&self.path("/stores"), query).await
    }

    pub async fn achievements(&self, query: &ListQuery) -> Result<Page<Achievement>, Error> {
        self.client.get(&self.path("/achievements"), query).await
    }

    pub async fn trailers(&self, query: &ListQuery) -> Result<Page<Trailer>, Error> {
        self.client.get(&self.path("/movies"), query).await
    }

    pub async fn reddit(&self, query: &ListQuery) -> Result<Page<RedditPost>, Error> {
        self.client.get(&self.path("/reddit"), query).await
    }

    pub async fn suggested(&self, query: &ListQuery) -> Result<Page<Game>, Error> {
        self.client.get(&self.path("/suggested"), query).await
    }

    pub async fn twitch(&self, query: &ListQuery) -> Result<Page<TwitchStream>, Error> {
        self.client.get(&self.path("/twitch"), query).await
    }

    pub async fn youtube(&self, query: &ListQuery) -> Result<Page<YoutubeVideo>, Error> {
        self.client.get(&self.path("/youtube"), query).await
    }

    fn path(&self, suffix: &str) -> String {
        format!("/games/{}{suffix}", self.id)
    }
}

impl GamesApi<'_> {
    pub async fn list(&self, query: &GamesQuery) -> Result<Page<Game>, Error> {
        self.client.get("/games", query).await
    }
}
