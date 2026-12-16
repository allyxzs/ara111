//! Servidor HTTP local do ARA 111, só em 127.0.0.1:1110 (stdlib).

use crate::{json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PORTA_PADRAO: u16 = 1110;

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut dados = Vec::new();
    let mut buf = [0u8; 8192];
    // Lê até o fim dos cabeçalhos e depois o corpo (Content-Length).
    let mut cabecalho_fim: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = dados.windows(4).position(|j| j == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                        let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                        for linha in cab.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if dados.len() >= fim + tamanho_corpo {
                        break;
                    }
                }
                if dados.len() > 128 * 1024 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":true,\"agente\":\"ara111\",\"nome\":\"Python Essencial\",\
                 \"versao\":\"{}\",\"porta\":{PORTA_PADRAO}}}",
                nucleo::VERSAO
            ),
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo_json(),
        ),
        ("POST", "/api/corrigir") => {
            let ids: Vec<&str> = nucleo::exercicios().iter().map(|e| e.id).collect();
            let respostas: Vec<(String, String)> = json::pares_texto(corpo)
                .into_iter()
                .filter(|(id, _)| ids.contains(&id.as_str()))
                .collect();
            let resultado = nucleo::corrigir(&respostas);
            responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &format!("{{\"ok\":true,\"resultado\":{}}}", nucleo::resultado_json(&resultado)),
            );
        }
        ("GET", _) | ("POST", _) => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            &format!(
                "{{\"ok\":false,\"erro\":{}}}",
                json::texto(&format!("rota não encontrada: {caminho}"))
            ),
        ),
        _ => responder(
            &mut fluxo,
            "405 Method Not Allowed",
            "application/json; charset=utf-8",
            "{\"ok\":false,\"erro\":\"método não permitido\"}",
        ),
    }
}

/// Sobe o servidor na porta dada (0 = porta livre, para testes).
/// Devolve o listener já ligado; chame `servir_listener` para atender.
pub fn ligar(porta: u16) -> std::io::Result<TcpListener> {
    TcpListener::bind(("127.0.0.1", porta))
}

pub fn servir_listener(listener: TcpListener) {
    for fluxo in listener.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = ligar(porta)?;
    println!("ARA 111 · Python Essencial em http://127.0.0.1:{porta}/");
    println!("Trilha de exercícios em pílulas. Ctrl+C para fechar.");
    servir_listener(listener);
    Ok(())
}
