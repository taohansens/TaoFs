# TaoFS FUSE - Interface de Montagem

## Visão Geral

A interface FUSE do TaoFS permite montar o filesystem como um diretório normal do sistema operacional, possibilitando o uso de qualquer aplicação que trabalhe com arquivos.

## Instalação

O binário `taofs-mount` é compilado automaticamente junto com o TaoFS:

```bash
cargo build --release
```

Os binários estarão disponíveis em `target/release/`:
- `taofs` - CLI principal para gerenciamento
- `taofs-mount` - Utilitário de montagem FUSE

## Uso Básico

### Montar um filesystem TaoFS

```bash
# Criar um filesystem primeiro
./target/release/taofs format /tmp/meu-taofs.img --name "Meu TaoFS"

# Criar ponto de montagem
mkdir -p /tmp/taofs-mount

# Montar o filesystem
./target/release/taofs-mount /tmp/meu-taofs.img /tmp/taofs-mount -v
```

### Opções Disponíveis

- `-v, --verbose` - Modo verbose (mostra logs detalhados)
- `-d, --debug` - Modo debug (mostra todos os logs FUSE)
- `--allow-other` - Permite acesso de outros usuários
- `--readonly` - Monta em modo somente leitura

### Exemplos de Uso

#### Montagem Básica

```bash
taofs-mount /data/myfs.taofs /mnt/taofs
```

#### Montagem com Logs Detalhados

```bash
taofs-mount /data/myfs.taofs /mnt/taofs --verbose
```

#### Montagem para Todos os Usuários

```bash
sudo taofs-mount /data/myfs.taofs /mnt/taofs --allow-other
```

#### Montagem Somente Leitura

```bash
taofs-mount /data/myfs.taofs /mnt/taofs --readonly
```

## Operações Suportadas

### Operações de Arquivo

✅ **Implementado:**
- `open()` - Abrir arquivo
- `read()` - Ler dados de arquivo
- `write()` - Escrever dados em arquivo
- `create()` - Criar novo arquivo
- `unlink()` - Remover arquivo
- `rename()` - Renomear/mover arquivo
- `getattr()` - Obter atributos (tamanho, permissões, etc.)
- `setattr()` - Modificar atributos
- `fsync()` - Sincronizar dados no disco

### Operações de Diretório

✅ **Implementado:**
- `mkdir()` - Criar diretório
- `rmdir()` - Remover diretório vazio
- `readdir()` - Listar conteúdo de diretório
- `lookup()` - Buscar arquivo/diretório por nome

### Operações de Sistema

✅ **Implementado:**
- `statfs()` - Estatísticas do filesystem (espaço usado/livre)

🔄 **Em Desenvolvimento:**
- Extended attributes (xattrs)
- Hard links
- Symbolic links
- Locks de arquivo
- Direct I/O

## Arquitetura da Interface FUSE

### Estrutura Principal

```rust
pub struct TaoFsFuse {
    fs: Arc<RwLock<TaoFs>>,           // Sistema de arquivos TaoFS
    uuid_to_ino: HashMap<Uuid, u64>,  // Mapeamento UUID -> inode number
    ino_to_uuid: HashMap<u64, Uuid>,  // Mapeamento inverso
    inode_cache: HashMap<u64, Inode>, // Cache de inodes
    next_ino: u64,                    // Próximo inode number
    root_uuid: Uuid,                  // UUID do inode raiz
}
```

### Fluxo de Operações

1. **Lookup de Arquivo:**
   - Aplicação solicita arquivo pelo nome
   - FUSE chama `lookup()` com parent inode + nome
   - TaoFsFuse busca no diretório pai
   - Retorna atributos do arquivo encontrado

2. **Leitura de Dados:**
   - Aplicação abre arquivo com `open()`
   - FUSE chama `read()` com offset e tamanho
   - TaoFsFuse lê blocos necessários via BlockManager
   - Dados são descomprimidos/descriptografados se necessário
   - Retorna dados para a aplicação

3. **Escrita de Dados:**
   - Aplicação escreve dados com `write()`
   - TaoFsFuse comprime/criptografa dados
   - BlockManager aloca novos blocos
   - DedupEngine verifica duplicatas
   - Inode é atualizado com novos blocos

### Cache de Inodes

O TaoFsFuse mantém um cache de inodes em memória para melhorar performance:

```rust
// Cache direto em memória
inode_cache: Arc<RwLock<HashMap<u64, Inode>>>

// Carregamento lazy: apenas quando necessário
fn load_inode(&self, ino: u64) -> Option<Inode> {
    // 1. Verificar cache
    if let Some(inode) = self.inode_cache.read().get(&ino) {
        return Some(inode.clone());
    }
    
    // 2. Carregar do disco se não estiver em cache
    let uuid = self.get_uuid(ino)?;
    // Carregar do RocksDB...
}
```

## Recursos Avançados

### Versionamento Automático

Ao montar com versionamento habilitado, o TaoFS automaticamente:
- Cria versão ao modificar arquivo
- Mantém histórico configurável
- Permite restauração via CLI

### Deduplicação Inline

Dados duplicados são detectados automaticamente durante escrita:
- Hash BLAKE3 calculado para cada bloco
- Blocos idênticos compartilham espaço
- Economia de espaço transparente

### Compressão Adaptativa

Algoritmo de compressão escolhido automaticamente:
- Zstd para dados gerais (melhor razão)
- LZ4 para dados que precisam de velocidade
- Brotli para máxima compressão
- Nenhuma para dados incompressíveis

### Criptografia Transparente

Se habilitada, todos os dados são criptografados:
- ChaCha20-Poly1305 (AEAD)
- Key derivation com Argon2
- Criptografia/descriptografia automática

## Debugging

### Habilitar Logs FUSE

```bash
# Logs básicos
RUST_LOG=debug taofs-mount /data/fs /mnt --debug

# Logs específicos do FUSE
RUST_LOG=taofs_fuse=trace taofs-mount /data/fs /mnt --debug

# Logs de todas as operações
RUST_LOG=trace taofs-mount /data/fs /mnt --debug
```

### Verificar Operações

```bash
# Em outro terminal, enquanto montado:
# Operações de arquivo
echo "test" > /mnt/taofs/test.txt
cat /mnt/taofs/test.txt
ls -la /mnt/taofs/

# Criar diretórios
mkdir /mnt/taofs/subdir
touch /mnt/taofs/subdir/file.txt

# Ver estatísticas
df -h /mnt/taofs
stat /mnt/taofs/test.txt
```

## Limitações Atuais

### Persistência
⚠️ Versão atual armazena inodes apenas em memória. Implementação de persistência em RocksDB em andamento.

### Performance
⚠️ Cache de blocos em desenvolvimento. Performance de I/O será otimizada.

### Features Pendentes
- [ ] Persistência completa em RocksDB
- [ ] Cache de blocos otimizado
- [ ] Extended attributes (xattrs)
- [ ] Hard links
- [ ] Symbolic links funcionais
- [ ] File locks
- [ ] Direct I/O
- [ ] mmap support

## Desmontagem

Para desmontar o filesystem:

```bash
# Método 1: Ctrl+C no terminal do taofs-mount

# Método 2: fusermount
fusermount -u /mnt/taofs

# Método 3: umount (como root)
sudo umount /mnt/taofs
```

## Troubleshooting

### "Transport endpoint is not connected"

```bash
# Filesystem montado mas não responde
fusermount -u /mnt/taofs
# Montar novamente
taofs-mount /data/fs /mnt/taofs
```

### "Permission denied" ao montar

```bash
# Adicionar usuário ao grupo fuse
sudo usermod -a -G fuse $USER
# Fazer logout/login para aplicar

# Ou executar com sudo
sudo taofs-mount /data/fs /mnt/taofs --allow-other
```

### Performance lenta

```bash
# Aumentar cache (em desenvolvimento)
# Usar SSD para armazenamento
# Desabilitar compressão/crypto se não necessário
```

## Integração com Sistema

### Montagem Automática (fstab)

Adicionar ao `/etc/fstab`:

```fstab
/data/myfs.taofs  /mnt/taofs  fuse.taofs-mount  defaults,allow_other  0  0
```

### Systemd Service

Criar `/etc/systemd/system/taofs-mount.service`:

```ini
[Unit]
Description=TaoFS FUSE Mount
After=network.target

[Service]
Type=simple
ExecStart=/usr/local/bin/taofs-mount /data/myfs.taofs /mnt/taofs -v
Restart=on-failure

[Install]
WantedBy=multi-user.target
```

Habilitar:

```bash
sudo systemctl enable taofs-mount
sudo systemctl start taofs-mount
```

## Próximos Passos

1. **Implementar persistência**: Salvar/carregar inodes do RocksDB
2. **Otimizar cache**: Implementar LRU cache para blocos
3. **Extended attributes**: Suporte completo a xattrs
4. **Links**: Implementar hard links e symbolic links
5. **Performance**: Benchmarks e otimizações
6. **Testes**: Suite completa de testes de integração

## Referências

- [FUSE Documentation](https://www.kernel.org/doc/html/latest/filesystems/fuse.html)
- [fuser Crate](https://docs.rs/fuser/)
- [TaoFS Architecture](ARCHITECTURE.md)
- [TaoFS CLI Reference](COMMANDS.md)
