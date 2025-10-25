# Instalação de Dependências para TaoFS

## Debian/Ubuntu

```bash
# Dependências do sistema
sudo apt update
sudo apt install -y \
    build-essential \
    clang \
    libclang-dev \
    llvm-dev \
    pkg-config \
    libssl-dev \
    libfuse3-dev \
    fuse3

# Instalar Rust (se não tiver)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Compilar TaoFS
cd /home/taohansen/Projetos/TaoFs
cargo build --release
```

## Fedora/RHEL

```bash
sudo dnf install -y \
    gcc \
    clang \
    clang-devel \
    llvm-devel \
    openssl-devel \
    fuse3-devel \
    fuse3

cargo build --release
```

## Arch Linux

```bash
sudo pacman -S base-devel clang llvm openssl fuse3

cargo build --release
```

## macOS

```bash
brew install llvm fuse-t

export LIBCLANG_PATH="/opt/homebrew/opt/llvm/lib"

cargo build --release
```

## Depois da Instalação

```bash
# Instalar CLI globalmente
cargo install --path taofs-cli

# Ou copiar binário
sudo cp target/release/taofs /usr/local/bin/

# Verificar instalação
taofs --version
```

## Troubleshooting

### libclang não encontrado

```bash
# Ubuntu/Debian
sudo apt install libclang-dev

# Fedora
sudo dnf install clang-devel

# Ou definir LIBCLANG_PATH
export LIBCLANG_PATH=/usr/lib/llvm-14/lib
```

### FUSE não disponível

```bash
# Ubuntu/Debian
sudo apt install fuse3 libfuse3-dev

# Adicionar usuário ao grupo fuse
sudo usermod -a -G fuse $USER
```

### Permissões negadas ao montar

```bash
# Dar permissão SUID ao binário (use com cuidado!)
sudo chmod u+s target/release/taofs

# Ou usar via sudo
sudo taofs mount ...
```
