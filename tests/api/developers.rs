use rawg_rs::ListQuery;

endpoint!(list: "/developers", "developers-list", client => client.developers().list(&ListQuery::default()));
endpoint!(details: "/developers/16257", "developer-details", client => client.developer(16257).details());
