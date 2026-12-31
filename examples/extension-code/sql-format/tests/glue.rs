//! API 1 as far as it runs without the module being built.

use sql_format::glue::respond;

const CONTEXT: &[u8] = b"language=sql\nline_ending=crlf\ntab_width=3\n";

#[test]
fn the_new_text_follows_a_zero() {
    let answer = respond(1, b"select a,b from t", CONTEXT);
    assert_eq!(answer, b"\0select a,\r\n   b\r\nfrom t");
}

#[test]
fn a_message_follows_a_one() {
    let answer = respond(1, b"select 'a", CONTEXT);
    assert_eq!(answer.first(), Some(&1));
    assert!(String::from_utf8_lossy(&answer).contains("string"));
}

#[test]
fn an_unknown_command_and_bytes_that_are_no_text_are_messages() {
    assert_eq!(respond(2, b"select 1", CONTEXT).first(), Some(&1));
    assert_eq!(respond(1, b"\xff", CONTEXT).first(), Some(&1));
}

#[test]
fn a_context_without_the_lines_has_defaults() {
    assert_eq!(respond(1, b"select a,b", b""), b"\0select a,\n    b");
}
