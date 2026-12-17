# `02-entendendo-rust/fundamentos`

Código das aulas **"Tipos, Structs e Enums: o que muda em Rust?"** e **"Traits, Generics e tratamento de erros"** (módulo 2 — Entendendo Rust sem reaprender programação).

Mapa rápido pra quem vem de outra linguagem:

| Aula | No código (`src/lib.rs`) |
|---|---|
| Tipos, Structs e Enums | `ServiceAccount` (struct), `Region` (enum fechado + `match`) |
| Traits, Generics e erros | `Billable` (trait + default method), `cheapest` (generic com trait bound), `QuotaError` (enum de erro + `Result`) |

## Rodar os testes

```bash
cargo test
```

Os testes são parte da aula: cada conceito tem um teste que prova o comportamento.
