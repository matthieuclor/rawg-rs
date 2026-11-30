use serde::{Deserialize, Serialize};

use crate::{Client, Error, Id, ListQuery, Page, client::NONE};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub games_count: u64,
    pub image_background: Option<String>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagDetails {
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
pub struct TagApi<'a> {
    client: &'a Client,
    id: Id,
}

#[derive(Debug, Clone, Copy)]
pub struct TagsApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn tag(&self, id: impl Into<Id>) -> TagApi<'_> {
        TagApi {
            client: self,
            id: id.into(),
        }
    }

    pub fn tags(&self) -> TagsApi<'_> {
        TagsApi { client: self }
    }
}

impl TagApi<'_> {
    pub async fn details(&self) -> Result<TagDetails, Error> {
        self.client.get(&format!("/tags/{}", self.id), NONE).await
    }
}

impl TagsApi<'_> {
    pub async fn list(&self, query: &ListQuery) -> Result<Page<Tag>, Error> {
        self.client.get("/tags", query).await
    }
}
