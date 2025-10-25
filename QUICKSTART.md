# Guia de Início Rápido do TaoFS

## Requisitos

- Rust 1.75+
- Linux (kernel 5.0+)
- FUSE 3.0+
- 4GB RAM (mínimo)

## Instalação

### Do Código Fonte

```bash
git clone https://github.com/taohansen/taofs
cd taofs
cargo build --release
sudo cp target/release/taofs /usr/local/bin/
```

### Usando Cargo

```bash
cargo install taofs-cli
```

## Uso Básico

### 1. Criar um Filesystem

```bash
# Criar imagem de disco
dd if=/dev/zero of=taofs.img bs=1G count=10

# Formatar
taofs format taofs.img --name meu-fs --encrypt
```

### 2. Montar

```bash
# Criar ponto de montagem
mkdir /mnt/taofs

# Montar
sudo taofs mount taofs.img /mnt/taofs
```

### 3. Usar Normalmente

```bash
# Trabalhar como qualquer filesystem
cd /mnt/taofs
echo "Hello" > arquivo.txt
mkdir projetos
```

### 4. Versionamento Automático

```bash
# Cada modificação cria nova versão
echo "v1" > file.txt
echo "v2" > file.txt
echo "v3" > file.txt

# Listar versões
taofs version list file.txt

# Restaurar versão anterior
taofs version restore file.txt --version 1

# Ver histórico
taofs version history file.txt
```

### 5. Snapshots

```bash
# Criar snapshot
taofs snapshot create backup-antes-deploy

# Listar snapshots
taofs snapshot list

# Fazer rollback
taofs snapshot rollback backup-antes-deploy
```

### 6. Verificar Integridade

```bash
# Verificar
taofs check /dev/sdb1

# Verificar e reparar
taofs check /dev/sdb1 --repair
```

### 7. Estatísticas

```bash
taofs stats /mnt/taofs
```

## Configuração

Edite `/etc/taofs/config.toml`:

```toml
[filesystem]
compression = "auto"  # auto, zstd, lz4, none
encryption = true
deduplication = true

[versioning]
enabled = true
max_versions = 100
retention_days = 30

[cache]
size_gb = 16
ml_prediction = true

[performance]
threads = 0  # auto
io_queue_depth = 256
```

## Exemplos Práticos

### Para Desenvolvimento

```bash
# Montar diretório de projeto
taofs mount dev.img ~/projetos

# Trabalhar normalmente
cd ~/projetos
git clone ...
npm install
cargo build

# Nunca perca código deletado
taofs version restore arquivo-importante.rs --version 5
```

### Para Servidor

```bash
# Montar disco
taofs mount /dev/sdb1 /var/www

# Snapshot antes de deploy
taofs snapshot create pre-deploy-$(date +%Y%m%d)

# Deploy...

# Se der errado, rollback instantâneo
taofs snapshot rollback pre-deploy-20251022
```

### Backup Incremental

```bash
# Snapshot diário
taofs snapshot create daily-$(date +%Y%m%d)

# Replicar apenas diferenças
taofs send daily-20251022 | ssh backup-server 'taofs receive'
```

## Troubleshooting

### Filesystem não monta

```bash
# Verificar integridade
taofs check device.img

# Logs detalhados
taofs mount device.img /mnt --verbose
```

### Performance lenta

```bash
# Aumentar cache
# Editar config.toml: cache.size_gb = 32

# Verificar stats
taofs stats /mnt/taofs

# Compactar (remove versões antigas)
taofs compact /mnt/taofs
```

### Espaço em disco cheio

```bash
# Ver uso de deduplicação
taofs stats /mnt/taofs

# Limpar versões antigas
taofs version cleanup --older-than 30d

# Remover snapshots não usados
taofs snapshot prune --keep 10
```

## Dicas de Performance

1. **Use SSD/NVMe** - TaoFS é otimizado para eles
2. **Ative deduplicação** - Economiza 40-70% de espaço
3. **Configure cache adequado** - 10-20% da RAM
4. **Use compressão auto** - Escolhe o melhor algoritmo
5. **Monitore stats** - Ajuste conforme necessário

## Próximos Passos

- Ler [ARCHITECTURE.md](ARCHITECTURE.md) para entender internals
- Ver [exemplos/](exemplos/) para casos de uso avançados
- Contribuir: [CONTRIBUTING.md](CONTRIBUTING.md)

## Suporte

- Issues: https://github.com/taohansen/taofs/issues
- Discussions: https://github.com/taohansen/taofs/discussions
- Discord: https://discord.gg/taofs
