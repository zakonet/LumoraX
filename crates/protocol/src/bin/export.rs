fn main() {
    let content = lumorax_protocol::typescript();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/shared/src/protocol.ts");
    if std::env::args().any(|s| s == "--check") {
        // A Windows checkout may hold CRLF line endings; compare content, not EOLs.
        let actual = std::fs::read_to_string(&path)
            .expect("run pnpm protocol first")
            .replace("\r\n", "\n");
        assert_eq!(
            actual, content,
            "generated protocol types are stale; run pnpm protocol"
        );
    } else {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
}
