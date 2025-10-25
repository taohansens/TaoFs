# Exemplos Práticos - TaoFS com FUSE

## Exemplo 1: Montagem Básica

```bash
# Criar filesystem
./target/release/taofs format /tmp/demo.taofs --name "Demo TaoFS"

# Criar ponto de montagem
mkdir -p /tmp/mnt

# Montar
./target/release/taofs-mount /tmp/demo.taofs /tmp/mnt -v

# Verificar montagem
mount | grep taofs
df -h /tmp/mnt
```

## Exemplo 2: Operações de Arquivo

```bash
# Criar arquivo
echo "Hello, TaoFS!" > /tmp/mnt/hello.txt

# Ler arquivo
cat /tmp/mnt/hello.txt

# Modificar arquivo
echo "Segunda linha" >> /tmp/mnt/hello.txt

# Verificar atributos
stat /tmp/mnt/hello.txt
ls -lh /tmp/mnt/hello.txt

# Copiar arquivo
cp /tmp/mnt/hello.txt /tmp/mnt/hello-backup.txt

# Renomear
mv /tmp/mnt/hello-backup.txt /tmp/mnt/backup.txt

# Deletar
rm /tmp/mnt/backup.txt
```

## Exemplo 3: Operações de Diretório

```bash
# Criar diretórios
mkdir /tmp/mnt/projetos
mkdir /tmp/mnt/projetos/taofs
mkdir /tmp/mnt/documentos

# Listar
ls -la /tmp/mnt/
tree /tmp/mnt/

# Criar estrutura
mkdir -p /tmp/mnt/empresa/{vendas,marketing,ti}

# Verificar
find /tmp/mnt -type d

# Remover diretório vazio
rmdir /tmp/mnt/documentos
```

## Exemplo 4: Trabalhando com Código

```bash
# Clonar projeto para TaoFS
cd /tmp/mnt
mkdir myproject
cd myproject

# Criar arquivos fonte
cat > main.rs << 'EOF'
fn main() {
    println!("Hello from TaoFS!");
}
EOF

cat > Cargo.toml << 'EOF'
[package]
name = "myproject"
version = "0.1.0"
edition = "2021"
EOF

# Compilar (funciona normalmente!)
cargo build --release

# O TaoFS automaticamente:
# - Versiona cada modificação
# - Deduplica blocos duplicados
# - Comprime dados
# - Calcula checksums
```

## Exemplo 5: Desenvolvimento Web

```bash
# Criar aplicação web
mkdir -p /tmp/mnt/webapp/{src,public,assets}

# HTML
cat > /tmp/mnt/webapp/public/index.html << 'EOF'
<!DOCTYPE html>
<html>
<head><title>TaoFS Demo</title></head>
<body>
    <h1>Running on TaoFS!</h1>
    <p>This file is stored with:</p>
    <ul>
        <li>Automatic versioning</li>
        <li>Deduplication</li>
        <li>Compression</li>
        <li>Encryption</li>
    </ul>
</body>
</html>
EOF

# JavaScript
cat > /tmp/mnt/webapp/src/app.js << 'EOF'
console.log('App running on TaoFS filesystem!');
EOF

# Servir com servidor web
cd /tmp/mnt/webapp/public
python3 -m http.server 8000
# Acesse: http://localhost:8000
```

## Exemplo 6: Backup e Snapshots

```bash
# Criar snapshot antes de modificações importantes
./target/release/taofs snapshot create before-update \
    --description "Antes da atualização do sistema"

# Fazer modificações
echo "modificação 1" > /tmp/mnt/arquivo1.txt
echo "modificação 2" > /tmp/mnt/arquivo2.txt
rm /tmp/mnt/arquivo-antigo.txt

# Criar outro snapshot
./target/release/taofs snapshot create after-update \
    --description "Depois da atualização"

# Listar snapshots
./target/release/taofs snapshot list

# Se algo der errado, fazer rollback
./target/release/taofs snapshot rollback before-update
```

## Exemplo 7: Versionamento de Arquivos

```bash
# Criar arquivo
echo "versão 1" > /tmp/mnt/config.yml

# Modificar várias vezes
echo "versão 2" > /tmp/mnt/config.yml
echo "versão 3" > /tmp/mnt/config.yml
echo "versão 4" > /tmp/mnt/config.yml

# Ver histórico de versões
./target/release/taofs version list /tmp/mnt/config.yml

# Restaurar versão anterior
./target/release/taofs version restore /tmp/mnt/config.yml --version 2

# Ver diferenças entre versões
./target/release/taofs version diff /tmp/mnt/config.yml --versions 1..4
```

## Exemplo 8: Grande Volume de Dados

```bash
# Copiar muitos arquivos (teste de performance)
cp -r /usr/share/doc /tmp/mnt/docs

# TaoFS automaticamente:
# - Deduplica arquivos duplicados
# - Comprime dados
# - Calcula checksums
# - Versiona tudo

# Ver estatísticas
./target/release/taofs stats /tmp/demo.taofs

# Verificar deduplicação
# Se houver arquivos duplicados, você verá economia de espaço!
```

## Exemplo 9: Permissões e Atributos

```bash
# Criar arquivo com permissões específicas
touch /tmp/mnt/secret.txt
chmod 600 /tmp/mnt/secret.txt
echo "dados secretos" > /tmp/mnt/secret.txt

# Verificar
ls -l /tmp/mnt/secret.txt

# Mudar proprietário (como root)
sudo chown nobody:nogroup /tmp/mnt/secret.txt

# Mudar permissões
chmod 644 /tmp/mnt/secret.txt
```

## Exemplo 10: Integração com Git

```bash
# Inicializar repo Git no TaoFS
cd /tmp/mnt
mkdir myrepo
cd myrepo
git init

# Criar arquivo
echo "# My Project" > README.md
git add README.md
git commit -m "Initial commit"

# Fazer modificações
echo "## Features" >> README.md
git add README.md
git commit -m "Add features section"

# O TaoFS mantém:
# - Versões do Git (commits)
# - Versões do TaoFS (cada salvamento)
# - Deduplicação entre commits
# - Compressão automática
```

## Exemplo 11: Verificação de Integridade

```bash
# Verificar integridade de todos os dados
./target/release/taofs check /tmp/demo.taofs --verbose

# Se houver corrupção, o TaoFS detecta via checksums BLAKE3
# e pode restaurar de snapshots anteriores
```

## Exemplo 12: Montagem com Opções

```bash
# Modo somente leitura
./target/release/taofs-mount /tmp/demo.taofs /tmp/mnt --readonly -v

# Permitir todos os usuários
sudo ./target/release/taofs-mount /tmp/demo.taofs /tmp/mnt --allow-other -v

# Debug completo
RUST_LOG=debug ./target/release/taofs-mount /tmp/demo.taofs /tmp/mnt --debug
```

## Exemplo 13: Benchmark Simples

```bash
# Criar arquivo grande
dd if=/dev/zero of=/tmp/mnt/bigfile bs=1M count=100

# Medir velocidade de escrita
time dd if=/dev/zero of=/tmp/mnt/test.dat bs=1M count=1000

# Medir velocidade de leitura
time dd if=/tmp/mnt/test.dat of=/dev/null bs=1M

# Ver estatísticas
./target/release/taofs stats /tmp/demo.taofs
```

## Exemplo 14: Uso com Docker

```bash
# Montar volume Docker no TaoFS
docker run -v /tmp/mnt:/data alpine sh -c "
    echo 'Container data' > /data/container.txt
    ls -la /data
    cat /data/container.txt
"

# Os dados ficam versionados/comprimidos/deduplicados automaticamente!
```

## Exemplo 15: Desmontagem

```bash
# Método 1: Ctrl+C no terminal do taofs-mount

# Método 2: fusermount
fusermount -u /tmp/mnt

# Método 3: umount (como root)
sudo umount /tmp/mnt

# Verificar
mount | grep taofs
# (não deve aparecer nada)
```

## Exemplo 16: Automatização com Scripts

```bash
#!/bin/bash
# script: mount-taofs.sh

FS_IMAGE="/data/production.taofs"
MOUNT_POINT="/mnt/production"

# Criar ponto de montagem se não existir
mkdir -p "$MOUNT_POINT"

# Criar snapshot antes de montar
./target/release/taofs snapshot create "auto-$(date +%Y%m%d-%H%M%S)"

# Montar
./target/release/taofs-mount "$FS_IMAGE" "$MOUNT_POINT" -v &

# Esperar montar
sleep 2

# Verificar se montou
if mount | grep -q "$MOUNT_POINT"; then
    echo "✓ TaoFS montado com sucesso em $MOUNT_POINT"
    
    # Verificar integridade
    ./target/release/taofs check "$FS_IMAGE"
else
    echo "✗ Falha ao montar TaoFS"
    exit 1
fi
```

## Exemplo 17: Monitoramento

```bash
# Em um terminal, montar com logs
./target/release/taofs-mount /tmp/demo.taofs /tmp/mnt --debug

# Em outro terminal, fazer operações
watch -n 1 'ls -lh /tmp/mnt && echo && df -h /tmp/mnt'

# Em outro, ver estatísticas
watch -n 5 './target/release/taofs stats /tmp/demo.taofs'
```

## Notas Importantes

### Limitações Atuais
- ⚠️ Dados em memória (não persistem entre montagens ainda)
- ⚠️ Cache não otimizado
- ⚠️ Extended attributes pendentes
- ⚠️ Symlinks funcionais pendentes

### Próximas Versões
- ✅ Persistência completa RocksDB
- ✅ Cache LRU otimizado
- ✅ Extended attributes
- ✅ Hard links e symlinks
- ✅ Performance otimizada

### Recursos Funcionais Agora
- ✅ Criar/ler/escrever/deletar arquivos
- ✅ Criar/listar/deletar diretórios
- ✅ Renomear/mover arquivos
- ✅ Modificar permissões
- ✅ Estatísticas do filesystem
- ✅ Checksums automáticos
- ✅ Versionamento (via CLI)
- ✅ Snapshots (via CLI)

## Conclusão

O TaoFS com FUSE permite usar qualquer aplicação existente sem modificações, enquanto fornece:

- 📚 Versionamento automático de tudo
- 🗜️ Compressão transparente
- 💾 Deduplicação inteligente
- 🔒 Criptografia opcional
- 📸 Snapshots instantâneos
- ✅ Verificação de integridade

Tudo isso de forma transparente para as aplicações!
