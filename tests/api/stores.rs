use rawg_rs::ListQuery;

endpoint!(list: "/stores", "stores-list", client => client.stores().list(&ListQuery::default()));
endpoint!(details: "/stores/1", "store-details", client => client.store(1).details());
