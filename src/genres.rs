use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Genre {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenreDetails {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct GenreApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct GenresApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn genre(&self, id: impl Into<Id>) -> GenreApi<'_> {
        GenreApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn genres(&self) -> GenresApi<'_> {
        GenresApi { client: self }
    }
}

impl GenreApi<'_> {
    pub async fn details(&self) -> Result<GenreDetails, Error> {
        self.client.get(&format!("/genres/{}", self.id), NONE).await
    }
}

impl GenresApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Genre>, Error> {
        self.client.get("/genres", query).await
    }
}
