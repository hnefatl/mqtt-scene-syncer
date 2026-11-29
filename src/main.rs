mod args;
use args::*;

fn main() {
    if let Err(e) = _main() {
        println!("Error: {}", e)
    }
}

fn _main() -> anyhow::Result<()> {
    let args = Args::parse_with_file_defaults("args.toml")?;
    println!("{:?}", args);
    Ok(())
}
