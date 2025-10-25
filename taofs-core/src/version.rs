// Sistema de Versionamento Automático - Granular e eficiente

use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::path::Path;
use std::sync::Arc;
use rocksdb::{DB, Options};

/// Representa uma versão de um arquivo
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileVersion {
    /// ID único desta versão
    pub id: Uuid,
    
    /// ID do inode
    pub inode_id: Uuid,
    
    /// Número da versão (sequencial)
    pub version_number: u64,
    
    /// Timestamp da criação desta versão
    pub created_at: DateTime<Utc>,
    
    /// ID da versão anterior (para formar cadeia)
    pub previous_version: Option<Uuid>,
    
    /// Tamanho do arquivo nesta versão
    pub size: u64,
    
    /// Checksum do conteúdo
    pub checksum: [u8; 32],
    
    /// Delta em relação à versão anterior (se houver)
    /// None significa que é snapshot completo
    pub delta: Option<Vec<DeltaOperation>>,
    
    /// Blocos de dados (se for snapshot completo)
    pub data_blocks: Option<Vec<u64>>,
    
    /// Mensagem de commit (opcional)
    pub message: Option<String>,
    
    /// Metadados adicionais
    pub metadata: serde_json::Value,
}

/// Operação delta (para versionamento eficiente)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeltaOperation {
    /// Inserir bytes na posição
    Insert { offset: u64, data: Vec<u8> },
    
    /// Deletar bytes da posição
    Delete { offset: u64, length: u64 },
    
    /// Substituir bytes
    Replace { offset: u64, old_data: Vec<u8>, new_data: Vec<u8> },
}

/// Gerenciador de versões
pub struct VersionManager {
    /// Banco de dados de versões
    db: Arc<DB>,
    
    /// Número máximo de versões por arquivo
    max_versions: u32,
    
    /// Intervalo para criar snapshot completo (a cada N versões)
    snapshot_interval: u32,
}

impl VersionManager {
    /// Cria novo gerenciador de versões
    pub fn new(path: &Path, max_versions: u32) -> Result<Self> {
        let db_path = path.join("versions");
        std::fs::create_dir_all(&db_path)?;
        
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_compression_type(rocksdb::DBCompressionType::Zstd);
        
        let db = DB::open(&opts, db_path)?;
        
        Ok(Self {
            db: Arc::new(db),
            max_versions,
            snapshot_interval: 10, // Snapshot completo a cada 10 versões
        })
    }
    
    /// Abre gerenciador existente
    pub fn open(path: &Path) -> Result<Self> {
        let db_path = path.join("versions");
        
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.set_compression_type(rocksdb::DBCompressionType::Zstd);
        
        let db = DB::open(&opts, db_path)
            .context("Falha ao abrir banco de versões")?;
        
        Ok(Self {
            db: Arc::new(db),
            max_versions: 100,
            snapshot_interval: 10,
        })
    }
    
    /// Cria nova versão de um arquivo
    pub fn create_version(
        &self,
        inode_id: Uuid,
        data: &[u8],
        message: Option<String>,
    ) -> Result<FileVersion> {
        // Buscar última versão
        let last_version = self.get_latest_version(inode_id)?;
        
        let version_number = last_version
            .as_ref()
            .map(|v| v.version_number + 1)
            .unwrap_or(0);
        
        let checksum = blake3::hash(data).into();
        
        // Decidir se criar snapshot ou delta
        let (delta, data_blocks) = if version_number % self.snapshot_interval as u64 == 0 {
            // Criar snapshot completo
            (None, Some(vec![/* TODO: IDs dos blocos */]))
        } else if let Some(prev) = &last_version {
            // Criar delta
            let delta_ops = self.compute_delta(prev, data)?;
            (Some(delta_ops), None)
        } else {
            // Primeira versão - sempre snapshot
            (None, Some(vec![]))
        };
        
        let version = FileVersion {
            id: Uuid::new_v4(),
            inode_id,
            version_number,
            created_at: Utc::now(),
            previous_version: last_version.map(|v| v.id),
            size: data.len() as u64,
            checksum,
            delta,
            data_blocks,
            message,
            metadata: serde_json::json!({}),
        };
        
        // Salvar versão
        self.save_version(&version)?;
        
        // Limpar versões antigas se exceder limite
        self.cleanup_old_versions(inode_id)?;
        
        Ok(version)
    }
    
    /// Restaura conteúdo de uma versão específica
    pub fn restore_version(&self, version_id: Uuid) -> Result<Vec<u8>> {
        let version = self.get_version(version_id)?
            .context("Versão não encontrada")?;
        
        // Se for snapshot completo, retornar diretamente
        if let Some(_blocks) = &version.data_blocks {
            // TODO: ler blocos e retornar dados
            return Ok(vec![]);
        }
        
        // Se for delta, reconstruir aplicando deltas
        let mut data = if let Some(prev_id) = version.previous_version {
            self.restore_version(prev_id)?
        } else {
            vec![]
        };
        
        // Aplicar delta operations
        if let Some(delta) = &version.delta {
            data = self.apply_delta(&data, delta)?;
        }
        
        Ok(data)
    }
    
    /// Lista todas as versões de um arquivo
    pub fn list_versions(&self, inode_id: Uuid) -> Result<Vec<FileVersion>> {
        let prefix = format!("inode:{}:", inode_id);
        let mut versions = Vec::new();
        
        let iter = self.db.prefix_iterator(prefix.as_bytes());
        for item in iter {
            let (_, value) = item?;
            let version: FileVersion = bincode::deserialize(&value)?;
            versions.push(version);
        }
        
        versions.sort_by_key(|v| v.version_number);
        Ok(versions)
    }
    
    /// Obtém a versão mais recente de um arquivo
    pub fn get_latest_version(&self, inode_id: Uuid) -> Result<Option<FileVersion>> {
        let key = format!("latest:{}", inode_id);
        
        if let Some(value) = self.db.get(key.as_bytes())? {
            let version: FileVersion = bincode::deserialize(&value)?;
            Ok(Some(version))
        } else {
            Ok(None)
        }
    }
    
    /// Salva uma versão no banco
    fn save_version(&self, version: &FileVersion) -> Result<()> {
        let key = format!("inode:{}:{}", version.inode_id, version.version_number);
        let value = bincode::serialize(version)?;
        
        self.db.put(key.as_bytes(), &value)?;
        
        // Atualizar ponteiro de última versão
        let latest_key = format!("latest:{}", version.inode_id);
        self.db.put(latest_key.as_bytes(), &value)?;
        
        Ok(())
    }
    
    /// Obtém versão pelo ID
    fn get_version(&self, version_id: Uuid) -> Result<Option<FileVersion>> {
        let key = format!("version:{}", version_id);
        
        if let Some(value) = self.db.get(key.as_bytes())? {
            let version: FileVersion = bincode::deserialize(&value)?;
            Ok(Some(version))
        } else {
            Ok(None)
        }
    }
    
    /// Computa delta entre versão anterior e novos dados
    fn compute_delta(&self, _prev: &FileVersion, _new_data: &[u8]) -> Result<Vec<DeltaOperation>> {
        // TODO: implementar algoritmo de diff eficiente
        // Pode usar Myers diff, ou algoritmo específico para binários
        Ok(vec![])
    }
    
    /// Aplica operações delta aos dados
    fn apply_delta(&self, data: &[u8], delta: &[DeltaOperation]) -> Result<Vec<u8>> {
        let mut result = data.to_vec();
        
        for op in delta {
            match op {
                DeltaOperation::Insert { offset, data } => {
                    result.splice(*offset as usize..*offset as usize, data.clone());
                }
                DeltaOperation::Delete { offset, length } => {
                    let start = *offset as usize;
                    let end = start + *length as usize;
                    result.drain(start..end);
                }
                DeltaOperation::Replace { offset, old_data: _, new_data } => {
                    let start = *offset as usize;
                    let end = start + new_data.len();
                    result.splice(start..end, new_data.clone());
                }
            }
        }
        
        Ok(result)
    }
    
    /// Remove versões antigas além do limite
    fn cleanup_old_versions(&self, inode_id: Uuid) -> Result<()> {
        let versions = self.list_versions(inode_id)?;
        
        if versions.len() > self.max_versions as usize {
            let to_remove = versions.len() - self.max_versions as usize;
            
            for version in versions.iter().take(to_remove) {
                let key = format!("inode:{}:{}", version.inode_id, version.version_number);
                self.db.delete(key.as_bytes())?;
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_version() {
        let temp_dir = tempfile::tempdir().unwrap();
        let manager = VersionManager::new(temp_dir.path(), 100).unwrap();
        
        let inode_id = Uuid::new_v4();
        let data = b"Hello, TaoFS!";
        
        let version = manager.create_version(inode_id, data, Some("Initial version".to_string())).unwrap();
        
        assert_eq!(version.version_number, 0);
        assert_eq!(version.inode_id, inode_id);
    }
}
