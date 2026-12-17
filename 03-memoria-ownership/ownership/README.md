# `03-memoria-ownership/ownership`

Código da aula **"Garbage Collector versus Ownership"** (módulo 3 — Memória, Ownership e o grande diferencial de Rust).

## O problema da aula

Um pedido chega, é processado e continua sendo consultado depois. Em linguagens com coletor de lixo você nem pensa nisso: a variável é uma referência ao objeto e o GC decide quando a memória volta. Em Rust você decide quem é o dono de cada valor, e o compilador cobra essa decisão na compilação.

## O mesmo exemplo em cada linguagem

Processar o pedido e continuar usando ele depois:

**C#** (GC do .NET)

```csharp
var pedido = new Pedido { Id = 1, Itens = ["café"] };
Processar(pedido);                        // passa a referência
Console.WriteLine(pedido.Itens.Count);    // ok: o objeto continua vivo
```

**Java** (GC da JVM)

```java
var pedido = new Pedido(1, List.of("café"));
processar(pedido);
System.out.println(pedido.itens().size()); // ok: o objeto continua vivo
```

**Go** (GC, mas struct é copiada na chamada)

```go
pedido := Pedido{ID: 1, Itens: []string{"café"}}
processar(pedido)                         // copia a struct (o slice compartilha o array)
fmt.Println(len(pedido.Itens))             // ok
```

**Python** (contagem de referências + GC de ciclos)

```python
pedido = {"id": 1, "itens": ["café"]}
processar(pedido)
print(len(pedido["itens"]))  # ok: ainda há uma referência
```

**Node.js / TypeScript** (GC)

```ts
const pedido = { id: 1, itens: ["café"] };
processar(pedido);
console.log(pedido.itens.length); // ok
```

**PHP** (contagem de referências + GC de ciclos)

```php
$pedido = ['id' => 1, 'itens' => ['café']];
processar($pedido);
echo count($pedido['itens']); // ok
```

Em todas elas o código acima funciona. O motivo é sempre o mesmo: quem guarda o valor é um coletor (ou um contador de referências), não você.

## O mesmo código em Rust não compila

```rust
let pedido = Pedido::novo(1, &["café"]);
processar(pedido);           // move: a função virou dona
println!("{:?}", pedido);     // erro: use of moved value
```

O compilador não está sendo chato de propósito: ele está impedindo um use after free. Em Rust a liberação acontece quando o dono sai de escopo, então só pode existir um dono.

## Os workarounds (cada um com uma função e um teste em `src/lib.rs`)

| Situação | Em Rust | No código |
|---|---|---|
| Só precisa ler | `&T` (empréstimo imutável) | `resumo` |
| Precisa alterar sem tomar posse | `&mut T` (um por vez) | `adicionar_item` |
| Os dois lados precisam do valor | `.clone()` explícito | `arquivar` |
| Dois donos na mesma thread | `Rc<RefCell<T>>` | `contador_compartilhado` |
| Compartilhar entre threads | `Arc<Mutex<T>>` | `contador_entre_threads` |
| Evitar copiar string inteira | `&str` ou `Cow<'_, str>` | assinaturas com `&str` |

A regra prática: primeiro tente emprestar. Se o empréstimo não expressa o que você quer, clone (e veja o custo). Se precisa de vários donos, escolha `Rc` (uma thread) ou `Arc` (várias).

## Rodar os testes

```bash
cargo test -p ownership
```

Os testes são parte da aula: cada workaround tem um teste que prova o comportamento.
