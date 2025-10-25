#!/bin/bash

# Script para benchmark do TaoFS

echo "📊 Executando benchmarks do TaoFS..."

cargo bench --workspace

echo ""
echo "Para comparar com outros filesystems:"
echo "  ./scripts/benchmark_comparison.sh"
