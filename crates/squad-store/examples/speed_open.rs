//! Process-isolated Store::open timing, driven by scripts/perf-beta-pair.py.
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("database path required")?;
    let start = Instant::now();
    let store = squad_store::Store::open(path)?;
    let elapsed = start.elapsed().as_secs_f64() * 1000.;
    let events = store.call(|db| {
        Ok(db.query_row("SELECT count(*) FROM events", [], |row| {
            row.get::<_, i64>(0)
        })?)
    })?;
    println!("{{\"open_ms\":{elapsed},\"events\":{events}}}");
    store.close();
    Ok(())
}
