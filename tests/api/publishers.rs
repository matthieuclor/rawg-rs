use rawg_rs::ListQuery;

endpoint!(list: "/publishers", "publishers-list", client => client.publishers().list(&ListQuery::default()));
endpoint!(details: "/publishers/10681", "publisher-details", client => client.publisher(10681).details());
