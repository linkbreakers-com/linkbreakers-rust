use linkbreakers::apis::{links_api::LinksServiceCreateError, Error, ResponseContent};

fn response_error(status: reqwest::StatusCode, body: &str) -> Error<LinksServiceCreateError> {
    Error::ResponseError(ResponseContent {
        status,
        content: body.to_string(),
        entity: None,
    })
}

#[test]
fn a_response_error_shows_the_api_message() {
    let error = response_error(
        reqwest::StatusCode::FORBIDDEN,
        r#"{"code":7,"message":"missing scope links:write","details":[]}"#,
    );
    assert_eq!(
        error.to_string(),
        "error in response: status code 403 Forbidden: missing scope links:write"
    );
}

#[test]
fn a_response_error_without_a_json_message_shows_the_body() {
    let error = response_error(reqwest::StatusCode::BAD_GATEWAY, "  upstream unavailable\n");
    assert_eq!(
        error.to_string(),
        "error in response: status code 502 Bad Gateway: upstream unavailable"
    );
}

#[test]
fn a_response_error_with_an_empty_body_shows_the_status() {
    let error = response_error(reqwest::StatusCode::NOT_FOUND, "");
    assert_eq!(error.to_string(), "error in response: status code 404 Not Found");
}

#[test]
fn a_long_body_is_cut_short() {
    let body = "é".repeat(2000);
    let shown = response_error(reqwest::StatusCode::INTERNAL_SERVER_ERROR, &body).to_string();
    assert!(shown.starts_with("error in response: status code 500 Internal Server Error: éé"));
    assert!(shown.ends_with("..."));
    assert!(shown.chars().count() < 400, "{} chars", shown.chars().count());
}
