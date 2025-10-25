# Contribuindo para o TaoFS

Obrigado por considerar contribuir para o TaoFS! 🎉

## Como Contribuir

### Reportando Bugs

1. Verifique se o bug já foi reportado nas Issues
2. Use o template de bug report
3. Inclua:
   - Versão do TaoFS
   - Sistema operacional
   - Passos para reproduzir
   - Comportamento esperado vs atual
   - Logs relevantes

### Sugerindo Features

1. Verifique se a feature já foi sugerida
2. Descreva claramente o caso de uso
3. Explique por que seria útil
4. Considere alternativas

### Pull Requests

1. Fork o projeto
2. Crie uma branch: `git checkout -b feature/minha-feature`
3. Faça commits descritivos
4. Adicione testes
5. Rode `cargo test` e `cargo clippy`
6. Push: `git push origin feature/minha-feature`
7. Abra um Pull Request

## Estrutura do Código

```
taofs/
├── taofs-core/         # Núcleo do filesystem
├── taofs-crypto/       # Criptografia
├── taofs-compression/  # Compressão
├── taofs-cache/        # Sistema de cache
├── taofs-fuse/         # Interface FUSE
└── taofs-cli/          # CLI
```

## Padrões de Código

- Use `rustfmt` para formatação
- Passe em `clippy` sem warnings
- Escreva testes para código novo
- Documente APIs públicas
- Siga convenções do Rust

## Testes

```bash
# Rodar todos os testes
cargo test --workspace

# Rodar testes de um crate específico
cargo test -p taofs-core

# Com logging
RUST_LOG=debug cargo test
```

## Licença

Ao contribuir, você concorda que suas contribuições serão licenciadas sob MIT ou Apache-2.0.
