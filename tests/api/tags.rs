use rawg_rs::ListQuery;

endpoint!(list: "/tags", "tags-list", client => client.tags().list(&ListQuery::default()));
endpoint!(details: "/tags/31", "tag-details", client => client.tag(31).details());
