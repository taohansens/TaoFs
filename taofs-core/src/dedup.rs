// Sistema de Deduplicação - Elimina dados duplicados

use anyhow::Result;
use std::sync::Arc;
use dashmap::DashMap;
use parking_lot::RwLock;

/// Hash usado para deduplicação (BLAKE3)
pub type ContentHash = [u8; 32];

/// Contador de referências para um bloco
#[derive(Debug, Clone)]
struct RefCount {
    /// Número de referências
    count: u64,
    
    /// ID do bloco físico
    block_id: u64,
    
    /// Tamanho dos dados
    size: usize,
}

/// Engine de deduplicação
pub struct DedupEngine {
    /// Mapa de hash -> (block_id, ref_count)
    hash_to_block: Arc<DashMap<ContentHash, RefCount>>,
    
    /// Estatísticas
    stats: Arc<RwLock<DedupStats>>,
}

/// Estatísticas de deduplicação
#[derive(Debug, Clone, Default)]
pub struct DedupStats {
    /// Total de bytes salvos por deduplicação
    pub bytes_saved: u64,
    
    /// Número de blocos deduplicados
    pub blocks_deduped: u64,
    
    /// Total de bytes únicos armazenados
    pub unique_bytes: u64,
    
    /// Total de bytes lógicos (com duplicatas)
    pub logical_bytes: u64,
}

impl DedupStats {
    /// Calcula taxa de deduplicação (%)
    pub fn dedup_ratio(&self) -> f64 {
        if self.logical_bytes == 0 {
            return 0.0;
        }
        
        (self.bytes_saved as f64 / self.logical_bytes as f64) * 100.0
    }
}

impl DedupEngine {
    /// Cria nova engine de deduplicação
    pub fn new() -> Self {
        Self {
            hash_to_block: Arc::new(DashMap::new()),
            stats: Arc::new(RwLock::new(DedupStats::default())),
        }
    }
    
    /// Registra um bloco de dados
    /// Retorna (block_id, is_duplicate)
    pub fn register_block(&self, data: &[u8], block_id: u64) -> Result<(u64, bool)> {
        let hash = blake3::hash(data);
        let hash_bytes: ContentHash = hash.into();
        
        // Verificar se já existe
        if let Some(mut entry) = self.hash_to_block.get_mut(&hash_bytes) {
            // Bloco duplicado - incrementar ref count
            entry.count += 1;
            let existing_id = entry.block_id;
            
            // Atualizar estatísticas
            let mut stats = self.stats.write();
            stats.bytes_saved += data.len() as u64;
            stats.blocks_deduped += 1;
            stats.logical_bytes += data.len() as u64;
            
            tracing::debug!(
                "Bloco deduplicado: hash={}, block_id={}, refs={}",
                hex::encode(&hash_bytes[..8]),
                existing_id,
                entry.count
            );
            
            return Ok((existing_id, true));
        }
        
        // Novo bloco único
        self.hash_to_block.insert(
            hash_bytes,
            RefCount {
                count: 1,
                block_id,
                size: data.len(),
            },
        );
        
        // Atualizar estatísticas
        let mut stats = self.stats.write();
        stats.unique_bytes += data.len() as u64;
        stats.logical_bytes += data.len() as u64;
        
        Ok((block_id, false))
    }
    
    /// Remove referência de um bloco
    /// Retorna true se o bloco pode ser deletado (ref count = 0)
    pub fn unregister_block(&self, hash: &ContentHash) -> Result<bool> {
        if let Some(mut entry) = self.hash_to_block.get_mut(hash) {
            entry.count -= 1;
            
            if entry.count == 0 {
                // Última referência - bloco pode ser deletado
                let size = entry.size;
                drop(entry);
                self.hash_to_block.remove(hash);
                
                // Atualizar estatísticas
                let mut stats = self.stats.write();
                stats.unique_bytes = stats.unique_bytes.saturating_sub(size as u64);
                
                return Ok(true);
            }
        }
        
        Ok(false)
    }
    
    /// Busca block_id pelo hash
    pub fn lookup(&self, hash: &ContentHash) -> Option<u64> {
        self.hash_to_block.get(hash).map(|entry| entry.block_id)
    }
    
    /// Retorna estatísticas de deduplicação
    pub fn stats(&self) -> DedupStats {
        self.stats.read().clone()
    }
    
    /// Reseta estatísticas
    pub fn reset_stats(&self) {
        *self.stats.write() = DedupStats::default();
    }
}

impl Default for DedupEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dedup_identical_blocks() {
        let engine = DedupEngine::new();
        let data = b"Hello, TaoFS!";
        
        // Primeiro bloco
        let (block_id1, is_dup1) = engine.register_block(data, 1).unwrap();
        assert_eq!(block_id1, 1);
        assert!(!is_dup1);
        
        // Segundo bloco idêntico
        let (block_id2, is_dup2) = engine.register_block(data, 2).unwrap();
        assert_eq!(block_id2, 1); // Deve retornar ID do primeiro bloco
        assert!(is_dup2);
        
        let stats = engine.stats();
        assert_eq!(stats.bytes_saved, data.len() as u64);
        assert_eq!(stats.blocks_deduped, 1);
    }
    
    #[test]
    fn test_dedup_different_blocks() {
        let engine = DedupEngine::new();
        
        let (_, is_dup1) = engine.register_block(b"data1", 1).unwrap();
        let (_, is_dup2) = engine.register_block(b"data2", 2).unwrap();
        
        assert!(!is_dup1);
        assert!(!is_dup2);
        
        let stats = engine.stats();
        assert_eq!(stats.bytes_saved, 0);
    }
    
    #[test]
    fn test_unregister_block() {
        let engine = DedupEngine::new();
        let data = b"test";
        let hash: ContentHash = blake3::hash(data).into();
        
        engine.register_block(data, 1).unwrap();
        engine.register_block(data, 2).unwrap(); // Duplicata
        
        // Primeira remoção - ainda há referências
        let can_delete = engine.unregister_block(&hash).unwrap();
        assert!(!can_delete);
        
        // Segunda remoção - última referência
        let can_delete = engine.unregister_block(&hash).unwrap();
        assert!(can_delete);
    }
}
