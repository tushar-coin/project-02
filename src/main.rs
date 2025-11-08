use clap::Parser;
use std::io::BufRead;
#[derive(clap::Parser, Debug, Clone)]
#[command(name = "greeter")]
#[command(about = "Prints a greeting", long_about = None)]
struct Cli{
    pattern: String,
    file: Vec<String>,
}
// BufReader version 
fn read_using_bufreader(args: Cli) -> Result<(), Box<dyn std::error::Error>> {

    for file in args.file {
        print!("Searching in file: {} \n", file);
        let path = std::path::Path::new(&file);
        let file = std::fs::File::open(path)?;
        let reader = std::io::BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            if line.contains(&args.pattern) {
                println!("{}", line);
            }
        }
    }

    Ok(())
}

// fs read_to_string version
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Cli = Cli::parse();
    read_using_bufreader(args.clone())?;
    for file in args.file {
        print!("Searching in file: {} \n", file);
        let path = std::path::Path::new(&file);
        let file = std::fs::read_to_string(path)?;
        for line in file.lines() {
            if line.contains(&args.pattern) {
                println!("{}", line);
            }
        }
    }

    Ok(())
}





