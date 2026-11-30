use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, Reference, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Creator {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    pub image: Option<String>,
    pub image_background: Option<String>,
    #[serde(default)]
    pub games_count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatorDetails {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    pub image: Option<String>,
    pub image_background: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub games_count: u64,
    #[serde(default)]
    pub reviews_count: u64,
    pub rating: Option<String>,
    #[serde(default)]
    pub rating_top: u32,
    pub updated: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CreatorApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct CreatorsApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn creator(&self, id: impl Into<Id>) -> CreatorApi<'_> {
        CreatorApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn creators(&self) -> CreatorsApi<'_> {
        CreatorsApi { client: self }
    }
}

impl CreatorApi<'_> {
    pub async fn details(&self) -> Result<CreatorDetails, Error> {
        self.client
            .get(&format!("/creators/{}", self.id), NONE)
            .await
    }
}

impl CreatorsApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Creator>, Error> {
        self.client.get("/creators", query).await
    }

    pub async fn roles(&self, query: &ListQuery) -> Result<Page<Reference>, Error> {
        self.client.get("/creator-roles", query).await
    }
}
