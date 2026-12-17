use std::env;

fn main() {
    // Aula "Conhecendo o ambiente e criando nosso primeiro projeto":
    // um CLI mínimo que cumprimenta quem passou o nome — ou mostra uso.
    let args: Vec<String> = env::args().collect();

    let nome = args.get(1).map(String::as_str).unwrap_or("mundo");
    println!("Olá, {nome}! Bem-vindo(a) ao Rust na era da IA.");

    if args.len() > 2 {
        eprintln!(
            "aviso: passando só o primeiro argumento em conta ({})",
            args[2]
        );
    }
}
