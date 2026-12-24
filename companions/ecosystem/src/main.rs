use clap::Parser;
use ecosystem::{
    Config, config_to_json, load_text, load_text_with_context, parallel_square_sum_upto,
    parse_config, parse_email, traced_double,
};

/// Count words in a file.
#[derive(Parser, Debug)]
struct Args {
    /// Input file path.
    file: String,
    #[arg(long, default_value_t = false)]
    verbose: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let cfg = Config {
        host: "localhost".into(),
        port: 8080,
    };
    let json = config_to_json(&cfg)?;
    let back: Config = parse_config(&json)?;
    println!("{json}");
    println!("{back:?}");

    println!("{:?}", load_text("nope.txt"));
    println!(
        "context: {:?}",
        load_text_with_context("nope.txt").map_err(|e| format!("{e:#}"))
    );
    println!("{}", traced_double(21));

    if let Some((user, host)) = parse_email("ada@example.com") {
        println!("{user} @ {host}");
    }
    println!("{}", parallel_square_sum_upto(8));

    let args = Args::parse();
    println!("{args:?}");
    Ok(())
}
