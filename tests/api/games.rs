use rawg_rs::{GamesQuery, ListQuery};

endpoint!(list: "/games", "games-list", client => client.games().list(&GamesQuery::default()));
endpoint!(details: "/games/25097", "game-details", client => client.game(25097).details());
endpoint!(details_by_slug: "/games/the-legend-of-zelda-a-link-to-the-past", "game-details", client => client.game("the-legend-of-zelda-a-link-to-the-past").details());
endpoint!(additions: "/games/25097/additions", "games-list", client => client.game(25097).additions(&ListQuery::default()));
endpoint!(development_team: "/games/25097/development-team", "game-development-team", client => client.game(25097).development_team(&ListQuery::default()));
endpoint!(game_series: "/games/25097/game-series", "games-list", client => client.game(25097).game_series(&ListQuery::default()));
endpoint!(parent_games: "/games/25097/parent-games", "games-list", client => client.game(25097).parent_games(&ListQuery::default()));
endpoint!(screenshots: "/games/25097/screenshots", "game-screenshots", client => client.game(25097).screenshots(&ListQuery::default()));
endpoint!(stores: "/games/25097/stores", "game-stores", client => client.game(25097).stores(&ListQuery::default()));
endpoint!(achievements: "/games/25097/achievements", "game-achievements", client => client.game(25097).achievements(&ListQuery::default()));
endpoint!(trailers: "/games/25097/movies", "game-movies", client => client.game(25097).trailers(&ListQuery::default()));
endpoint!(reddit: "/games/25097/reddit", "game-reddit", client => client.game(25097).reddit(&ListQuery::default()));
endpoint!(suggested: "/games/25097/suggested", "games-list", client => client.game(25097).suggested(&ListQuery::default()));
endpoint!(twitch: "/games/25097/twitch", "game-twitch", client => client.game(25097).twitch(&ListQuery::default()));
endpoint!(youtube: "/games/25097/youtube", "game-youtube", client => client.game(25097).youtube(&ListQuery::default()));
