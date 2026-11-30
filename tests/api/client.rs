use std::{error::Error as _, time::Duration};

use rawg_rs::{Client, Error, GamesQuery, ListQuery};
use serde_json::json;
use wiremock::{
    Mock, ResponseTemplate,
    matchers::{method, path, query_param, query_param_is_missing},
};

use crate::common::mock_client;

fn ok() -> ResponseTemplate {
    ResponseTemplate::new(200)
        .set_body_json(json!({ "id": 1, "name": "n", "count": 0, "results": [] }))
}

#[tokio::test]
async fn sends_the_key_on_every_request() {
    let (server, client) = mock_client().await;
    Mock::given(query_param("key", "key"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;

    client.game(1).details().await.unwrap();
}

#[tokio::test]
async fn slugs_given_as_strings_reach_the_path() {
    let (server, client) = mock_client().await;
    Mock::given(path("/games/portal-2"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;

    client
        .game(String::from("portal-2"))
        .details()
        .await
        .unwrap();
}

#[tokio::test]
async fn list_query_sends_only_the_given_parameters() {
    let (server, client) = mock_client().await;
    Mock::given(path("/genres"))
        .and(query_param("page", "2"))
        .and(query_param_is_missing("page_size"))
        .and(query_param_is_missing("ordering"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/platforms"))
        .and(query_param("page_size", "40"))
        .and(query_param("ordering", "-games_count"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;

    client.genres().list(&ListQuery::page(2)).await.unwrap();
    client
        .platforms()
        .list(&ListQuery {
            page_size: Some(40),
            ordering: Some("-games_count".to_string()),
            ..ListQuery::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn games_query_sends_the_filters() {
    let (server, client) = mock_client().await;
    Mock::given(path("/games"))
        .and(query_param("search", "zelda"))
        .and(query_param("parent_platforms", "7"))
        .and(query_param("dates", "1990-01-01,1999-12-31"))
        .and(query_param("exclude_additions", "true"))
        .and(query_param("ordering", "-metacritic"))
        .and(query_param_is_missing("platforms"))
        .respond_with(ok())
        .expect(1)
        .mount(&server)
        .await;

    let query = GamesQuery {
        parent_platforms: Some("7".to_string()),
        dates: Some("1990-01-01,1999-12-31".to_string()),
        exclude_additions: Some(true),
        ordering: Some("-metacritic".to_string()),
        ..GamesQuery::search("zelda")
    };
    client.games().list(&query).await.unwrap();
}

#[tokio::test]
async fn missing_required_field_is_a_decode_error() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "name": "No id" })))
        .mount(&server)
        .await;

    let error = client.game(1).details().await.unwrap_err();

    assert!(matches!(error, Error::Decode(_)));
    assert!(
        error
            .to_string()
            .starts_with("RAWG response could not be decoded: missing field `id`")
    );
    assert!(error.source().is_some());
}

#[tokio::test]
async fn api_error_carries_the_detail() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({ "detail": "Not found." })))
        .mount(&server)
        .await;

    let error = client.game(0).details().await.unwrap_err();

    assert!(matches!(
        error,
        Error::Api { status: 404, ref message } if message == "Not found."
    ));
    assert_eq!(error.to_string(), "RAWG returned 404: Not found.");
    assert!(error.source().is_none());
}

#[tokio::test]
async fn api_error_carries_the_error_field() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({ "error": "The key parameter is not provided" })),
        )
        .mount(&server)
        .await;

    let error = client
        .games()
        .list(&GamesQuery::default())
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        Error::Api { status: 401, ref message } if message == "The key parameter is not provided"
    ));
}

#[tokio::test]
async fn api_error_without_message_is_empty() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_string("Service Unavailable"))
        .mount(&server)
        .await;
    Mock::given(path("/genres/1"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({})))
        .with_priority(1)
        .mount(&server)
        .await;

    let text = client.game(1).details().await.unwrap_err();
    let empty = client.genre(1).details().await.unwrap_err();

    assert!(matches!(text, Error::Api { status: 503, ref message } if message.is_empty()));
    assert!(matches!(empty, Error::Api { status: 500, ref message } if message.is_empty()));
}

#[tokio::test]
async fn rate_limit_carries_retry_after() {
    let (server, client) = mock_client().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(429).insert_header("retry-after", "3"))
        .mount(&server)
        .await;

    let error = client.game(1).details().await.unwrap_err();

    assert!(matches!(
        error,
        Error::RateLimited { retry_after: Some(delay) } if delay == Duration::from_secs(3)
    ));
    assert_eq!(error.to_string(), "RAWG rate limit reached");
}

#[tokio::test]
async fn slow_response_is_a_timeout() {
    let (server, client) = mock_client().await;
    let client = client.timeout(Duration::from_millis(50));
    Mock::given(method("GET"))
        .respond_with(ok().set_delay(Duration::from_millis(500)))
        .mount(&server)
        .await;

    let error = client.game(1).details().await.unwrap_err();

    assert!(matches!(error, Error::Timeout));
    assert_eq!(error.to_string(), "RAWG request timed out");
}

#[tokio::test]
async fn unreachable_server_is_a_network_error_without_the_key() {
    let client = Client::with_base_url("secret-key", "http://127.0.0.1:9");

    let error = client.game(1).details().await.unwrap_err();

    assert!(matches!(error, Error::Network(_)));
    assert!(error.to_string().starts_with("RAWG request failed: "));
    assert!(!format!("{error} {error:?}").contains("secret-key"));
    assert!(error.source().is_some());
}
