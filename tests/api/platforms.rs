use rawg_rs::ListQuery;

endpoint!(list: "/platforms", "platforms-list", client => client.platforms().list(&ListQuery::default()));
endpoint!(parents: "/platforms/lists/parents", "platform-parents-list", client => client.platforms().parents(&ListQuery::default()));
endpoint!(details: "/platforms/79", "platform-details", client => client.platform(79).details());
