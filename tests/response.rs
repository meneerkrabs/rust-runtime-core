use rust_runtime_core::response::Sink;
#[test]
fn partial_lines_are_buffered() {
    let mut s = Sink::default();
    s.feed(b"HTTP/1.1 20");
    assert_eq!(s.status, 0);
    s.feed(b"4 OK\r\n");
    assert_eq!(s.status, 204);
}
#[test]
fn all_chunk_boundaries_preserve_duplicates_and_colons() {
    let bytes = b"HTTP/1.1 100 Continue\r\n\r\nHTTP/2 200 OK\nX-A: a:b  \nX-A: c\n";
    for split in 0..=bytes.len() {
        let mut s = Sink::default();
        s.feed(&bytes[..split]);
        s.feed(&bytes[split..]);
        assert_eq!(s.status, 200);
        assert_eq!(
            s.headers,
            [("x-a".into(), "a:b".into()), ("x-a".into(), "c".into())]
        );
    }
}
#[test]
fn invalid_status_keeps_previous_and_lossy_values_survive() {
    let mut s = Sink::default();
    s.feed(b"HTTP/2 404\nHTTP/2 invalid\nignored\nLabel: \xff\n");
    assert_eq!(s.status, 404);
    assert_eq!(s.headers, [("label".into(), "�".into())]);
}
