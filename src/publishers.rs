use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Publisher {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PublisherDetails {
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
pub struct PublisherApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct PublishersApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn publisher(&self, id: impl Into<Id>) -> PublisherApi<'_> {
        PublisherApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn publishers(&self) -> PublishersApi<'_> {
        PublishersApi { client: self }
    }
}

impl PublisherApi<'_> {
    pub async fn details(&self) -> Result<PublisherDetails, Error> {
        self.client
            .get(&format!("/publishers/{}", self.id), NONE)
            .await
    }
}

impl PublishersApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Publisher>, Error> {
        self.client.get("/publishers", query).await
    }
}
