use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Store {
    pub id: u64,
    pub name: String,
    pub domain: Option<String>,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoreDetails {
    pub id: u64,
    pub name: String,
    pub domain: Option<String>,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct StoreApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct StoresApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn store(&self, id: impl Into<Id>) -> StoreApi<'_> {
        StoreApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn stores(&self) -> StoresApi<'_> {
        StoresApi { client: self }
    }
}

impl StoreApi<'_> {
    pub async fn details(&self) -> Result<StoreDetails, Error> {
        self.client.get(&format!("/stores/{}", self.id), NONE).await
    }
}

impl StoresApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Store>, Error> {
        self.client.get("/stores", query).await
    }
}
