use clap::Parser;
use std::fs;

/// A program to output a PDF content as text
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: String,
}

fn main() {
    let args = Args::parse();

    let file_bytes = match fs::read(args.path) {
        Err(_) => {
            println!("File not found!");
            return;
        }
        Ok(data) => data,
    };

    output_pdf_lines(file_bytes);
}

fn output_pdf_lines(file_bytes: Vec<u8>) {
    match pdf_extract::extract_text_from_mem(&file_bytes) {
        Err(_) => {
            println!("Error while extracting text from PDF file");
        }
        Ok(data) => println!("{}", data),
    }
}
