// TaoFS Core - Núcleo do sistema de arquivos
// Implementação das estruturas de dados fundamentais e lógica de negócio

pub mod block;
pub mod inode;
pub mod snapshot;
pub mod version;
pub mod dedup;

// Módulos ainda não implementados (estrutura)
// pub mod btree;
// pub mod allocator;
// pub mod integrity;
// pub mod metadata;
// pub mod transaction;

pub use block::BlockManager;
pub use inode::{Inode, InodeType};
pub use snapshot::SnapshotManager;
pub use version::VersionManager;

use anyhow::Result;
use std::path::Path;

/// Configuração do sistema de arquivos TaoFS
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TaoFsConfig {
    /// Tamanho do bloco em bytes (padrão: 4096)
    pub block_size: u32,
    
    /// Habilitar compressão adaptativa
    pub compression: bool,
    
    /// Habilitar criptografia
    pub encryption: bool,
    
    /// Habilitar deduplicação
    pub deduplication: bool,
    
    /// Habilitar versionamento automático
    pub versioning: bool,
    
    /// Número máximo de versões por arquivo
    pub max_versions: u32,
    
    /// Tamanho do cache em bytes
    pub cache_size: u64,
}

impl Default for TaoFsConfig {
    fn default() -> Self {
        Self {
            block_size: 4096,
            compression: true,
            encryption: true,
            deduplication: true,
            versioning: true,
            max_versions: 100,
            cache_size: 16 * 1024 * 1024 * 1024, // 16GB
        }
    }
}

/// Sistema de arquivos TaoFS principal
pub struct TaoFs {
    config: TaoFsConfig,
    block_manager: BlockManager,
    snapshot_manager: SnapshotManager,
    version_manager: VersionManager,
}

impl TaoFs {
    /// Cria um novo sistema de arquivos TaoFS
    pub async fn create(path: &Path, config: TaoFsConfig) -> Result<Self> {
        tracing::info!("Criando novo sistema de arquivos TaoFS em {:?}", path);
        
        let block_manager = BlockManager::new(path, config.block_size)?;
        let snapshot_manager = SnapshotManager::new(path)?;
        let version_manager = VersionManager::new(path, config.max_versions)?;
        
        Ok(Self {
            config,
            block_manager,
            snapshot_manager,
            version_manager,
        })
    }
    
    /// Abre um sistema de arquivos TaoFS existente
    pub async fn open(path: &Path) -> Result<Self> {
        tracing::info!("Abrindo sistema de arquivos TaoFS em {:?}", path);
        
        // Carregar configuração salva
        let config = TaoFsConfig::default(); // TODO: carregar do disco
        
        let block_manager = BlockManager::open(path)?;
        let snapshot_manager = SnapshotManager::open(path)?;
        let version_manager = VersionManager::open(path)?;
        
        Ok(Self {
            config,
            block_manager,
            snapshot_manager,
            version_manager,
        })
    }
    
    /// Retorna a configuração atual
    pub fn config(&self) -> &TaoFsConfig {
        &self.config
    }
    
    /// Carrega um inode do disco pelo UUID
    pub fn load_inode(&self, uuid: uuid::Uuid) -> Result<Option<Inode>> {
        // TODO: Implementar carregamento real do RocksDB
        // Por enquanto retorna None
        Ok(None)
    }
    
    /// Salva um inode no disco
    pub fn save_inode(&mut self, inode: &Inode) -> Result<()> {
        // TODO: Implementar salvamento real no RocksDB
        // Por enquanto não faz nada
        Ok(())
    }
    
    /// Cria o inode raiz do filesystem
    pub fn create_root_inode(&mut self) -> Result<Inode> {
        let perms = inode::Permissions {
            mode: 0o755,
            uid: 0,
            gid: 0,
        };
        
        let root = Inode::new_directory(perms);
        self.save_inode(&root)?;
        Ok(root)
    }
    
    /// Retorna referência ao gerenciador de blocos
    pub fn block_manager(&self) -> &BlockManager {
        &self.block_manager
    }
    
    /// Retorna referência ao gerenciador de snapshots
    pub fn snapshot_manager(&self) -> &SnapshotManager {
        &self.snapshot_manager
    }
    
    /// Retorna referência ao gerenciador de versões
    pub fn version_manager(&self) -> &VersionManager {
        &self.version_manager
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_create_filesystem() {
        let temp_dir = tempfile::tempdir().unwrap();
        let config = TaoFsConfig::default();
        
        let fs = TaoFs::create(temp_dir.path(), config).await;
        assert!(fs.is_ok());
    }
}
