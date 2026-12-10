use std::{io::BufRead, path::PathBuf};

use clap::{Parser, Subcommand, ValueEnum};

fn read_path_from_stdin() -> PathBuf {
    let stdin = std::io::stdin();
    let mut stdin = stdin.lock();

    let mut s = String::new();
    stdin.read_line(&mut s).ok();

    let s1 = s
        .trim_end()
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .unwrap_or(&s);
    PathBuf::from(s1)
}

#[derive(Parser)]
#[command(name = env!("CARGO_PKG_NAME"))]
#[command(version, author, about)]
#[command(arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    subcommand: SubCommands,

    /// optional text
    #[arg(short = 't', long = "text", value_name = "TEXT", default_value = "abc")]
    text: String,
}

#[derive(Subcommand)]
enum SubCommands {
    /// get logs
    #[command(arg_required_else_help = true)]
    Get {
        /// log format
        #[arg(
            short = 'f',
            long = "Format",
            // require_equals = true,
            ignore_case = true
        )]
        #[arg(value_enum)]
        format: Format,
    },

    /// post logs
    Post,
}

#[derive(Clone, ValueEnum)]
enum Format {
    /// csv
    Csv,

    /// json
    Json,
}

fn main() {
    let cli = Cli::parse();

    let p = read_path_from_stdin();
    println!("{:#?}", p);
    println!("{:#?}", p.exists());

    match cli.subcommand {
        SubCommands::Get { format } => match format {
            Format::Csv => todo!(),
            Format::Json => todo!(),
        },

        SubCommands::Post => {
            todo!()
        }
    }
}
