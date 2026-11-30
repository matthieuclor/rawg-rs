#![doc = include_str!("../README.md")]

mod client;
mod common;
mod creators;
mod developers;
mod error;
mod games;
mod genres;
mod image;
mod platforms;
mod publishers;
mod serde_helpers;
mod stores;
mod tags;

pub use client::Client;
pub use common::{Id, ListQuery, Page, Reference};
pub use creators::{Creator, CreatorApi, CreatorDetails, CreatorsApi};
pub use developers::{Developer, DeveloperApi, DeveloperDetails, DevelopersApi};
pub use error::Error;
pub use games::{
    Achievement, Game, GameApi, GameDetails, GameParentPlatform, GamePlatform, GameStore,
    GameStoreLink, GamesApi, GamesQuery, MetacriticPlatform, Rating, RedditPost, Requirements,
    Screenshot, ShortScreenshot, TeamMember, Thumbnail, Trailer, TwitchStream, YoutubeVideo,
};
pub use genres::{Genre, GenreApi, GenreDetails, GenresApi};
pub use image::{cropped_image, resized_image};
pub use platforms::{ParentPlatform, Platform, PlatformApi, PlatformDetails, PlatformsApi};
pub use publishers::{Publisher, PublisherApi, PublisherDetails, PublishersApi};
pub use stores::{Store, StoreApi, StoreDetails, StoresApi};
pub use tags::{Tag, TagApi, TagDetails, TagsApi};
