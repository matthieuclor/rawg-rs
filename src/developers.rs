use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Developer {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeveloperDetails {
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
pub struct DeveloperApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct DevelopersApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn developer(&self, id: impl Into<Id>) -> DeveloperApi<'_> {
        DeveloperApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn developers(&self) -> DevelopersApi<'_> {
        DevelopersApi { client: self }
    }
}

impl DeveloperApi<'_> {
    pub async fn details(&self) -> Result<DeveloperDetails, Error> {
        self.client
            .get(&format!("/developers/{}", self.id), NONE)
            .await
    }
}

impl DevelopersApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Developer>, Error> {
        self.client.get("/developers", query).await
    }
}
