mod tree_example;

use std::io::Result;
use std::path::PathBuf;

use clap::{arg, command, value_parser, ArgAction, Command};

fn main() -> Result<()> {
    let matches = command!()
        .about("A Rust implementation of tree")
        .bin_name("twig")
        .arg(arg!([path] "The directory to display a tree").required(true)
            .value_parser(value_parser!(PathBuf)))
        .arg(arg!(-d --depth <LEVEL> "Maximum display depth of the tree")
                 .value_parser(value_parser!(usize)))
        .arg_required_else_help(true)
        .get_matches(); // Collector of sorts

    let path = matches.get_one::<PathBuf>("path").unwrap();
        println!("{}", path.display());
    Ok(())
}