use rawg_rs::ListQuery;

endpoint!(list: "/genres", "genres-list", client => client.genres().list(&ListQuery::default()));
endpoint!(details: "/genres/83", "genre-details", client => client.genre(83).details());
