use rawg_rs::ListQuery;

endpoint!(list: "/creators", "creators-list", client => client.creators().list(&ListQuery::default()));
endpoint!(roles: "/creator-roles", "creator-roles-list", client => client.creators().roles(&ListQuery::default()));
endpoint!(details: "/creators/shigeru-miyamoto", "creator-details", client => client.creator("shigeru-miyamoto").details());
