fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = rusqlite::Connection::open_in_memory()?;
    db.execute_batch("CREATE TABLE proof(value INTEGER); INSERT INTO proof VALUES(64);")?;
    let value: i64 = db.query_row("SELECT value FROM proof", [], |row| row.get(0))?;
    let _client = reqwest::Client::builder().use_rustls_tls().build()?;
    assert_eq!(value, 64);
    println!("bundled SQLite + Rustls static link: OK");
    Ok(())
}
