//! ARA 111 Python Essencial (CLI + servidor local 127.0.0.1:1110).

use ara111::{grafico, json, nucleo, servidor};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 111 · Python Essencial — primeiros programas com exercícios guiados.

Uso:
  ./bin/ara111 demo                       demonstração offline
  ./bin/ara111 exercicios                 lista a trilha (sem respostas)
  ./bin/ara111 corrigir exemplo/respostas.json
  ./bin/ara111 grafico [arquivo.svg]      gráfico da trilha (SVG)
  ./bin/ara111 serve [--porta 1110]       interface em http://127.0.0.1:1110/
  ./bin/ara111 --version                  versão
  ./bin/ara111 help                       esta ajuda

Tudo local e privado: sem rede externa, sem crates, sem telemetria.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("help");
    match comando {
        "help" | "--help" | "-h" => {
            print!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "--version" | "-v" | "version" => {
            println!("ara111 {}", nucleo::VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => {
            print!("{}", nucleo::relatorio_demo());
            ExitCode::SUCCESS
        }
        "exercicios" => {
            for ex in nucleo::exercicios() {
                println!("{} [nível {} · {}] {}", ex.id, ex.nivel, ex.topico, ex.titulo);
                for linha in ex.codigo.lines() {
                    println!("    {linha}");
                }
            }
            ExitCode::SUCCESS
        }
        "corrigir" => {
            let Some(caminho) = args.get(1) else {
                eprintln!("erro: uso: corrigir <arquivo.json>");
                return ExitCode::FAILURE;
            };
            let texto = match std::fs::read_to_string(caminho) {
                Ok(t) => t,
                Err(e) => {
                    eprintln!("erro: não li {caminho}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let ids: Vec<&str> = nucleo::exercicios().iter().map(|e| e.id).collect();
            let respostas: Vec<(String, String)> = json::pares_texto(&texto)
                .into_iter()
                .filter(|(id, _)| ids.contains(&id.as_str()))
                .collect();
            let r = nucleo::corrigir(&respostas);
            for d in &r.detalhes {
                let marca = if d.correta { "✓" } else { "✗" };
                println!(
                    "  {marca} {} — você: {:?} · certa: {} · {}",
                    d.id,
                    if d.dada.is_empty() { "(em branco)" } else { &d.dada },
                    d.certa,
                    d.explicacao
                );
            }
            println!(
                "Placar: {}/{} ({}%) — {}",
                r.acertos, r.total, r.percentual, r.medalha
            );
            ExitCode::SUCCESS
        }
        "grafico" => {
            let svg = grafico::grafico_svg();
            match args.get(1) {
                Some(caminho) => match std::fs::write(caminho, svg) {
                    Ok(()) => {
                        println!("gráfico em {caminho}");
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("erro: não gravei {caminho}: {e}");
                        ExitCode::FAILURE
                    }
                },
                None => {
                    print!("{svg}");
                    ExitCode::SUCCESS
                }
            }
        }
        "serve" => {
            let porta = args
                .windows(2)
                .find(|j| j[0] == "--porta")
                .and_then(|j| j[1].parse::<u16>().ok())
                .unwrap_or(servidor::PORTA_PADRAO);
            match servidor::servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("erro: não subi o servidor: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}
