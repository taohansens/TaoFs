#!/bin/bash

# Exemplo de uso do TaoFS

set -e

echo "🚀 Demonstração do TaoFS"
echo ""

# Criar imagem de disco
echo "1️⃣ Criando imagem de disco..."
dd if=/dev/zero of=/tmp/taofs-demo.img bs=1M count=1024 2>/dev/null
echo "   ✓ Imagem criada (1GB)"

# Formatar
echo ""
echo "2️⃣ Formatando com TaoFS..."
cargo run --release --bin taofs -- format /tmp/taofs-demo.img --name demo-fs
echo "   ✓ Formatação concluída"

# Montar
echo ""
echo "3️⃣ Montando filesystem..."
mkdir -p /tmp/taofs-mount
cargo run --release --bin taofs -- mount /tmp/taofs-demo.img /tmp/taofs-mount
echo "   ✓ Montado em /tmp/taofs-mount"

echo ""
echo "4️⃣ Testando operações..."
echo "   - Criando arquivo de teste..."
echo "Hello, TaoFS!" > /tmp/taofs-mount/test.txt

echo "   - Modificando arquivo (versão 2)..."
echo "Hello, TaoFS! Version 2" > /tmp/taofs-mount/test.txt

echo "   - Modificando arquivo (versão 3)..."
echo "Hello, TaoFS! Version 3" > /tmp/taofs-mount/test.txt

echo ""
echo "5️⃣ Listando versões..."
cargo run --release --bin taofs -- version list /tmp/taofs-mount/test.txt

echo ""
echo "6️⃣ Criando snapshot..."
cargo run --release --bin taofs -- snapshot create demo-snapshot --description "Demo snapshot"

echo ""
echo "7️⃣ Mostrando estatísticas..."
cargo run --release --bin taofs -- stats /tmp/taofs-mount

echo ""
echo "8️⃣ Limpeza..."
cargo run --release --bin taofs -- unmount /tmp/taofs-mount
rm -f /tmp/taofs-demo.img
rm -rf /tmp/taofs-mount

echo ""
echo "✅ Demo concluída!"
