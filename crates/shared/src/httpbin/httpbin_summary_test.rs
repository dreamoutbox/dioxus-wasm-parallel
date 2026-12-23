use crate::error::SharedError;
use crate::httpbin::HttpbinEndpoint;
use crate::httpbin::HttpbinRequest;
use crate::httpbin::httpbin_summary;

#[test]
fn extracts_origin_and_checksum_from_json() {
    let body = br#"{"origin":"203.0.113.7","url":"https://httpbin.org/get"}"#;
    let result = httpbin_summary::build_httpbin_result(
        "https://httpbin.org/get".to_owned(),
        200,
        body,
    );
    assert_eq!(result.status, 200);
    assert_eq!(result.body_bytes, body.len());
    assert_eq!(result.origin.as_deref(), Some("203.0.113.7"));
    assert_eq!(result.fnv1a_checksum, httpbin_summary::fnv1a_64(body));
    assert!(result.preview.contains("203.0.113.7"));
}

#[test]
fn formats_binary_payload_as_hex_preview() {
    let body = [0xFF_u8, 0x00, 0xAB, 0xCD];
    let result = httpbin_summary::build_httpbin_result(
        "https://httpbin.org/bytes/4".to_owned(),
        200,
        &body,
    );
    assert_eq!(result.origin, None);
    assert_eq!(result.preview, "binary payload (4 bytes): ff 00 ab cd");
}

#[test]
fn truncates_utf8_on_char_boundaries() {
    let text = "é".repeat(450);
    let result = httpbin_summary::build_httpbin_result(
        "https://httpbin.org/get".to_owned(),
        200,
        text.as_bytes(),
    );
    assert!(result.preview.ends_with("..."));
    assert_eq!(result.preview.chars().count(), 403);
}

#[test]
fn normalizes_and_validates_request_url() {
    let request = HttpbinRequest {
        base_url: "https://httpbin.org///".to_owned(),
        endpoint: HttpbinEndpoint::Delay1s,
    };
    assert_eq!(
        request.full_url().unwrap(),
        "https://httpbin.org/delay/1"
    );

    let empty = HttpbinRequest {
        base_url: "   ".to_owned(),
        endpoint: HttpbinEndpoint::Get,
    };
    assert_eq!(empty.full_url(), Err(SharedError::EmptyBaseUrl));
}
