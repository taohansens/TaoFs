#!/bin/bash

# Script para compilar e testar o TaoFS

set -e

echo "🦀 Compilando TaoFS..."
cargo build --release

echo ""
echo "🧪 Rodando testes..."
cargo test --workspace

echo ""
echo "📋 Verificando com Clippy..."
cargo clippy --workspace -- -D warnings

echo ""
echo "✨ Formatando código..."
cargo fmt --all

echo ""
echo "✅ Build completo!"
