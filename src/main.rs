use std::io;
use std::fs::{remove_file, File, OpenOptions};
use std::io::prelude::*;
use std::io::BufReader;
use std::io::BufWriter;


fn main() -> Result<(), io::Error> {
    loop {
        println!("Enter your choice");
        println!("1 for write to file");
        println!("2 for read from file");
        println!("3 for append to file");
        println!("4 for clear file");
        println!("5 for delete file");
        println!("6 for exit");
        io::stdout().flush()?;
        let mut choice = String::new();
        io::stdin().read_line(&mut choice)?;
        let choice = choice.trim();
        match choice {
            "1" => write_file()?,
            "2" => read_file()?,
            "3" => append_file()?,
            "4" => clear_file()?,
            "5" => delete_file()?,
            "6" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice"),
        }

    }
    Ok(())

}

fn write_file() -> Result<(), io::Error> {
    println!("Enter file name!");
    let mut filename = String::new();
    io::stdin().read_line(&mut filename)?;
    let filename = filename.trim();

    println!("Enter text of file: {}", filename);
    let mut text = String::new();
    io::stdin().read_line(&mut text)?;

    println!("So now you have '{text}' in the file '{filename}'");

    let file = File::create(filename)?;
    let mut writer = BufWriter::new(file);
    match writer.write_all(text.as_bytes()) {
        Ok(_) => println!("Successfully wrote text"),
        Err(_) => println!("Failed to write to file")
    }
    writer.flush()?;
    Ok(())
}

fn read_file() -> Result<(), io::Error> {
    let filename = ask("Enter filename to read: ")?;
    let mut reader = BufReader::new(File::open(filename)?);
    let mut contents = String::new();
    match reader.read_to_string(&mut contents) {
        Ok(_) => println!("Successfully read text"),
        Err(_) => println!("Failed to read text")
    }
    println!("{contents}");
    Ok(())
}

fn append_file() -> Result<(), io::Error> {
    let filename = ask("What is the filename?")?;
    let text = ask("Enter the text you want to append?")?;

    let file = OpenOptions::new()
    .append(true)
    .create(true)
    .open(&filename)
    ?;
    let mut writer = BufWriter::new(file);
    writer.write_all(text.as_bytes())?;
    writer.flush()?;
    println!("Successfully appended text {text}");
    Ok(())
}

fn clear_file() -> Result<(), io::Error> {
    let filename = ask("Enter the filename to delete: ")?;
    match File::create(&filename) {
        Ok(_) => println!("Successfully deleted text"),
        Err(_) => println!("Failed to delete file")
    }
    Ok(())
}

fn delete_file() -> Result<(), io::Error> {
    let filename = ask("What is the filename?")?;

    match remove_file(&filename) {
        Ok(_) => println!("Successfully removed file"),
        Err(_) => println!("Failed to remove file")
    }
    Ok(())
}

fn ask(prompt: &str) -> Result<String, std::io::Error>{
    println!("{prompt}");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}