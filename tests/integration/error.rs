use mcapi::Error;

#[test]
fn size_is_bounded_and_non_http_helpers() {
    assert!(std::mem::size_of::<Error>() <= 48);

    let invalid = Error::InvalidInput("bad".to_string());
    assert_eq!(invalid.status_code(), None);
    assert!(!invalid.is_not_found());
    assert!(!invalid.is_rate_limited());
}

#[cfg(feature = "http")]
#[test]
fn http_status_and_rate_limit_helpers() {
    use mcapi::ApiStatusError;

    let not_found = Error::ApiStatus(Box::new(ApiStatusError::new(
        404,
        "https://api.modrinth.com/v2/project/missing",
        "Not Found",
        "",
    )));
    assert_eq!(not_found.status_code(), Some(404));
    assert!(not_found.is_not_found());
    assert!(!not_found.is_rate_limited());
    assert_eq!(not_found.api_status_error().map(|e| e.status), Some(404));

    let rate = Error::RateLimitExceeded {
        retry_after_secs: Some(30),
        limit: Some(300),
        remaining: Some(0),
    };
    assert_eq!(rate.status_code(), Some(429));
    assert!(rate.is_rate_limited());
    assert!(!rate.is_not_found());
}
