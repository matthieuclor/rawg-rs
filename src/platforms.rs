use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
    pub image: Option<String>,
    pub year_start: Option<u32>,
    pub year_end: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformDetails {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
    #[serde(default)]
    pub description: String,
    pub image: Option<String>,
    pub year_start: Option<u32>,
    pub year_end: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParentPlatform {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub platforms: Vec<Platform>,
}

#[derive(Debug, Clone)]
pub struct PlatformApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct PlatformsApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn platform(&self, id: impl Into<Id>) -> PlatformApi<'_> {
        PlatformApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn platforms(&self) -> PlatformsApi<'_> {
        PlatformsApi { client: self }
    }
}

impl PlatformApi<'_> {
    pub async fn details(&self) -> Result<PlatformDetails, Error> {
        self.client
            .get(&format!("/platforms/{}", self.id), NONE)
            .await
    }
}

impl PlatformsApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Platform>, Error> {
        self.client.get("/platforms", query).await
    }

    pub async fn parents(&self, query: &ListQuery) -> Result<Page<ParentPlatform>, Error> {
        self.client.get("/platforms/lists/parents", query).await
    }
}
