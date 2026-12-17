# `01-por-que-rust/primeiro-projeto`

Código da aula **"Conhecendo o ambiente e criando nosso primeiro projeto"** (módulo 1 — Por que Rust na Era da IA?).

O que a aula cobre aqui:

- `cargo new` e a anatomia de um projeto (Cargo.toml, src/main.rs)
- `cargo run` para executar
- Acesso a argumentos de linha de comando com `std::env::args`

## Rodar

```bash
cargo run -- Alice
```

Saída:

```text
Olá, Alice! Bem-vindo(a) ao Rust na era da IA.
```

Sem argumento, cumprimenta `mundo`.
