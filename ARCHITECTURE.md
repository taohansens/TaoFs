# Arquitetura do TaoFS

## Visão Geral

TaoFS é um sistema de arquivos moderno implementado em Rust, com foco em performance, segurança e recursos avançados para desenvolvedores.

## Camadas da Arquitetura

### 1. Interface do Usuário
- **FUSE Interface**: Permite montar como filesystem normal
- **CLI**: Ferramentas de gerenciamento
- **API**: Biblioteca para integração

### 2. Camada de Aplicação
- **Version Manager**: Versionamento granular automático
- **Snapshot Manager**: Snapshots instantâneos
- **Dedup Engine**: Deduplicação inline
- **Crypto Engine**: Criptografia end-to-end
- **Compression Engine**: Compressão adaptativa
- **Cache Manager**: Cache inteligente

### 3. Camada de Metadados
- **Inode Manager**: Gerenciamento de inodes
- **B+Tree**: Índices eficientes
- **Namespace**: Hierarquia de diretórios
- **Extended Attributes**: xattrs

### 4. Camada de Dados
- **Block Manager**: Alocação e gerenciamento de blocos
- **Extent Allocator**: Alocação extent-based
- **Copy-on-Write**: COW para eficiência
- **Transaction Manager**: ACID

### 5. Camada de Armazenamento
- **Storage Backend**: Interface com dispositivos
- **I/O Scheduler**: Otimizado para SSDs
- **Direct I/O**: Acesso direto quando apropriado

## Estruturas de Dados Principais

### Inode
```rust
struct Inode {
    id: Uuid,
    type: InodeType,
    permissions: Permissions,
    size: u64,
    data_blocks: Vec<BlockExtent>,
    checksum: [u8; 32],
    version_chain_head: Option<Uuid>,
    // ...
}
```

### Block Extent
```rust
struct BlockExtent {
    logical_offset: u64,
    physical_block: u64,
    block_count: u32,
    content_hash: [u8; 32],
}
```

### File Version
```rust
struct FileVersion {
    id: Uuid,
    version_number: u64,
    created_at: DateTime<Utc>,
    delta: Option<Vec<DeltaOperation>>,
    data_blocks: Option<Vec<u64>>,
    // ...
}
```

## Fluxo de Operações

### Escrita de Arquivo

1. **Aplicação** escreve dados via FUSE
2. **FUSE Layer** recebe write request
3. **Version Manager** cria nova versão
4. **Compression** comprime dados (se benéfico)
5. **Crypto** criptografa (se habilitado)
6. **Dedup** verifica se bloco já existe
7. **Block Manager** aloca blocos necessários
8. **Storage** persiste no disco
9. **Transaction** commit atômico
10. **Metadata** atualiza inode

### Leitura de Arquivo

1. **Aplicação** lê via FUSE
2. **Cache** verifica se está em memória
3. **Inode** localiza blocos de dados
4. **Block Manager** lê blocos
5. **Crypto** descriptografa
6. **Compression** descomprime
7. **Cache** armazena para futuro
8. **FUSE** retorna dados

### Criação de Snapshot

1. **CLI** solicita snapshot
2. **Snapshot Manager** captura estado atual
3. **Inode versions** registra versões atuais
4. **Metadata** salva snapshot atomicamente
5. **COW** garante imutabilidade

## Otimizações de Performance

### SSD/NVMe
- Alocação alinhada
- TRIM/DISCARD support
- Parallel I/O
- Reduce write amplification

### Cache
- LRU/ARC para blocos
- Metadata cache separado
- Predição ML de acesso
- Read-ahead inteligente

### Deduplicação
- Hash inline
- Chunk-level dedup
- Background dedup opcional
- Reference counting

### Compressão
- Detecção automática
- Algoritmo adaptativo
- Compress-on-write
- Decompress-on-read

## Garantias de Segurança

### Integridade
- BLAKE3 checksums
- Verificação contínua
- Scrubbing automático
- Self-healing (futuro)

### Criptografia
- ChaCha20-Poly1305
- Chaves por arquivo
- Argon2 key derivation
- Zero-knowledge architecture

### Atomicidade
- Copy-on-Write
- Journaling
- Transaction log
- Crash recovery

## Comparação com Outros FS

| Feature | ext4 | btrfs | ZFS | TaoFS |
|---------|------|-------|-----|-------|
| Versionamento | ❌ | ❌ | ❌ | ✅ |
| Dedup inline | ❌ | ❌ | ✅ | ✅ |
| Crypto nativa | ❌ | ❌ | ✅ | ✅ |
| Snapshots | ❌ | ✅ | ✅ | ✅ |
| Compressão | ❌ | ✅ | ✅ | ✅ |
| Copy-on-Write | ❌ | ✅ | ✅ | ✅ |
| Checksums | ❌ | ✅ | ✅ | ✅ |
| SSD Optimize | ⚠️ | ⚠️ | ⚠️ | ✅ |

## Próximos Passos

Ver [ROADMAP.md](ROADMAP.md) para planos futuros.
