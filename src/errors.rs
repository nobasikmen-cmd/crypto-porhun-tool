use std::fmt;

#[derive(Debug, Clone)]
pub enum CryptoError {
    EncryptionFailed(String),
    DecryptionFailed(String),
    KeyDerivationFailed(String),
    FileError(String),
    InvalidInput(String),
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CryptoError::EncryptionFailed(msg) => write!(f, "Ошибка шифрования: {}", msg),
            CryptoError::DecryptionFailed(msg) => write!(f, "Ошибка дешифрования: {}", msg),
            CryptoError::KeyDerivationFailed(msg) => write!(f, "Ошибка ключа: {}", msg),
            CryptoError::FileError(msg) => write!(f, "Ошибка файла: {}", msg),
            CryptoError::InvalidInput(msg) => write!(f, "Неверный ввод: {}", msg),
        }
    }
}

impl std::error::Error for CryptoError {}