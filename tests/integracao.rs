use ara111::{grafico, json, nucleo, servidor};
use std::io::{Read, Write};
use std::net::TcpStream;

#[test]
fn trilha_completa_e_ids_unicos() {
    let lista = nucleo::exercicios();
    assert_eq!(lista.len(), 12);
    let mut ids: Vec<&str> = lista.iter().map(|e| e.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 12);
    assert!(lista.iter().all(|e| e.codigo.contains("___")));
    assert_eq!(lista.iter().filter(|e| e.nivel == 1).count(), 4);
    assert_eq!(lista.iter().filter(|e| e.nivel == 3).count(), 4);
}

#[test]
fn demo_corrige_nove_de_doze() {
    let r = nucleo::corrigir(&nucleo::respostas_demo());
    assert_eq!(r.acertos, 9);
    assert_eq!(r.total, 12);
    assert_eq!(r.percentual, 75);
    assert_eq!(r.proximo.as_deref(), Some("e10"));
    assert!(nucleo::relatorio_demo().contains("9/12"));
}

#[test]
fn normalizacao_gentil_com_aspas_e_espacos() {
    let lista = nucleo::exercicios();
    let e09 = lista.iter().find(|e| e.id == "e09").unwrap();
    assert!(nucleo::resposta_correta(e09, "  'nome' "));
    assert!(nucleo::resposta_correta(e09, "nome"));
    let e01 = &lista[0];
    assert!(nucleo::resposta_correta(e01, " print "));
    assert!(!nucleo::resposta_correta(e01, "input"));
}

#[test]
fn gabarito_completo_da_cem_por_cento() {
    let respostas: Vec<(String, String)> = nucleo::exercicios()
        .iter()
        .map(|e| (e.id.to_string(), e.resposta.to_string()))
        .collect();
    let r = nucleo::corrigir(&respostas);
    assert_eq!(r.percentual, 100);
    assert!(r.proximo.is_none());
}

#[test]
fn grafico_deterministico_com_total() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("12 exercícios"), "{g}");
    assert!(g.contains("nível 3"), "{g}");
}

#[test]
fn json_pares_e_escape() {
    let pares = json::pares_texto(r#"{"respostas":{"e01":"print","e09":"\"nome\""}}"#);
    assert_eq!(pares.len(), 2);
    assert_eq!(pares[1], ("e09".to_string(), "\"nome\"".to_string()));
    assert_eq!(json::texto("a\"b\nc"), "\"a\\\"b\\nc\"");
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_pagina_demo_e_corrigir() {
    let listener = servidor::ligar(0).unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || servidor::servir_listener(listener));

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara111\""), "{health}");
    assert!(health.contains("\"porta\":1110"), "{health}");

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(pagina.contains("Python"), "{pagina}");
    assert!(pagina.contains("pilulas"), "{pagina}");

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(demo.contains("\"acertos\":9"), "{demo}");
    assert!(!demo.contains("\"resposta\""), "demo não vaza gabarito: {demo}");

    let corpo = r#"{"respostas":{"e01":"print","e02":"18"}}"#;
    let pedido = format!(
        "POST /api/corrigir HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\n\r\n{corpo}",
        corpo.len()
    );
    let resposta = pedir(porta, &pedido);
    assert!(resposta.contains("\"acertos\":1"), "{resposta}");
}
