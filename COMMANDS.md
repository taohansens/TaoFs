# Comandos Úteis do TaoFS

## Desenvolvimento

```bash
# Build debug
cargo build

# Build release (otimizado)
cargo build --release

# Build específico
cargo build -p taofs-core
cargo build -p taofs-cli

# Limpar
cargo clean

# Verificar sem compilar
cargo check --workspace

# Atualizar dependências
cargo update
```

## Testes

```bash
# Todos os testes
cargo test --workspace

# Com output
cargo test --workspace -- --nocapture

# Teste específico
cargo test -p taofs-core test_allocate_block

# Com threads
cargo test --workspace -- --test-threads=1

# Com logs
RUST_LOG=debug cargo test
```

## Qualidade de Código

```bash
# Clippy (linter)
cargo clippy --workspace

# Clippy pedantic
cargo clippy --workspace -- -D warnings

# Format check
cargo fmt --all -- --check

# Format apply
cargo fmt --all

# Documentação
cargo doc --open --no-deps
```

## Benchmarks

```bash
# Rodar benchmarks
cargo bench --workspace

# Benchmark específico
cargo bench -p taofs-core --bench block_bench
```

## Instalação

```bash
# Instalar CLI localmente
cargo install --path taofs-cli

# Instalar no sistema
cargo build --release
sudo cp target/release/taofs /usr/local/bin/

# Desinstalar
cargo uninstall taofs-cli
```

## Uso do CLI

```bash
# Help
taofs --help
taofs format --help

# Formatar
taofs format disk.img --name fs-test --block-size 4096

# Com criptografia
taofs format disk.img --name secure-fs --encrypt

# Montar
taofs mount disk.img /mnt/taofs

# Com senha
taofs mount encrypted.img /mnt/secure --password "mypassword"

# Desmontar
taofs unmount /mnt/taofs

# Stats
taofs stats /mnt/taofs

# Verificar
taofs check disk.img
taofs check disk.img --repair
```

## Snapshots

```bash
# Criar
taofs snapshot create backup-2025
taofs snapshot create "before-deploy" --description "Snapshot antes do deploy"

# Listar
taofs snapshot list

# Deletar
taofs snapshot delete backup-2025

# Rollback
taofs snapshot rollback backup-2025
```

## Versionamento

```bash
# Listar versões
taofs version list /path/to/file.txt

# Restaurar versão
taofs version restore /path/to/file.txt --version 5

# Diff entre versões
taofs version diff /path/to/file.txt --version1 1 --version2 3

# Histórico
taofs version history /path/to/file.txt
```

## Debugging

```bash
# Com logs verbosos
taofs --verbose mount disk.img /mnt/taofs

# Com backtrace
RUST_BACKTRACE=1 taofs mount disk.img /mnt/taofs

# Com logs detalhados
RUST_LOG=debug taofs mount disk.img /mnt/taofs

# Específico de módulo
RUST_LOG=taofs_core::block=debug taofs mount disk.img /mnt/taofs
```

## Profiling

```bash
# Com flamegraph
cargo install flamegraph
cargo flamegraph --bin taofs -- stats /mnt/taofs

# Com perf
perf record -g ./target/release/taofs stats /mnt/taofs
perf report

# Com valgrind
valgrind --tool=massif ./target/release/taofs stats /mnt/taofs
```

## Git Workflow

```bash
# Inicializar repo
git init
git add .
git commit -m "Initial commit: TaoFS filesystem"

# Criar branch para feature
git checkout -b feature/fuse-implementation

# Push
git push origin main

# Tags
git tag v0.1.0
git push --tags
```

## Criação de Imagens de Teste

```bash
# Imagem pequena (1GB)
dd if=/dev/zero of=test-1g.img bs=1M count=1024

# Imagem média (10GB)
dd if=/dev/zero of=test-10g.img bs=1M count=10240

# Imagem grande (100GB)
dd if=/dev/zero of=test-100g.img bs=1M count=102400

# Sparse file (não ocupa espaço real)
truncate -s 100G sparse-100g.img
```

## FUSE Debugging

```bash
# Montar com debug FUSE
taofs mount disk.img /mnt/taofs --debug

# Logs FUSE
fusermount -u /mnt/taofs  # desmontar
RUST_LOG=fuser=debug taofs mount disk.img /mnt/taofs

# Ver montagens ativas
mount | grep taofs
df -h | grep taofs
```

## Performance Testing

```bash
# FIO (benchmark I/O)
fio --name=seq-read --rw=read --bs=1M --size=1G --directory=/mnt/taofs

# dd sequencial
dd if=/dev/zero of=/mnt/taofs/testfile bs=1M count=1024
dd if=/mnt/taofs/testfile of=/dev/null bs=1M

# IOPS aleatório
fio --name=rand-rw --rw=randrw --bs=4k --size=1G --directory=/mnt/taofs
```

## Análise de Código

```bash
# Contar linhas
find . -name "*.rs" -type f -exec wc -l {} + | tail -1

# Complexidade ciclomática
cargo install cargo-cyclomatic
cargo cyclomatic

# Dependências
cargo tree
cargo tree --duplicates

# Tamanho do binário
ls -lh target/release/taofs
strip target/release/taofs
```

## Docker

```bash
# Build imagem
docker build -t taofs:latest .

# Run container
docker run -it --privileged --device /dev/fuse taofs:latest

# Volume com TaoFS
docker run -v /mnt/taofs:/data myapp
```

## Maintenance

```bash
# Verificar integridade
taofs check /dev/sdb1

# Compactar (remover versões antigas)
taofs compact /mnt/taofs

# Estatísticas detalhadas
taofs stats /mnt/taofs --json | jq .

# Limpar cache
taofs cache clear /mnt/taofs
```

## CI/CD

```bash
# GitHub Actions localmente
act -j test

# Build em container
docker run --rm -v "$PWD":/usr/src/taofs -w /usr/src/taofs rust:latest cargo build --release
```

## Release

```bash
# Versão
cargo bump minor  # precisa cargo-edit

# Build release multi-platform
cross build --release --target x86_64-unknown-linux-gnu
cross build --release --target aarch64-unknown-linux-gnu

# Criar tarball
tar -czf taofs-v0.1.0-linux-x64.tar.gz -C target/release taofs

# Checksum
sha256sum taofs-v0.1.0-linux-x64.tar.gz > taofs-v0.1.0-linux-x64.tar.gz.sha256
```

## Troubleshooting

```bash
# Permissões FUSE
sudo usermod -a -G fuse $USER
newgrp fuse

# libclang não encontrado
export LIBCLANG_PATH=/usr/lib/llvm-14/lib

# RocksDB build error
sudo apt install libclang-dev

# Mount denied
sudo chmod u+s target/release/taofs
# ou
sudo taofs mount disk.img /mnt/taofs
```

## Scripts Úteis

```bash
# Build completo
./scripts/build.sh

# Benchmark
./scripts/benchmark.sh

# Demo
./scripts/demo.sh
```

## Monitoring

```bash
# Stats em loop
watch -n 1 'taofs stats /mnt/taofs'

# Logs em tempo real
tail -f /var/log/taofs.log

# Uso de recursos
htop -p $(pgrep taofs)
```

## Backup do Projeto

```bash
# Backup completo do código fonte
tar -czf taofs-backup-$(date +%Y%m%d).tar.gz \
  --exclude=target \
  --exclude=.git \
  /home/taohansen/Projetos/TaoFs

# Apenas código fonte
git archive --format=tar.gz --output=taofs-source.tar.gz HEAD
```

---

**Dica**: Adicione aliases no `.bashrc`:

```bash
alias taofs-build='cd ~/Projetos/TaoFs && cargo build --release'
alias taofs-test='cd ~/Projetos/TaoFs && cargo test --workspace'
alias taofs-check='cd ~/Projetos/TaoFs && cargo clippy --workspace && cargo fmt --all'
```
