// TaoFS Crypto - Camada de criptografia end-to-end

use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    ChaCha20Poly1305, Nonce,
};
use thiserror::Error;
use uuid::Uuid;
use zeroize::Zeroizing;

/// Erros de criptografia
#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Falha ao criptografar dados")]
    EncryptionFailed,
    
    #[error("Falha ao descriptografar dados")]
    DecryptionFailed,
    
    #[error("Chave inválida")]
    InvalidKey,
    
    #[error("Nonce inválido")]
    InvalidNonce,
}

pub type Result<T> = std::result::Result<T, CryptoError>;

/// Tamanho da chave (256 bits)
pub const KEY_SIZE: usize = 32;

/// Tamanho do nonce (96 bits)
pub const NONCE_SIZE: usize = 12;

/// Representa uma chave de criptografia
#[derive(Clone)]
pub struct EncryptionKey {
    /// ID da chave
    pub id: Uuid,
    
    /// Material da chave (protegido com zeroize)
    key: Zeroizing<[u8; KEY_SIZE]>,
}

impl EncryptionKey {
    /// Gera nova chave aleatória
    pub fn generate() -> Self {
        use rand::RngCore;
        
        let mut key = [0u8; KEY_SIZE];
        rand::thread_rng().fill_bytes(&mut key);
        
        Self {
            id: Uuid::new_v4(),
            key: Zeroizing::new(key),
        }
    }
    
    /// Cria chave a partir de senha usando Argon2
    pub fn from_password(password: &str, salt: &[u8]) -> Result<Self> {
        use argon2::{Argon2, PasswordHasher};
        use argon2::password_hash::SaltString;
        
        let salt_string = SaltString::encode_b64(salt)
            .map_err(|_| CryptoError::InvalidKey)?;
        
        let argon2 = Argon2::default();
        
        let hash = argon2
            .hash_password(password.as_bytes(), &salt_string)
            .map_err(|_| CryptoError::InvalidKey)?;
        
        let mut key = [0u8; KEY_SIZE];
        let hash_bytes = hash.hash.ok_or(CryptoError::InvalidKey)?;
        key.copy_from_slice(&hash_bytes.as_bytes()[..KEY_SIZE]);
        
        Ok(Self {
            id: Uuid::new_v4(),
            key: Zeroizing::new(key),
        })
    }
    
    /// Retorna bytes da chave
    pub fn as_bytes(&self) -> &[u8; KEY_SIZE] {
        &self.key
    }
}

/// Engine de criptografia
pub struct CryptoEngine {
    /// Chave mestra
    master_key: EncryptionKey,
}

impl CryptoEngine {
    /// Cria nova engine com chave gerada
    pub fn new() -> Self {
        Self {
            master_key: EncryptionKey::generate(),
        }
    }
    
    /// Cria engine a partir de senha
    pub fn from_password(password: &str) -> Result<Self> {
        let salt = b"taofs-salt-v1"; // TODO: usar salt único por filesystem
        let master_key = EncryptionKey::from_password(password, salt)?;
        
        Ok(Self { master_key })
    }
    
    /// Criptografa dados
    pub fn encrypt(&self, data: &[u8]) -> Result<Vec<u8>> {
        let cipher = ChaCha20Poly1305::new_from_slice(self.master_key.as_bytes())
            .map_err(|_| CryptoError::InvalidKey)?;
        
        // Gerar nonce aleatório
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        
        // Criptografar
        let ciphertext = cipher
            .encrypt(&nonce, data)
            .map_err(|_| CryptoError::EncryptionFailed)?;
        
        // Concatenar nonce + ciphertext
        let mut result = Vec::with_capacity(NONCE_SIZE + ciphertext.len());
        result.extend_from_slice(&nonce);
        result.extend_from_slice(&ciphertext);
        
        Ok(result)
    }
    
    /// Descriptografa dados
    pub fn decrypt(&self, encrypted: &[u8]) -> Result<Vec<u8>> {
        if encrypted.len() < NONCE_SIZE {
            return Err(CryptoError::InvalidNonce);
        }
        
        let cipher = ChaCha20Poly1305::new_from_slice(self.master_key.as_bytes())
            .map_err(|_| CryptoError::InvalidKey)?;
        
        // Extrair nonce e ciphertext
        let (nonce_bytes, ciphertext) = encrypted.split_at(NONCE_SIZE);
        let nonce = Nonce::from_exact_iter(nonce_bytes.iter().copied())
            .ok_or(CryptoError::InvalidNonce)?;
        
        // Descriptografar
        let plaintext = cipher
            .decrypt(&nonce, ciphertext)
            .map_err(|_| CryptoError::DecryptionFailed)?;
        
        Ok(plaintext)
    }
    
    /// Gera hash criptográfico (BLAKE3)
    pub fn hash(&self, data: &[u8]) -> [u8; 32] {
        blake3::hash(data).into()
    }
    
    /// Gera chave derivada para um arquivo específico
    pub fn derive_file_key(&self, file_id: Uuid) -> EncryptionKey {
        use blake3::Hasher;
        
        let mut hasher = Hasher::new_keyed(self.master_key.as_bytes());
        hasher.update(file_id.as_bytes());
        
        let hash = hasher.finalize();
        
        EncryptionKey {
            id: Uuid::new_v4(),
            key: Zeroizing::new(*hash.as_bytes()),
        }
    }
}

impl Default for CryptoEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encrypt_decrypt() {
        let engine = CryptoEngine::new();
        let data = b"Hello, TaoFS! This is a secret message.";
        
        let encrypted = engine.encrypt(data).unwrap();
        assert_ne!(&encrypted[NONCE_SIZE..], data);
        
        let decrypted = engine.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, data);
    }
    
    #[test]
    fn test_password_key() {
        let engine1 = CryptoEngine::from_password("my-secret-password").unwrap();
        let engine2 = CryptoEngine::from_password("my-secret-password").unwrap();
        
        let data = b"test data";
        
        let encrypted = engine1.encrypt(data).unwrap();
        let decrypted = engine2.decrypt(&encrypted).unwrap();
        
        assert_eq!(decrypted, data);
    }
    
    #[test]
    fn test_hash() {
        let engine = CryptoEngine::new();
        let data = b"test";
        
        let hash1 = engine.hash(data);
        let hash2 = engine.hash(data);
        
        assert_eq!(hash1, hash2);
        assert_eq!(hash1.len(), 32);
    }
}
