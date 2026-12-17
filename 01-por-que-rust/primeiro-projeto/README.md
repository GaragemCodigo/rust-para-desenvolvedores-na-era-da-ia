# `01-por-que-rust/primeiro-projeto`

Código da aula **"Conhecendo o ambiente e criando nosso primeiro projeto"** (módulo 1 — Por que Rust na Era da IA?).

O que a aula cobre aqui:

- `cargo new` e a anatomia de um projeto (Cargo.toml, src/main.rs)
- `cargo run` para executar
- Acesso a argumentos de linha de comando com `std::env::args`

## Rodar

Com Docker (o ambiente do curso, sem instalar Rust):

```bash
docker run --rm -v "$PWD":/app -w /app rust:1-slim cargo run -- Alice
```

Ou com Rust instalado na máquina:

```bash
cargo run -- Alice
```

Saída:

```text
Olá, Alice! Bem-vindo(a) ao Rust na era da IA.
```

Sem argumento, cumprimenta `mundo`.
