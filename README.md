# Rust para Desenvolvedores na Era da IA — código das aulas

Repositório público da **Garagem do Código** com o código produzido **aula a aula** no curso [Rust para Desenvolvedores na Era da IA](https://garagemdocodigo.com.br). Cada módulo/aula ganha um commit próprio — dá pra acompanhar a evolução do projeto exatamente na ordem das aulas.

## Como navegar

| Módulo do curso | Código aqui |
|---|---|
| 1. Por que Rust na Era da IA? | [`01-por-que-rust/primeiro-projeto`](01-por-que-rust/primeiro-projeto) — aula "Conhecendo o ambiente e criando nosso primeiro projeto" |
| 2. Entendendo Rust sem reaprender programação | [`02-entendendo-rust/fundamentos`](02-entendendo-rust/fundamentos) — aulas de Tipos/Structs/Enums e Traits/Generics/Erros |
| 3. Memória, Ownership e o grande diferencial | [`03-memoria-ownership/ownership`](03-memoria-ownership/ownership) — aula de Ownership: move, borrow, clone, Rc e Arc |
| 4. Arquitetura e ecossistema (Axum, persistência) | _entra com as aulas do módulo_ |
| 5. Concorrência, async e performance | _entra com as aulas do módulo_ |
| 6. Desenvolvendo e migrando com IA | _entra com as aulas do módulo_ |

## Rodando tudo

O ambiente do curso é um container: nada de instalar Rust na sua máquina.

```bash
docker run --rm -v "$PWD":/app -w /app rust:1-slim cargo test --workspace
```

Se quiser um terminal dentro do container pra brincar:

```bash
docker run --rm -it -v "$PWD":/app -w /app rust:1-slim bash
```

Quando não precisar mais, `docker rmi rust:1-slim` remove tudo — sem resíduo no sistema.
Se você já tem Rust instalado, `cargo test --workspace` roda igual.

Cada pasta tem seu próprio `README.md` explicando a qual aula o código corresponde e o que ela cobre.

## CI

O [workflow de CI](.github/workflows/ci.yml) roda `cargo test`, `clippy` e `fmt` em todo push — é o mesmo checklist que recomendamos no módulo 6 para confiar em código escrito com IA.
