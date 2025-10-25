// Estrutura de Inode - Representa arquivos e diretórios no TaoFS

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::BTreeMap;

/// Tipo de inode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InodeType {
    RegularFile,
    Directory,
    Symlink,
    Fifo,
    Socket,
    BlockDevice,
    CharDevice,
}

/// Permissões Unix
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Permissions {
    pub mode: u16,
    pub uid: u32,
    pub gid: u32,
}

impl Default for Permissions {
    fn default() -> Self {
        Self {
            mode: 0o644,
            uid: 1000,
            gid: 1000,
        }
    }
}

/// Extended attributes (xattrs)
pub type ExtendedAttributes = BTreeMap<String, Vec<u8>>;

/// Inode - Estrutura fundamental que representa um arquivo ou diretório
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inode {
    /// ID único do inode (UUID v4)
    pub id: Uuid,
    
    /// Tipo do inode
    pub inode_type: InodeType,
    
    /// Permissões Unix
    pub permissions: Permissions,
    
    /// Tamanho do arquivo em bytes
    pub size: u64,
    
    /// Número de hard links
    pub nlink: u32,
    
    /// Timestamps
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub accessed_at: DateTime<Utc>,
    pub changed_at: DateTime<Utc>,
    
    /// IDs dos blocos de dados (para arquivos)
    /// Usa extent-based allocation para eficiência
    pub data_blocks: Vec<BlockExtent>,
    
    /// Para diretórios: mapa de nome -> inode ID
    pub directory_entries: Option<BTreeMap<String, Uuid>>,
    
    /// Para symlinks: caminho do link
    pub symlink_target: Option<String>,
    
    /// Checksum BLAKE3 do conteúdo
    pub checksum: Option<[u8; 32]>,
    
    /// ID da chave de criptografia (se criptografado)
    pub encryption_key_id: Option<Uuid>,
    
    /// Algoritmo de compressão usado
    pub compression_algorithm: Option<CompressionAlgorithm>,
    
    /// ID do primeiro bloco na cadeia de versões
    pub version_chain_head: Option<Uuid>,
    
    /// Número da versão atual
    pub version_number: u64,
    
    /// Extended attributes
    pub xattrs: ExtendedAttributes,
}

/// Representa um extent (range contíguo de blocos)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockExtent {
    /// Offset lógico no arquivo
    pub logical_offset: u64,
    
    /// Endereço físico do primeiro bloco
    pub physical_block: u64,
    
    /// Número de blocos contíguos
    pub block_count: u32,
    
    /// Hash do conteúdo (para deduplicação)
    pub content_hash: [u8; 32],
}

/// Algoritmos de compressão suportados
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompressionAlgorithm {
    None,
    Zstd,
    Lz4,
    Brotli,
}

impl Inode {
    /// Cria um novo inode para arquivo regular
    pub fn new_file(permissions: Permissions) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            inode_type: InodeType::RegularFile,
            permissions,
            size: 0,
            nlink: 1,
            created_at: now,
            modified_at: now,
            accessed_at: now,
            changed_at: now,
            data_blocks: Vec::new(),
            directory_entries: None,
            symlink_target: None,
            checksum: None,
            encryption_key_id: None,
            compression_algorithm: Some(CompressionAlgorithm::Zstd),
            version_chain_head: None,
            version_number: 0,
            xattrs: BTreeMap::new(),
        }
    }
    
    /// Cria um novo inode para diretório
    pub fn new_directory(permissions: Permissions) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            inode_type: InodeType::Directory,
            permissions,
            size: 0,
            nlink: 2, // . e ..
            created_at: now,
            modified_at: now,
            accessed_at: now,
            changed_at: now,
            data_blocks: Vec::new(),
            directory_entries: Some(BTreeMap::new()),
            symlink_target: None,
            checksum: None,
            encryption_key_id: None,
            compression_algorithm: None,
            version_chain_head: None,
            version_number: 0,
            xattrs: BTreeMap::new(),
        }
    }
    
    /// Cria um novo symlink
    pub fn new_symlink(target: String, permissions: Permissions) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            inode_type: InodeType::Symlink,
            permissions,
            size: target.len() as u64,
            nlink: 1,
            created_at: now,
            modified_at: now,
            accessed_at: now,
            changed_at: now,
            data_blocks: Vec::new(),
            directory_entries: None,
            symlink_target: Some(target),
            checksum: None,
            encryption_key_id: None,
            compression_algorithm: None,
            version_chain_head: None,
            version_number: 0,
            xattrs: BTreeMap::new(),
        }
    }
    
    /// Atualiza o timestamp de acesso
    pub fn touch_accessed(&mut self) {
        self.accessed_at = Utc::now();
    }
    
    /// Atualiza o timestamp de modificação
    pub fn touch_modified(&mut self) {
        self.modified_at = Utc::now();
        self.changed_at = Utc::now();
    }
    
    /// Calcula o checksum do conteúdo atual
    pub fn calculate_checksum(&self, data: &[u8]) -> [u8; 32] {
        blake3::hash(data).into()
    }
    
    /// Verifica se é um diretório
    pub fn is_directory(&self) -> bool {
        self.inode_type == InodeType::Directory
    }
    
    /// Verifica se é um arquivo regular
    pub fn is_regular_file(&self) -> bool {
        self.inode_type == InodeType::RegularFile
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_file_inode() {
        let perms = Permissions::default();
        let inode = Inode::new_file(perms);
        
        assert!(inode.is_regular_file());
        assert_eq!(inode.size, 0);
        assert_eq!(inode.nlink, 1);
    }
    
    #[test]
    fn test_create_directory_inode() {
        let perms = Permissions::default();
        let inode = Inode::new_directory(perms);
        
        assert!(inode.is_directory());
        assert_eq!(inode.nlink, 2);
        assert!(inode.directory_entries.is_some());
    }
    
    #[test]
    fn test_checksum() {
        let perms = Permissions::default();
        let inode = Inode::new_file(perms);
        
        let data = b"Hello, TaoFS!";
        let checksum = inode.calculate_checksum(data);
        
        assert_eq!(checksum.len(), 32);
    }
}
