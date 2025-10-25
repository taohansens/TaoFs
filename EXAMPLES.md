# Exemplos de Uso do TaoFS

## Exemplo 1: Desenvolvimento de Software

```bash
# Criar filesystem para projeto
dd if=/dev/zero of=projeto.img bs=1G count=50
taofs format projeto.img --name dev-project --encrypt

# Montar
mkdir ~/dev
taofs mount projeto.img ~/dev

# Trabalhar normalmente
cd ~/dev
git clone https://github.com/seu/projeto
cd projeto
npm install
cargo build

# Versionamento automático em ação!
# Cada arquivo salvo cria nova versão

# Oh não! Deletei arquivo importante
rm src/importante.rs

# Sem problema! Restaurar da última versão
taofs version list src/importante.rs
taofs version restore src/importante.rs --version 0

# Ver o que mudou
taofs version diff src/main.rs --versions 0..5
```

## Exemplo 2: Servidor Web

```bash
# Montar filesystem
taofs mount /dev/sdb1 /var/www

# Snapshot antes de deploy
taofs snapshot create "pre-deploy-$(date +%Y%m%d)"

# Deploy nova versão
rsync -av build/ /var/www/html/

# Teste
curl http://localhost

# Bug crítico! Rollback imediato
taofs snapshot rollback "pre-deploy-20251022"

# Site restaurado instantaneamente!
```

## Exemplo 3: Ambiente de Testes

```bash
# Criar filesystem base
taofs format base.img --name test-env

# Popular com dados de teste
cp -r test-data/* /mnt/base/

# Criar snapshot
taofs snapshot create "clean-state"

# Rodar testes que modificam dados
./run-tests.sh

# Resetar para estado limpo (instantâneo!)
taofs snapshot rollback "clean-state"

# Rodar novamente com estado limpo
./run-tests.sh
```

## Exemplo 4: Gestão de Configurações

```bash
# Montar /etc com versionamento
taofs mount /dev/sdc1 /etc

# Modificar configurações
vim /etc/nginx/nginx.conf

# Testar
systemctl reload nginx

# Erro! Ver o que mudou
taofs version diff /etc/nginx/nginx.conf --versions -2..-1

# Voltar configuração anterior
taofs version restore /etc/nginx/nginx.conf --version -2

# Ver histórico completo de mudanças
taofs version history /etc/nginx/nginx.conf
```

## Exemplo 5: Banco de Dados com Snapshots

```bash
# Montar dir de dados do PostgreSQL
taofs mount /dev/sdd1 /var/lib/postgresql

# Snapshot antes de migração
systemctl stop postgresql
taofs snapshot create "before-migration-v2.0"
systemctl start postgresql

# Rodar migração
psql < migration.sql

# Se der errado
systemctl stop postgresql
taofs snapshot rollback "before-migration-v2.0"
systemctl start postgresql

# Banco volta ao estado exato de antes!
```

## Exemplo 6: Backup Inteligente

```bash
# Primeiro backup (full)
taofs snapshot create "backup-2025-10-01"
taofs send "backup-2025-10-01" | ssh backup-server 'taofs receive'

# Backup incremental (apenas delta!)
taofs snapshot create "backup-2025-10-22"
taofs send "backup-2025-10-22" --incremental "backup-2025-10-01" \
  | ssh backup-server 'taofs receive'

# Economiza 90%+ de banda e tempo
```

## Exemplo 7: Controle de Versões de Assets

```bash
# Montar dir de assets de jogo
taofs mount assets.img /game/assets

# Trabalho de arte
cp new-texture.png /game/assets/textures/

# Designer não gostou, quer versão anterior
taofs version list /game/assets/textures/new-texture.png
taofs version restore /game/assets/textures/new-texture.png --version 3

# Ver todas as iterações
for i in {0..10}; do
  taofs version restore texture.png --version $i
  mv texture.png texture-v$i.png
done
```

## Exemplo 8: Análise Forense

```bash
# Servidor comprometido? Ver TODAS mudanças
taofs snapshot list

# Ver o que mudou em janela de tempo
taofs snapshot create "current-state"
taofs diff "before-incident" "current-state"

# Ver histórico de arquivo específico
taofs version history /etc/passwd

# Quem modificou e quando
taofs audit /var/www/index.php --since "2025-10-01 00:00"
```

## Exemplo 9: Desenvolvimento de ML/AI

```bash
# Datasets e modelos versionados automaticamente
taofs mount ml.img /ml

# Treinar modelo
python train.py --dataset /ml/data/v1

# Modelo salvo automaticamente cria versão
# /ml/models/model.pt (versão 0)

# Iterar
python train.py --dataset /ml/data/v2
# /ml/models/model.pt (versão 1)

# Comparar performance
taofs version list /ml/models/model.pt

# Voltar pro melhor modelo
taofs version restore /ml/models/model.pt --version 3
```

## Exemplo 10: CI/CD Pipeline

```bash
#!/bin/bash
# build-and-deploy.sh

set -e

# Snapshot antes do build
taofs snapshot create "pre-build-$CI_COMMIT_SHA"

# Build
npm run build

# Testes
npm test || {
  echo "Tests failed, rolling back"
  taofs snapshot rollback "pre-build-$CI_COMMIT_SHA"
  exit 1
}

# Deploy
rsync -av dist/ /var/www/

# Snapshot pós-deploy
taofs snapshot create "deploy-$CI_COMMIT_SHA-success"

# Health check
sleep 5
if ! curl -f http://localhost/health; then
  echo "Health check failed, rolling back"
  taofs snapshot rollback "pre-build-$CI_COMMIT_SHA"
  exit 1
fi

echo "Deploy successful!"
```

## Exemplo 11: Deduplicação em Ação

```bash
# Montar filesystem
taofs mount dedupe.img /data

# Copiar muitos arquivos similares
for i in {1..100}; do
  cp large-file.bin /data/copy-$i.bin
done

# Ver economia
taofs stats /data
# Taxa de deduplicação: 99.8%
# Espaço lógico: 50 GB
# Espaço real: 500 MB

# Deduplicação automática funcionando!
```

## Exemplo 12: Múltiplos Snapshots Ativos

```bash
# Criar snapshots de diferentes estados
taofs snapshot create "dev"
# ... trabalho ...
taofs snapshot create "staging"
# ... mais trabalho ...
taofs snapshot create "prod"

# Listar snapshots
taofs snapshot list

# Mudar entre estados instantaneamente
taofs snapshot rollback "dev"    # volta pra dev
taofs snapshot rollback "staging"  # pula pra staging
taofs snapshot rollback "prod"   # vai pra prod

# Cada mudança é instantânea!
```

## Exemplo 13: Busca em Versões

```bash
# Procurar TODO em todas as versões
taofs search "TODO" --in-versions --file src/main.rs

# Ver quando função foi introduzida
taofs version grep "fn new_feature" src/lib.rs

# Ver evolução de variável
taofs version grep "CONFIG_VALUE" config.rs --show-context
```

## Dicas Pro

### Performance
```bash
# Aumentar cache para melhor performance
echo "cache.size_gb = 32" >> /etc/taofs/config.toml

# Compactação para liberar espaço
taofs compact /mnt/taofs --aggressive
```

### Manutenção
```bash
# Verificar integridade semanalmente
taofs check /dev/sdb1 --repair

# Limpar versões antigas
taofs version cleanup --older-than 90d --keep-important

# Remover snapshots antigos
taofs snapshot prune --keep 20
```

### Monitoramento
```bash
# Ver stats em tempo real
watch -n 1 'taofs stats /mnt/taofs'

# Alertas de espaço
if [ $(taofs stats --json | jq '.space_used_percent') -gt 90 ]; then
  echo "ALERT: TaoFS 90% full!"
fi
```

## Integrações

### Com Git
```bash
# Git hooks para snapshots automáticos
cat > .git/hooks/post-commit << 'EOF'
#!/bin/bash
taofs snapshot create "git-$(git rev-parse --short HEAD)"
EOF
chmod +x .git/hooks/post-commit
```

### Com Docker
```bash
# Volume Docker com versionamento
docker run -v /mnt/taofs/containers:/data myapp

# Snapshot antes de rebuild
taofs snapshot create "before-rebuild"
docker-compose down
docker-compose build
docker-compose up -d
```

### Com Kubernetes
```yaml
apiVersion: v1
kind: PersistentVolume
metadata:
  name: taofs-pv
spec:
  capacity:
    storage: 100Gi
  accessModes:
    - ReadWriteMany
  hostPath:
    path: /mnt/taofs/k8s
```

---

Estes exemplos mostram o poder do TaoFS! 🚀
