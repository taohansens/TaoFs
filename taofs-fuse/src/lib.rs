// TaoFS FUSE - Interface FUSE para montar o filesystem
// Implementa todas as operações necessárias para montar o TaoFS como filesystem

use fuser::{
    FileAttr, FileType, Filesystem, MountOption, ReplyAttr, ReplyData, ReplyDirectory,
    ReplyEntry, ReplyWrite, Request, TimeOrNow, ReplyOpen, ReplyCreate, ReplyStatfs,
};
use libc::{ENOENT, EISDIR, ENOTDIR, EEXIST, ENOTEMPTY};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Arc, RwLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use taofs_core::{Inode, InodeType, TaoFs};
use tracing::{debug, info};
use uuid::Uuid;

/// Converte InodeType do TaoFS para FileType do FUSE
fn inode_type_to_file_type(inode_type: InodeType) -> FileType {
    match inode_type {
        InodeType::RegularFile => FileType::RegularFile,
        InodeType::Directory => FileType::Directory,
        InodeType::Symlink => FileType::Symlink,
        InodeType::BlockDevice => FileType::BlockDevice,
        InodeType::CharDevice => FileType::CharDevice,
        InodeType::Fifo => FileType::NamedPipe,
        InodeType::Socket => FileType::Socket,
    }
}

/// Converte DateTime para SystemTime
fn datetime_to_systemtime(dt: chrono::DateTime<chrono::Utc>) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(dt.timestamp() as u64)
}

/// Converte Inode do TaoFS para FileAttr do FUSE
fn inode_to_file_attr(inode: &Inode, ino: u64) -> FileAttr {
    FileAttr {
        ino,
        size: inode.size,
        blocks: (inode.size + 511) / 512, // Blocos de 512 bytes
        atime: datetime_to_systemtime(inode.accessed_at),
        mtime: datetime_to_systemtime(inode.modified_at),
        ctime: datetime_to_systemtime(inode.changed_at),
        crtime: datetime_to_systemtime(inode.created_at),
        kind: inode_type_to_file_type(inode.inode_type),
        perm: inode.permissions.mode,
        nlink: inode.nlink,
        uid: inode.permissions.uid,
        gid: inode.permissions.gid,
        rdev: 0,
        blksize: 4096,
        flags: 0,
    }
}

/// Estrutura principal da interface FUSE do TaoFS
pub struct TaoFsFuse {
    /// Sistema de arquivos TaoFS
    fs: Arc<RwLock<TaoFs>>,
    
    /// Mapeamento de UUID para inode number (para FUSE)
    uuid_to_ino: Arc<RwLock<HashMap<Uuid, u64>>>,
    
    /// Mapeamento inverso: inode number para UUID
    ino_to_uuid: Arc<RwLock<HashMap<u64, Uuid>>>,
    
    /// Cache de inodes
    inode_cache: Arc<RwLock<HashMap<u64, Inode>>>,
    
    /// Próximo inode number disponível
    next_ino: Arc<RwLock<u64>>,
    
    /// UUID do inode raiz
    root_uuid: Uuid,
}

impl TaoFsFuse {
    /// Cria uma nova interface FUSE para o TaoFS
    pub fn new(fs: TaoFs, root_uuid: Uuid) -> Self {
        let mut uuid_to_ino = HashMap::new();
        let mut ino_to_uuid = HashMap::new();
        
        // Inode raiz sempre tem número 1
        uuid_to_ino.insert(root_uuid, 1);
        ino_to_uuid.insert(1, root_uuid);
        
        Self {
            fs: Arc::new(RwLock::new(fs)),
            uuid_to_ino: Arc::new(RwLock::new(uuid_to_ino)),
            ino_to_uuid: Arc::new(RwLock::new(ino_to_uuid)),
            inode_cache: Arc::new(RwLock::new(HashMap::new())),
            next_ino: Arc::new(RwLock::new(2)), // Começamos do 2 (raiz é 1)
            root_uuid,
        }
    }
    
    /// Obtém ou aloca um inode number para um UUID
    fn get_or_alloc_ino(&self, uuid: Uuid) -> u64 {
        let mut uuid_to_ino = self.uuid_to_ino.write().unwrap();
        
        if let Some(&ino) = uuid_to_ino.get(&uuid) {
            return ino;
        }
        
        let mut next_ino = self.next_ino.write().unwrap();
        let ino = *next_ino;
        *next_ino += 1;
        
        uuid_to_ino.insert(uuid, ino);
        self.ino_to_uuid.write().unwrap().insert(ino, uuid);
        
        ino
    }
    
    /// Obtém o UUID correspondente a um inode number
    fn get_uuid(&self, ino: u64) -> Option<Uuid> {
        self.ino_to_uuid.read().unwrap().get(&ino).copied()
    }
    
    /// Carrega um inode do cache ou do disco
    fn load_inode(&self, ino: u64) -> Option<Inode> {
        // Verificar cache primeiro
        if let Some(inode) = self.inode_cache.read().unwrap().get(&ino) {
            return Some(inode.clone());
        }
        
        // Se não estiver em cache, carregar do disco
        let uuid = self.get_uuid(ino)?;
        
        // TODO: Implementar carregamento real do disco
        // Por enquanto, retornar None
        None
    }
    
    /// Salva um inode no cache e no disco
    fn save_inode(&self, ino: u64, inode: Inode) {
        // Salvar em cache
        self.inode_cache.write().unwrap().insert(ino, inode.clone());
        
        // TODO: Implementar salvamento real no disco
    }
    
    /// Monta o filesystem
    pub fn mount<P: AsRef<Path>>(
        self,
        mountpoint: P,
        options: &[MountOption],
    ) -> anyhow::Result<()> {
        info!("Montando TaoFS em {:?}", mountpoint.as_ref());
        fuser::mount2(self, mountpoint, options)
            .map_err(|e| anyhow::anyhow!("Erro ao montar FUSE: {}", e))
    }
}

impl Filesystem for TaoFsFuse {
    /// Obtém atributos de um arquivo/diretório
    fn lookup(&mut self, _req: &Request, parent: u64, name: &OsStr, reply: ReplyEntry) {
        debug!("lookup(parent={}, name={:?})", parent, name);
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai
        let parent_inode = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Verificar se é diretório
        if !parent_inode.is_directory() {
            reply.error(ENOTDIR);
            return;
        }
        
        // Buscar entrada no diretório
        if let Some(entries) = &parent_inode.directory_entries {
            if let Some(&child_uuid) = entries.get(name_str) {
                let child_ino = self.get_or_alloc_ino(child_uuid);
                
                // Carregar inode do filho
                if let Some(child_inode) = self.load_inode(child_ino) {
                    let attr = inode_to_file_attr(&child_inode, child_ino);
                    let ttl = Duration::from_secs(1);
                    reply.entry(&ttl, &attr, 0);
                    return;
                }
            }
        }
        
        reply.error(ENOENT);
    }
    
    /// Obtém atributos de um inode
    fn getattr(&mut self, _req: &Request, ino: u64, reply: ReplyAttr) {
        debug!("getattr(ino={})", ino);
        
        // Inode raiz especial (criado dinamicamente)
        if ino == 1 {
            let now = SystemTime::now();
            let attr = FileAttr {
                ino: 1,
                size: 0,
                blocks: 0,
                atime: now,
                mtime: now,
                ctime: now,
                crtime: now,
                kind: FileType::Directory,
                perm: 0o755,
                nlink: 2,
                uid: 1000,
                gid: 1000,
                rdev: 0,
                blksize: 4096,
                flags: 0,
            };
            reply.attr(&Duration::from_secs(1), &attr);
            return;
        }
        
        match self.load_inode(ino) {
            Some(inode) => {
                let attr = inode_to_file_attr(&inode, ino);
                reply.attr(&Duration::from_secs(1), &attr);
            }
            None => reply.error(ENOENT),
        }
    }
    
    /// Lê dados de um arquivo
    fn read(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        size: u32,
        _flags: i32,
        _lock: Option<u64>,
        reply: ReplyData,
    ) {
        debug!("read(ino={}, offset={}, size={})", ino, offset, size);
        
        let inode = match self.load_inode(ino) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !inode.is_regular_file() {
            reply.error(EISDIR);
            return;
        }
        
        // TODO: Implementar leitura real dos blocos
        // Por enquanto, retornar dados vazios
        let data = vec![0u8; size as usize];
        reply.data(&data);
    }
    
    /// Escreve dados em um arquivo
    fn write(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        data: &[u8],
        _write_flags: u32,
        _flags: i32,
        _lock: Option<u64>,
        reply: ReplyWrite,
    ) {
        debug!("write(ino={}, offset={}, size={})", ino, offset, data.len());
        
        let mut inode = match self.load_inode(ino) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !inode.is_regular_file() {
            reply.error(EISDIR);
            return;
        }
        
        // Atualizar tamanho do arquivo
        let end_offset = offset as u64 + data.len() as u64;
        if end_offset > inode.size {
            inode.size = end_offset;
        }
        
        // Atualizar timestamp de modificação
        inode.touch_modified();
        
        // TODO: Implementar escrita real nos blocos
        
        // Salvar inode atualizado
        self.save_inode(ino, inode);
        
        reply.written(data.len() as u32);
    }
    
    /// Lista conteúdo de um diretório
    fn readdir(
        &mut self,
        _req: &Request,
        ino: u64,
        _fh: u64,
        offset: i64,
        mut reply: ReplyDirectory,
    ) {
        debug!("readdir(ino={}, offset={})", ino, offset);
        
        let inode = match self.load_inode(ino) {
            Some(inode) => inode,
            None => {
                // Diretório raiz especial
                if ino == 1 {
                    if offset == 0 {
                        reply.add(1, 0, FileType::Directory, ".");
                        reply.add(1, 1, FileType::Directory, "..");
                    }
                    reply.ok();
                    return;
                }
                reply.error(ENOENT);
                return;
            }
        };
        
        if !inode.is_directory() {
            reply.error(ENOTDIR);
            return;
        }
        
        let mut entries = vec![
            (ino, FileType::Directory, ".".to_string()),
            (ino, FileType::Directory, "..".to_string()),
        ];
        
        // Adicionar entradas do diretório
        if let Some(dir_entries) = &inode.directory_entries {
            for (name, &uuid) in dir_entries {
                let child_ino = self.get_or_alloc_ino(uuid);
                if let Some(child_inode) = self.load_inode(child_ino) {
                    let file_type = inode_type_to_file_type(child_inode.inode_type);
                    entries.push((child_ino, file_type, name.clone()));
                }
            }
        }
        
        // Pular entradas antes do offset
        for (i, entry) in entries.iter().enumerate().skip(offset as usize) {
            if reply.add(entry.0, (i + 1) as i64, entry.1, &entry.2) {
                break; // Buffer cheio
            }
        }
        
        reply.ok();
    }
    
    /// Cria um novo arquivo
    fn create(
        &mut self,
        req: &Request,
        parent: u64,
        name: &OsStr,
        mode: u32,
        _umask: u32,
        flags: i32,
        reply: ReplyCreate,
    ) {
        debug!("create(parent={}, name={:?}, mode={:#o})", parent, name, mode);
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai
        let mut parent_inode = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !parent_inode.is_directory() {
            reply.error(ENOTDIR);
            return;
        }
        
        // Verificar se arquivo já existe
        if let Some(entries) = &parent_inode.directory_entries {
            if entries.contains_key(name_str) {
                reply.error(EEXIST);
                return;
            }
        }
        
        // Criar novo inode
        let mut new_inode = Inode::new_file(taofs_core::inode::Permissions {
            mode: mode as u16,
            uid: req.uid(),
            gid: req.gid(),
        });
        
        let new_uuid = new_inode.id;
        let new_ino = self.get_or_alloc_ino(new_uuid);
        
        // Adicionar entrada no diretório pai
        if let Some(entries) = &mut parent_inode.directory_entries {
            entries.insert(name_str.to_string(), new_uuid);
        }
        
        parent_inode.touch_modified();
        
        // Salvar ambos os inodes
        self.save_inode(parent, parent_inode);
        self.save_inode(new_ino, new_inode.clone());
        
        let attr = inode_to_file_attr(&new_inode, new_ino);
        let ttl = Duration::from_secs(1);
        reply.created(&ttl, &attr, 0, 0, flags as u32);
    }
    
    /// Cria um novo diretório
    fn mkdir(
        &mut self,
        req: &Request,
        parent: u64,
        name: &OsStr,
        mode: u32,
        _umask: u32,
        reply: ReplyEntry,
    ) {
        debug!("mkdir(parent={}, name={:?}, mode={:#o})", parent, name, mode);
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai
        let mut parent_inode = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !parent_inode.is_directory() {
            reply.error(ENOTDIR);
            return;
        }
        
        // Verificar se diretório já existe
        if let Some(entries) = &parent_inode.directory_entries {
            if entries.contains_key(name_str) {
                reply.error(EEXIST);
                return;
            }
        }
        
        // Criar novo inode de diretório
        let mut new_inode = Inode::new_directory(taofs_core::inode::Permissions {
            mode: mode as u16,
            uid: req.uid(),
            gid: req.gid(),
        });
        
        let new_uuid = new_inode.id;
        let new_ino = self.get_or_alloc_ino(new_uuid);
        
        // Adicionar entrada no diretório pai
        if let Some(entries) = &mut parent_inode.directory_entries {
            entries.insert(name_str.to_string(), new_uuid);
        }
        
        parent_inode.nlink += 1; // Subdiretório adiciona link
        parent_inode.touch_modified();
        
        // Salvar ambos os inodes
        self.save_inode(parent, parent_inode);
        self.save_inode(new_ino, new_inode.clone());
        
        let attr = inode_to_file_attr(&new_inode, new_ino);
        let ttl = Duration::from_secs(1);
        reply.entry(&ttl, &attr, 0);
    }
    
    /// Remove um arquivo
    fn unlink(&mut self, _req: &Request, parent: u64, name: &OsStr, reply: fuser::ReplyEmpty) {
        debug!("unlink(parent={}, name={:?})", parent, name);
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai
        let mut parent_inode = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !parent_inode.is_directory() {
            reply.error(ENOTDIR);
            return;
        }
        
        // Remover entrada do diretório
        if let Some(entries) = &mut parent_inode.directory_entries {
            if entries.remove(name_str).is_some() {
                parent_inode.touch_modified();
                self.save_inode(parent, parent_inode);
                reply.ok();
                return;
            }
        }
        
        reply.error(ENOENT);
    }
    
    /// Remove um diretório vazio
    fn rmdir(&mut self, _req: &Request, parent: u64, name: &OsStr, reply: fuser::ReplyEmpty) {
        debug!("rmdir(parent={}, name={:?})", parent, name);
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai
        let mut parent_inode = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        if !parent_inode.is_directory() {
            reply.error(ENOTDIR);
            return;
            }
        
        // Buscar e verificar o diretório a ser removido
        if let Some(entries) = &parent_inode.directory_entries {
            if let Some(&child_uuid) = entries.get(name_str) {
                let child_ino = self.get_or_alloc_ino(child_uuid);
                
                if let Some(child_inode) = self.load_inode(child_ino) {
                    if !child_inode.is_directory() {
                        reply.error(ENOTDIR);
                        return;
                    }
                    
                    // Verificar se diretório está vazio
                    if let Some(child_entries) = &child_inode.directory_entries {
                        if !child_entries.is_empty() {
                            reply.error(ENOTEMPTY);
                            return;
                        }
                    }
                }
            } else {
                reply.error(ENOENT);
                return;
            }
        }
        
        // Remover entrada do diretório pai
        if let Some(entries) = &mut parent_inode.directory_entries {
            entries.remove(name_str);
            parent_inode.nlink -= 1;
            parent_inode.touch_modified();
            self.save_inode(parent, parent_inode);
            reply.ok();
            return;
        }
        
        reply.error(ENOENT);
    }
    
    /// Renomeia/move um arquivo ou diretório
    fn rename(
        &mut self,
        _req: &Request,
        parent: u64,
        name: &OsStr,
        newparent: u64,
        newname: &OsStr,
        _flags: u32,
        reply: fuser::ReplyEmpty,
    ) {
        debug!(
            "rename(parent={}, name={:?}, newparent={}, newname={:?})",
            parent, name, newparent, newname
        );
        
        let name_str = match name.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        let newname_str = match newname.to_str() {
            Some(s) => s,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Carregar inode do pai antigo
        let mut old_parent = match self.load_inode(parent) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Obter UUID do arquivo a ser movido
        let file_uuid = match &old_parent.directory_entries {
            Some(entries) => match entries.get(name_str) {
                Some(&uuid) => uuid,
                None => {
                    reply.error(ENOENT);
                    return;
                }
            },
            None => {
                reply.error(ENOTDIR);
                return;
            }
        };
        
        // Se os pais são diferentes, carregar o novo pai
        let mut new_parent = if parent != newparent {
            match self.load_inode(newparent) {
                Some(inode) => inode,
                None => {
                    reply.error(ENOENT);
                    return;
                }
            }
        } else {
            old_parent.clone()
        };
        
        // Remover do pai antigo
        if let Some(entries) = &mut old_parent.directory_entries {
            entries.remove(name_str);
            old_parent.touch_modified();
        }
        
        // Adicionar ao novo pai
        if let Some(entries) = &mut new_parent.directory_entries {
            entries.insert(newname_str.to_string(), file_uuid);
            new_parent.touch_modified();
        }
        
        // Salvar inodes modificados
        self.save_inode(parent, old_parent);
        if parent != newparent {
            self.save_inode(newparent, new_parent);
        }
        
        reply.ok();
    }
    
    /// Retorna estatísticas do filesystem
    fn statfs(&mut self, _req: &Request, _ino: u64, reply: ReplyStatfs) {
        debug!("statfs()");
        
        // TODO: Obter estatísticas reais do TaoFS
        let block_size = 4096u32;
        let total_blocks = 1_000_000u64; // 4GB
        let free_blocks = 500_000u64;
        
        reply.statfs(
            total_blocks,   // Total de blocos
            free_blocks,    // Blocos livres
            free_blocks,    // Blocos livres para não-root
            1000,           // Total de inodes
            500,            // Inodes livres
            block_size,     // Tamanho do bloco
            255,            // Tamanho máximo do nome
            block_size,     // Tamanho do fragmento
        );
    }
    
    /// Abre um arquivo
    fn open(&mut self, _req: &Request, ino: u64, flags: i32, reply: ReplyOpen) {
        debug!("open(ino={}, flags={})", ino, flags);
        
        match self.load_inode(ino) {
            Some(_inode) => {
                // TODO: Implementar file handles reais
                reply.opened(0, flags as u32);
            }
            None => reply.error(ENOENT),
        }
    }
    
    /// Sincroniza dados do arquivo
    fn fsync(&mut self, _req: &Request, ino: u64, _fh: u64, _datasync: bool, reply: fuser::ReplyEmpty) {
        debug!("fsync(ino={})", ino);
        
        // TODO: Implementar sincronização real
        reply.ok();
    }
    
    /// Define atributos de um arquivo
    fn setattr(
        &mut self,
        _req: &Request,
        ino: u64,
        mode: Option<u32>,
        uid: Option<u32>,
        gid: Option<u32>,
        size: Option<u64>,
        _atime: Option<TimeOrNow>,
        _mtime: Option<TimeOrNow>,
        _ctime: Option<SystemTime>,
        _fh: Option<u64>,
        _crtime: Option<SystemTime>,
        _chgtime: Option<SystemTime>,
        _bkuptime: Option<SystemTime>,
        _flags: Option<u32>,
        reply: ReplyAttr,
    ) {
        debug!("setattr(ino={}, mode={:?}, uid={:?}, gid={:?}, size={:?})", ino, mode, uid, gid, size);
        
        let mut inode = match self.load_inode(ino) {
            Some(inode) => inode,
            None => {
                reply.error(ENOENT);
                return;
            }
        };
        
        // Atualizar atributos
        if let Some(mode) = mode {
            inode.permissions.mode = mode as u16;
        }
        if let Some(uid) = uid {
            inode.permissions.uid = uid;
        }
        if let Some(gid) = gid {
            inode.permissions.gid = gid;
        }
        if let Some(size) = size {
            inode.size = size;
        }
        
        inode.touch_modified();
        self.save_inode(ino, inode.clone());
        
        let attr = inode_to_file_attr(&inode, ino);
        reply.attr(&Duration::from_secs(1), &attr);
    }
}

/// Monta o TaoFS em um ponto de montagem
pub fn mount_taofs<P: AsRef<Path>>(
    fs: TaoFs,
    root_uuid: Uuid,
    mountpoint: P,
    root_inode: Inode,
) -> anyhow::Result<()> {
    let options = vec![
        MountOption::RW,
        MountOption::FSName("taofs".to_string()),
    ];
    
    let mut fuse_fs = TaoFsFuse::new(fs, root_uuid);
    
    // Adicionar inode raiz ao cache
    fuse_fs.save_inode(1, root_inode);
    
    fuse_fs.mount(mountpoint, &options)
        .map_err(|e| anyhow::anyhow!("Erro ao montar FUSE: {}", e))
}
