// Gerenciador de Blocos - Alocação e gerenciamento de blocos de dados

use anyhow::{Result, Context};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use parking_lot::RwLock;
use dashmap::DashMap;
use rocksdb::{DB, Options, WriteBatch};

/// Tamanho padrão do bloco (4KB)
pub const DEFAULT_BLOCK_SIZE: u32 = 4096;

/// ID de um bloco
pub type BlockId = u64;

/// Representa um bloco de dados
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub id: BlockId,
    pub data: Vec<u8>,
    pub checksum: [u8; 32],
}

impl Block {
    /// Cria um novo bloco com os dados fornecidos
    pub fn new(id: BlockId, data: Vec<u8>) -> Self {
        let checksum = blake3::hash(&data).into();
        Self { id, data, checksum }
    }
    
    /// Verifica a integridade do bloco
    pub fn verify_integrity(&self) -> bool {
        let computed = blake3::hash(&self.data);
        computed.as_bytes() == &self.checksum
    }
}

/// Gerenciador de blocos - responsável por alocar e gerenciar blocos
pub struct BlockManager {
    /// Caminho do diretório de dados
    data_path: PathBuf,
    
    /// Tamanho do bloco em bytes
    block_size: u32,
    
    /// Banco de dados para metadados de blocos
    metadata_db: Arc<DB>,
    
    /// Cache de blocos em memória (BlockId -> Block)
    cache: Arc<DashMap<BlockId, Arc<Block>>>,
    
    /// Próximo ID de bloco livre
    next_block_id: Arc<RwLock<BlockId>>,
    
    /// Mapa de blocos livres (free list)
    free_blocks: Arc<RwLock<Vec<BlockId>>>,
}

impl BlockManager {
    /// Cria um novo gerenciador de blocos
    pub fn new(path: &Path, block_size: u32) -> Result<Self> {
        let data_path = path.join("blocks");
        std::fs::create_dir_all(&data_path)?;
        
        let metadata_path = path.join("metadata");
        std::fs::create_dir_all(&metadata_path)?;
        
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_compression_type(rocksdb::DBCompressionType::Zstd);
        
        let metadata_db = DB::open(&opts, metadata_path)?;
        
        Ok(Self {
            data_path,
            block_size,
            metadata_db: Arc::new(metadata_db),
            cache: Arc::new(DashMap::new()),
            next_block_id: Arc::new(RwLock::new(0)),
            free_blocks: Arc::new(RwLock::new(Vec::new())),
        })
    }
    
    /// Abre um gerenciador de blocos existente
    pub fn open(path: &Path) -> Result<Self> {
        let data_path = path.join("blocks");
        let metadata_path = path.join("metadata");
        
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_compression_type(rocksdb::DBCompressionType::Zstd);
        
        let metadata_db = DB::open(&opts, metadata_path)
            .context("Falha ao abrir banco de metadados")?;
        
        // Carregar next_block_id do disco
        let next_id = if let Some(val) = metadata_db.get(b"next_block_id")? {
            let slice: &[u8] = &val;
            let bytes: [u8; 8] = slice.try_into()
                .map_err(|_| anyhow::anyhow!("Invalid block ID format"))?;
            u64::from_le_bytes(bytes)
        } else {
            0
        };
        
        Ok(Self {
            data_path,
            block_size: DEFAULT_BLOCK_SIZE,
            metadata_db: Arc::new(metadata_db),
            cache: Arc::new(DashMap::new()),
            next_block_id: Arc::new(RwLock::new(next_id)),
            free_blocks: Arc::new(RwLock::new(Vec::new())),
        })
    }
    
    /// Aloca um novo bloco
    pub fn allocate_block(&self) -> Result<BlockId> {
        // Primeiro tenta reusar bloco livre
        if let Some(id) = self.free_blocks.write().pop() {
            return Ok(id);
        }
        
        // Se não houver blocos livres, aloca novo
        let mut next_id = self.next_block_id.write();
        let block_id = *next_id;
        *next_id += 1;
        
        // Persiste next_block_id
        self.metadata_db.put(b"next_block_id", &next_id.to_le_bytes())?;
        
        Ok(block_id)
    }
    
    /// Libera um bloco para reutilização
    pub fn free_block(&self, block_id: BlockId) -> Result<()> {
        self.free_blocks.write().push(block_id);
        
        // Remove do cache
        self.cache.remove(&block_id);
        
        // Remove do disco (ou marca como livre)
        let key = format!("block:{}", block_id);
        self.metadata_db.delete(key.as_bytes())?;
        
        Ok(())
    }
    
    /// Escreve dados em um bloco
    pub fn write_block(&self, block_id: BlockId, data: Vec<u8>) -> Result<()> {
        if data.len() > self.block_size as usize {
            anyhow::bail!(
                "Dados excedem tamanho do bloco: {} > {}",
                data.len(),
                self.block_size
            );
        }
        
        let block = Arc::new(Block::new(block_id, data.clone()));
        
        // Atualiza cache
        self.cache.insert(block_id, block.clone());
        
        // Persiste no disco
        let key = format!("block:{}", block_id);
        let value = bincode::serialize(&block.as_ref())?;
        self.metadata_db.put(key.as_bytes(), value)?;
        
        Ok(())
    }
    
    /// Lê dados de um bloco
    pub fn read_block(&self, block_id: BlockId) -> Result<Arc<Block>> {
        // Verifica cache primeiro
        if let Some(block) = self.cache.get(&block_id) {
            return Ok(block.clone());
        }
        
        // Se não estiver em cache, lê do disco
        let key = format!("block:{}", block_id);
        let value = self.metadata_db.get(key.as_bytes())?
            .context("Bloco não encontrado")?;
        
        let block: Block = bincode::deserialize(&value)?;
        
        // Verifica integridade
        if !block.verify_integrity() {
            anyhow::bail!("Falha na verificação de integridade do bloco {}", block_id);
        }
        
        let block = Arc::new(block);
        
        // Adiciona ao cache
        self.cache.insert(block_id, block.clone());
        
        Ok(block)
    }
    
    /// Escreve múltiplos blocos em uma transação
    pub fn write_blocks_atomic(&self, blocks: Vec<(BlockId, Vec<u8>)>) -> Result<()> {
        let mut batch = WriteBatch::default();
        
        for (block_id, data) in blocks {
            let block = Block::new(block_id, data);
            let key = format!("block:{}", block_id);
            let value = bincode::serialize(&block)?;
            batch.put(key.as_bytes(), value);
            
            // Atualiza cache
            self.cache.insert(block_id, Arc::new(block));
        }
        
        self.metadata_db.write(batch)?;
        Ok(())
    }
    
    /// Retorna o tamanho do bloco
    pub fn block_size(&self) -> u32 {
        self.block_size
    }
    
    /// Retorna estatísticas do gerenciador
    pub fn stats(&self) -> BlockManagerStats {
        BlockManagerStats {
            total_blocks: *self.next_block_id.read(),
            free_blocks: self.free_blocks.read().len() as u64,
            cached_blocks: self.cache.len() as u64,
            block_size: self.block_size,
        }
    }
}

/// Estatísticas do gerenciador de blocos
#[derive(Debug, Clone)]
pub struct BlockManagerStats {
    pub total_blocks: u64,
    pub free_blocks: u64,
    pub cached_blocks: u64,
    pub block_size: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_allocate_block() {
        let temp_dir = tempfile::tempdir().unwrap();
        let manager = BlockManager::new(temp_dir.path(), DEFAULT_BLOCK_SIZE).unwrap();
        
        let block_id = manager.allocate_block().unwrap();
        assert_eq!(block_id, 0);
        
        let block_id2 = manager.allocate_block().unwrap();
        assert_eq!(block_id2, 1);
    }
    
    #[test]
    fn test_write_read_block() {
        let temp_dir = tempfile::tempdir().unwrap();
        let manager = BlockManager::new(temp_dir.path(), DEFAULT_BLOCK_SIZE).unwrap();
        
        let block_id = manager.allocate_block().unwrap();
        let data = b"Hello, TaoFS!".to_vec();
        
        manager.write_block(block_id, data.clone()).unwrap();
        
        let block = manager.read_block(block_id).unwrap();
        assert_eq!(block.data, data);
        assert!(block.verify_integrity());
    }
}
