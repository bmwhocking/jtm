use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::process;
use zip::ZipArchive;

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <archive.zip> <max_size_in_mb>", args[0]);
        process::exit(1);
    }

    let zip_path = &args[1];

    let max_size_mb: u64 = args[2].parse().unwrap_or_else(|_| {
        eprintln!("Error: Maximum size must be a valid number in Megabytes.");
        process::exit(1);
    });
    let max_size_bytes = max_size_mb * 1_000_000;

    let zip_file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(zip_file)?;

    let mut part_number = 1;
    let mut output_path = generate_path(zip_path, part_number);

    let output_file = File::create(&output_path)?;
    let mut writer = BufWriter::new(output_file);

    let mut current_bytes: u64 = 0;
    let mut total_lines: u64 = 0;
    let mut line_buffer = Vec::new();

    for i in 0..archive.len() {
        let file = archive.by_index(i)?;

        // Safely extract the file name as an owned String
        let file_name = match file.name() {
            Ok(name) => name.to_string(),
            Err(_) => continue,
        };

        if file_name.ends_with(".jsonl") {
            println!("Processing: {}", file_name);
            let mut reader = BufReader::new(file);

            loop {
                line_buffer.clear();
                let bytes_read = reader.read_until(b'\n', &mut line_buffer)?;
                if bytes_read == 0 {
                    break; // End of this .jsonl file
                }

                // If adding this line exceeds the target limit, roll over to the next file
                if current_bytes > 0 && (current_bytes + bytes_read as u64 > max_size_bytes) {
                    writer.flush()?;
                    println!(
                        "--> Closed chunk: {} ({:.2} MB)",
                        output_path.display(),
                        current_bytes as f64 / 1_048_576.0
                    );

                    part_number += 1;
                    output_path = generate_path(zip_path, part_number);

                    let new_file = File::create(&output_path)?;
                    writer = BufWriter::new(new_file);
                    current_bytes = 0;
                }

                writer.write_all(&line_buffer)?;

                // Ensure a trailing newline if the original line lacked one
                if !line_buffer.ends_with(b"\n") {
                    writer.write_all(b"\n")?;
                    current_bytes += 1;
                }

                current_bytes += bytes_read as u64;
                total_lines += 1;
            }
        }
    }

    writer.flush()?;

    if total_lines > 0 {
        println!(
            "--> Closed final chunk: {} ({:.2} MB)",
            output_path.display(),
            current_bytes as f64 / 1_048_576.0
        );
        println!(
            "Successfully processed {} lines across {} file(s).",
            total_lines, part_number
        );
    } else {
        println!("No .jsonl files found in {}.", zip_path);
    }

    Ok(())
}

fn generate_path(zip_path: &str, part: u32) -> PathBuf {
    let mut path = PathBuf::from(zip_path);
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();

    if part == 1 {
        path.set_file_name(format!("{}.txt", stem));
    } else {
        path.set_file_name(format!("{}_{}.txt", stem, part));
    }

    path
}
