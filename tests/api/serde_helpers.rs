use chrono::NaiveDate;
use rawg_rs::{Error, GamesQuery, ListQuery};
use serde_json::json;
use wiremock::{Mock, ResponseTemplate, matchers::method};

use crate::common::mock_client;

async fn games(body: serde_json::Value) -> Result<rawg_rs::Page<rawg_rs::Game>, Error> {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&server)
        .await;
    client.games().list(&GamesQuery::default()).await
}

#[tokio::test]
async fn dates_are_parsed_and_empty_dates_are_none() {
    let page = games(json!({
        "count": 4,
        "results": [
            { "id": 1, "name": "Dated", "released": "1991-11-21" },
            { "id": 2, "name": "Empty", "released": "" },
            { "id": 3, "name": "Null", "released": null },
            { "id": 4, "name": "Missing" }
        ]
    }))
    .await
    .unwrap();
    let dates: Vec<_> = page.results.iter().map(|game| game.released).collect();

    assert_eq!(
        dates,
        vec![NaiveDate::from_ymd_opt(1991, 11, 21), None, None, None]
    );
}

#[tokio::test]
async fn invalid_date_is_a_decode_error() {
    let error = games(
        json!({ "count": 1, "results": [{ "id": 1, "name": "Broken", "released": "21/11/1991" }] }),
    )
    .await
    .unwrap_err();

    assert!(matches!(error, Error::Decode(_)));
}

#[tokio::test]
async fn counts_accept_numbers_strings_and_null() {
    let page = games(json!({
        "count": 4,
        "results": [
            { "id": 1, "name": "Number", "reviews_text_count": 12 },
            { "id": 2, "name": "Text", "reviews_text_count": "7" },
            { "id": 3, "name": "Empty", "reviews_text_count": "" },
            { "id": 4, "name": "Null", "reviews_text_count": null }
        ]
    }))
    .await
    .unwrap();
    let counts: Vec<_> = page
        .results
        .iter()
        .map(|game| game.reviews_text_count)
        .collect();

    assert_eq!(counts, vec![12, 7, 0, 0]);
}

#[tokio::test]
async fn invalid_count_is_a_decode_error() {
    let error = games(json!({ "count": 1, "results": [{ "id": 1, "name": "Broken", "reviews_text_count": "many" }] }))
        .await
        .unwrap_err();

    assert!(matches!(error, Error::Decode(_)));
}

#[tokio::test]
async fn null_lists_are_empty() {
    let page = games(json!({ "count": 1, "results": [{ "id": 1, "name": "Bare", "platforms": null, "genres": null }] }))
        .await
        .unwrap();

    assert!(page.results[0].platforms.is_empty());
    assert!(page.results[0].genres.is_empty());
}

#[tokio::test]
async fn ids_sent_as_numbers_become_strings() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "count": 1,
            "results": [{ "id": 1, "game_id": 25097, "store_id": "6", "url": "https://store" }]
        })))
        .mount(&server)
        .await;

    let page = client
        .game(25097)
        .stores(&ListQuery::default())
        .await
        .unwrap();

    assert_eq!(page.results[0].game_id, "25097");
    assert_eq!(page.results[0].store_id, "6");
}
