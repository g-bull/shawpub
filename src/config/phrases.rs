// SPDX-FileCopyrightText: 2026 Geoff Bull
// SPDX-License-Identifier: MIT

use serde::Deserialize;

use std::fs;
use std::io::ErrorKind;

use std::error::Error;
use csv::ReaderBuilder;


const BASE_PHRASES: &[u8] = include_bytes!("../../data/readlex/readlex_converter_phrases.csv");
// Note: the ReadLex phrases file is actually a simple text file,
// with one phrase per line.
// It can be read using a CSV reader configure for one colmn and no header row.

fn read_single_column_str(data: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(false)
        .from_reader(data.as_bytes());

    let mut values = Vec::new();
    for result in rdr.records() {
        let record = result?;
        if let Some(value) = record.get(0) {
            values.push(value.to_string());
        }
    }

    Ok(values)
}
/// Return the default Read Lexicon dictionary.
pub fn load_default() -> Result<Vec<String>, Box<dyn std::error::Error>> {

    let csv_data = std::str::from_utf8(BASE_PHRASES)
                    .expect("Loading default phrases");

    let phrases: Vec<String> = read_single_column_str(csv_data)?;
    Ok(phrases)
}

/// Reaturn a dictionary from a given filename. 
/// The filename must use the same format as the Read Lexicon dictionary.
pub fn load(filename: &String) -> Result<Vec<String>, Box<dyn std::error::Error>> {

    let csv_data = match fs::read_to_string(filename) {
        Ok(text) => text,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                eprintln!("File not found: {}", filename);
                return Err(Box::new(error));
            }
            ErrorKind::PermissionDenied => {
                eprintln!("Permission denied: {}", filename);
                return Err(Box::new(error));
            }
            other_error => {
                eprintln!("Problem reading file: {:?}: {}", other_error, filename);
                return Err(Box::new(error));
            }
        },
    };

    let phrases: Vec<String> = read_single_column_str(&csv_data)?;
    Ok(phrases)
}
