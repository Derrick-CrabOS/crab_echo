use clap::{CommandFactory, Parser};
#[derive(Parser, Debug)]
#[command(
    name = "echo",
    version,
    author = "Lin YanKai <info@duacodie.com>",
    about = "CarbOS echo command"
)]
struct Cli {
    /// The text to echo
    text: Vec<String>,
    #[arg(short = 'n', long = "newline", default_value_t = false)]
    /// Do not output the trailing newline
    newline: bool,
}
fn main() {
    let cli = Cli::parse();
    if cli.text.is_empty() {
        Cli::command().error(clap::error::ErrorKind::MissingRequiredArgument, "Missing text").exit();
    }
    if cli.newline {
        print!("{}", cli.text.join(" "));
    } else {
        println!("{}", cli.text.join(" "));
    }
}
