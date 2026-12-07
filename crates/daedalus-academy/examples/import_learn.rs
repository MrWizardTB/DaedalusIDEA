//! Import a Daedalus Learn v4 `memory.db` into an `academy.db` (for testing
//! the migration on a copy): `cargo run --example import_learn -- <memory.db> <academy.db>`.
fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let [_, learn, academy] = args.as_slice() else {
        return Err("usage: import_learn <memory.db> <academy.db>".into());
    };
    let store = daedalus_academy::store::Store::open(std::path::Path::new(academy))?;
    println!("{:?}", store.import_learn(std::path::Path::new(learn))?);
    println!("{:?}", store.import_learn(std::path::Path::new(learn))?);
    for m in store.mastery()?.iter().take(10) {
        println!("{} {}/{} {:?}", m.concept, m.solved, m.tried, m.stumble);
    }
    Ok(())
}
