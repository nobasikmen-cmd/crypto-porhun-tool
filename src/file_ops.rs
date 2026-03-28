use std::fs;
use std::path::Path;

use crate::crypto;
use crate::errors::CryptoError;

pub struct FileResult {
    pub output_path: String,
    pub input_size: u64,
    pub output_size: u64,
}

pub fn encrypt_file(input: &str, output: &str, password: &str) -> Result<FileResult, CryptoError> {
    if !Path::new(input).exists() {
        return Err(CryptoError::FileError(format!("Файл '{}' не найден", input)));
    }

    let data = fs::read(input)
        .map_err(|e| CryptoError::FileError(format!("Чтение: {}", e)))?;
    let input_size = data.len() as u64;

    let encrypted = crypto::encrypt(&data, password)?;

    fs::write(output, &encrypted)
        .map_err(|e| CryptoError::FileError(format!("Запись: {}", e)))?;

    let output_size = encrypted.len() as u64;

    Ok(FileResult {
        output_path: output.to_string(),
        input_size,
        output_size,
    })
}

pub fn decrypt_file(input: &str, output: &str, password: &str) -> Result<FileResult, CryptoError> {
    if !Path::new(input).exists() {
        return Err(CryptoError::FileError(format!("Файл '{}' не найден", input)));
    }

    let data = fs::read(input)
        .map_err(|e| CryptoError::FileError(format!("Чтение: {}", e)))?;
    let input_size = data.len() as u64;

    let decrypted = crypto::decrypt(&data, password)?;

    fs::write(output, &decrypted)
        .map_err(|e| CryptoError::FileError(format!("Запись: {}", e)))?;

    let output_size = decrypted.len() as u64;

    Ok(FileResult {
        output_path: output.to_string(),
        input_size,
        output_size,
    })
}

pub fn default_output(input: &str, encrypting: bool) -> String {
    if encrypting {
        format!("{}.enc", input)
    } else {
        input
            .strip_suffix(".enc")
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("{}.dec", input))
    }
}