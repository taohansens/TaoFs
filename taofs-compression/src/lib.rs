// TaoFS Compression - Compressão adaptativa

use std::io::{Read, Write};
use thiserror::Error;

/// Erros de compressão
#[derive(Error, Debug)]
pub enum CompressionError {
    #[error("Falha ao comprimir dados: {0}")]
    CompressionFailed(String),
    
    #[error("Falha ao descomprimir dados: {0}")]
    DecompressionFailed(String),
    
    #[error("Algoritmo não suportado")]
    UnsupportedAlgorithm,
}

pub type Result<T> = std::result::Result<T, CompressionError>;

/// Algoritmos de compressão disponíveis
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Algorithm {
    /// Sem compressão
    None,
    
    /// Zstandard - melhor para uso geral
    Zstd,
    
    /// LZ4 - mais rápido, menor compressão
    Lz4,
    
    /// Brotli - melhor compressão, mais lento
    Brotli,
}

impl Algorithm {
    /// Detecta melhor algoritmo para tipo de dados
    pub fn detect_best(data: &[u8]) -> Self {
        // Análise simples baseada em entropia
        let entropy = calculate_entropy(data);
        
        // Se entropia muito alta (dados já comprimidos/aleatórios)
        if entropy > 7.5 {
            return Algorithm::None;
        }
        
        // Se dados pequenos, usar LZ4 (rápido)
        if data.len() < 4096 {
            return Algorithm::Lz4;
        }
        
        // Para dados grandes e compressíveis, usar Zstd
        if entropy < 6.0 {
            return Algorithm::Zstd;
        }
        
        // Padrão: LZ4 para velocidade
        Algorithm::Lz4
    }
}

/// Engine de compressão adaptativa
pub struct CompressionEngine;

impl CompressionEngine {
    /// Comprime dados com algoritmo especificado
    pub fn compress(data: &[u8], algorithm: Algorithm) -> Result<Vec<u8>> {
        match algorithm {
            Algorithm::None => Ok(data.to_vec()),
            
            Algorithm::Zstd => {
                zstd::encode_all(data, 3) // Nível 3 (balanceado)
                    .map_err(|e| CompressionError::CompressionFailed(e.to_string()))
            }
            
            Algorithm::Lz4 => {
                let mut encoder = lz4::EncoderBuilder::new()
                    .level(4)
                    .build(Vec::new())
                    .map_err(|e| CompressionError::CompressionFailed(e.to_string()))?;
                
                encoder.write_all(data)
                    .map_err(|e| CompressionError::CompressionFailed(e.to_string()))?;
                
                let (output, result) = encoder.finish();
                result.map_err(|e| CompressionError::CompressionFailed(e.to_string()))?;
                
                Ok(output)
            }
            
            Algorithm::Brotli => {
                let mut output = Vec::new();
                let mut encoder = brotli::CompressorWriter::new(
                    &mut output,
                    4096,
                    6, // Nível de qualidade
                    22, // Tamanho da janela
                );
                
                encoder.write_all(data)
                    .map_err(|e| CompressionError::CompressionFailed(e.to_string()))?;
                
                drop(encoder);
                Ok(output)
            }
        }
    }
    
    /// Descomprime dados
    pub fn decompress(data: &[u8], algorithm: Algorithm) -> Result<Vec<u8>> {
        match algorithm {
            Algorithm::None => Ok(data.to_vec()),
            
            Algorithm::Zstd => {
                zstd::decode_all(data)
                    .map_err(|e| CompressionError::DecompressionFailed(e.to_string()))
            }
            
            Algorithm::Lz4 => {
                let mut decoder = lz4::Decoder::new(data)
                    .map_err(|e| CompressionError::DecompressionFailed(e.to_string()))?;
                
                let mut output = Vec::new();
                decoder.read_to_end(&mut output)
                    .map_err(|e| CompressionError::DecompressionFailed(e.to_string()))?;
                
                Ok(output)
            }
            
            Algorithm::Brotli => {
                let mut output = Vec::new();
                let mut decoder = brotli::Decompressor::new(data, 4096);
                
                decoder.read_to_end(&mut output)
                    .map_err(|e| CompressionError::DecompressionFailed(e.to_string()))?;
                
                Ok(output)
            }
        }
    }
    
    /// Comprime com detecção automática do melhor algoritmo
    pub fn compress_auto(data: &[u8]) -> Result<(Vec<u8>, Algorithm)> {
        let algorithm = Algorithm::detect_best(data);
        let compressed = Self::compress(data, algorithm)?;
        
        // Verifica se compressão valeu a pena (> 5% redução)
        if compressed.len() >= (data.len() * 95 / 100) {
            // Não vale a pena comprimir
            return Ok((data.to_vec(), Algorithm::None));
        }
        
        Ok((compressed, algorithm))
    }
    
    /// Calcula taxa de compressão
    pub fn compression_ratio(original_size: usize, compressed_size: usize) -> f64 {
        if original_size == 0 {
            return 0.0;
        }
        
        ((original_size - compressed_size) as f64 / original_size as f64) * 100.0
    }
}

/// Calcula entropia de Shannon dos dados (0-8 bits)
fn calculate_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    
    let mut counts = [0u32; 256];
    for &byte in data {
        counts[byte as usize] += 1;
    }
    
    let len = data.len() as f64;
    let mut entropy = 0.0;
    
    for &count in &counts {
        if count > 0 {
            let p = count as f64 / len;
            entropy -= p * p.log2();
        }
    }
    
    entropy
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compress_decompress_zstd() {
        let data = b"Hello, TaoFS! This is a test of compression. ".repeat(100);
        
        let compressed = CompressionEngine::compress(&data, Algorithm::Zstd).unwrap();
        assert!(compressed.len() < data.len());
        
        let decompressed = CompressionEngine::decompress(&compressed, Algorithm::Zstd).unwrap();
        assert_eq!(decompressed, data);
    }
    
    #[test]
    fn test_compress_auto() {
        let data = b"Repetitive data ".repeat(100);
        
        let (compressed, algorithm) = CompressionEngine::compress_auto(&data).unwrap();
        
        assert_ne!(algorithm, Algorithm::None);
        assert!(compressed.len() < data.len());
        
        let decompressed = CompressionEngine::decompress(&compressed, algorithm).unwrap();
        assert_eq!(decompressed, data);
    }
    
    #[test]
    fn test_entropy() {
        // Dados uniformes (alta entropia)
        let random: Vec<u8> = (0..256).map(|i| i as u8).collect();
        let entropy = calculate_entropy(&random);
        assert!(entropy > 7.0);
        
        // Dados repetitivos (baixa entropia)
        let repetitive = vec![b'A'; 256];
        let entropy = calculate_entropy(&repetitive);
        assert!(entropy < 1.0);
    }
    
    #[test]
    fn test_compression_ratio() {
        let ratio = CompressionEngine::compression_ratio(1000, 500);
        assert_eq!(ratio, 50.0);
    }
}
