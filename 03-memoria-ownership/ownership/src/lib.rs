//! Módulo 3 — "Memória, Ownership e o grande diferencial de Rust".
//!
//! Código da aula "Garbage Collector versus Ownership": o mesmo problema
//! resolvido nas linguagens que você já conhece e em Rust, com cada
//! workaround do borrow checker em uma função testável.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// O valor que circula na aula: um pedido que precisa ser processado e
/// continua sendo consultado depois.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub id: u32,
    pub itens: Vec<String>,
}

impl Pedido {
    pub fn novo(id: u32, itens: &[&str]) -> Self {
        Self {
            id,
            itens: itens.iter().map(|item| item.to_string()).collect(),
        }
    }

    pub fn total_itens(&self) -> usize {
        self.itens.len()
    }
}

// ------------------------------------------------- 1) mover (o caso default)

/// Em Rust, passar o valor para uma função o *move*: quem recebe vira dono.
/// Depois disso o chamador não pode mais usar o valor — use after move não
/// compila.
pub fn processar(pedido: Pedido) -> String {
    format!(
        "pedido {} processado com {} itens",
        pedido.id,
        pedido.total_itens()
    )
}

// ------------------------------------------------- 2) emprestar (só leitura)

/// Workaround 1: só precisa ler? Empreste com `&` e o dono continua sendo
/// quem chamou.
pub fn resumo(pedido: &Pedido) -> String {
    format!("pedido {}: {} itens", pedido.id, pedido.total_itens())
}

// ------------------------------------------------- 3) emprestar (mutável)

/// Workaround 2: precisa alterar sem tomar a posse? `&mut` empresta com
/// permissão de escrita — um único empréstimo mutável por vez.
pub fn adicionar_item(pedido: &mut Pedido, item: &str) {
    pedido.itens.push(item.to_string());
}

// ------------------------------------------------- 4) clonar

/// Workaround 3: os dois lados precisam do valor inteiro? Clone explícito:
/// o custo da cópia fica visível no código.
pub fn arquivar(pedido: &Pedido) -> Pedido {
    pedido.clone()
}

// ------------------------------------------------- 5) Rc + RefCell

/// Workaround 4: dois donos na mesma thread. `Rc` compartilha a posse por
/// contagem de referências e `RefCell` permite mutar por dentro.
pub fn contador_compartilhado() -> u32 {
    let total = Rc::new(RefCell::new(0));
    let a = Rc::clone(&total);
    let b = Rc::clone(&total);

    *a.borrow_mut() += 1;
    *b.borrow_mut() += 1;

    *total.borrow()
}

// ------------------------------------------------- 6) Arc + Mutex

/// Workaround 5: compartilhar entre threads. `Arc` é o `Rc` atômico e
/// `Mutex` garante acesso exclusivo de uma thread por vez.
pub fn contador_entre_threads(threads: usize) -> u32 {
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::with_capacity(threads);

    for _ in 0..threads {
        let total = Arc::clone(&total);
        handles.push(std::thread::spawn(move || {
            let mut valor = total.lock().expect("mutex envenenado");
            *valor += 1;
        }));
    }

    for handle in handles {
        handle.join().expect("thread falhou");
    }

    let valor = total.lock().expect("mutex envenenado");
    *valor
}

// ---------------------------------------------------------------- testes (cada aula traz os seus)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mover_transfere_a_posse() {
        let pedido = Pedido::novo(1, &["café", "pão"]);
        let mensagem = processar(pedido);
        assert_eq!(mensagem, "pedido 1 processado com 2 itens");
        // `pedido` não existe mais aqui: descomente a linha abaixo e veja
        // o compilador reclamar de use of moved value.
        // println!("{pedido:?}");
    }

    #[test]
    fn emprestar_mantém_o_dono() {
        let pedido = Pedido::novo(2, &["café"]);
        assert_eq!(resumo(&pedido), "pedido 2: 1 itens");
        assert_eq!(pedido.total_itens(), 1); // ainda vivo depois do empréstimo
    }

    #[test]
    fn empréstimo_mutável_altera_sem_mover() {
        let mut pedido = Pedido::novo(3, &["café"]);
        adicionar_item(&mut pedido, "pão");
        assert_eq!(pedido.total_itens(), 2);
    }

    #[test]
    fn clonar_duplica_o_valor() {
        let original = Pedido::novo(4, &["café"]);
        let copia = arquivar(&original);
        assert_eq!(original, copia);
        assert_eq!(original.total_itens(), 1); // os dois são donos
    }

    #[test]
    fn rc_compartilha_posse() {
        assert_eq!(contador_compartilhado(), 2);
    }

    #[test]
    fn arc_compartilha_entre_threads() {
        assert_eq!(contador_entre_threads(4), 4);
    }
}
