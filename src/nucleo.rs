//! Núcleo do ARA 111: trilha de exercícios de completar lacunas,
//! correção com normalização gentil, placar e próximo passo.

use crate::json;

pub const VERSAO: &str = "1.0.0";
pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone)]
pub struct Exercicio {
    pub id: &'static str,
    pub titulo: &'static str,
    pub topico: &'static str,
    pub nivel: u8,
    pub enunciado: &'static str,
    pub codigo: &'static str, // com ___ na lacuna
    pub resposta: &'static str,
    pub dica: &'static str,
    pub explicacao: &'static str,
}

pub fn exercicios() -> Vec<Exercicio> {
    vec![
        Exercicio { id: "e01", titulo: "Primeiro print", topico: "Saída", nivel: 1,
            enunciado: "Mostre a mensagem na tela.",
            codigo: "___(\"Olá, mundo!\")", resposta: "print",
            dica: "É a função que imprime no terminal.",
            explicacao: "print() mostra texto (e qualquer valor) no terminal." },
        Exercicio { id: "e02", titulo: "Guardar um número", topico: "Variáveis", nivel: 1,
            enunciado: "Guarde a idade 17 na variável.",
            codigo: "idade = ___\nprint(idade)  # mostra 17", resposta: "17",
            dica: "Número não leva aspas.",
            explicacao: "Variável guarda um valor com nome; número vai sem aspas." },
        Exercicio { id: "e03", titulo: "Conta de soma", topico: "Variáveis", nivel: 1,
            enunciado: "Complete para o total dar 10.",
            codigo: "total = 7 + ___\nprint(total)  # mostra 10", resposta: "3",
            dica: "7 + quanto = 10?",
            explicacao: "O Python calcula a expressão antes de guardar o resultado." },
        Exercicio { id: "e04", titulo: "Comparar idade", topico: "Decisão", nivel: 1,
            enunciado: "Maior de idade é 18 ou mais.",
            codigo: "if idade ___ 18:\n    print(\"maior de idade\")", resposta: ">=",
            dica: "Maior OU igual usa dois símbolos juntos.",
            explicacao: ">= significa maior ou igual; o bloco indentado só roda se for verdade." },
        Exercicio { id: "e05", titulo: "Repetir com for", topico: "Repetição", nivel: 2,
            enunciado: "Imprima 0, 1 e 2.",
            codigo: "for i in ___(3):\n    print(i)", resposta: "range",
            dica: "Gera a sequência de números até o limite (sem incluí-lo).",
            explicacao: "range(3) gera 0, 1, 2 — começa no zero e para antes do 3." },
        Exercicio { id: "e06", titulo: "Adicionar na lista", topico: "Listas", nivel: 2,
            enunciado: "Coloque a banana no fim da lista.",
            codigo: "frutas = [\"maçã\"]\nfrutas.___(\"banana\")", resposta: "append",
            dica: "Método de lista que acrescenta no fim (em inglês, anexar).",
            explicacao: "append() acrescenta um item no fim da lista." },
        Exercicio { id: "e07", titulo: "Tamanho da lista", topico: "Listas", nivel: 2,
            enunciado: "Mostre quantas frutas há (2).",
            codigo: "frutas = [\"maçã\", \"banana\"]\nprint(___(frutas))  # mostra 2", resposta: "len",
            dica: "Abreviação de length (comprimento).",
            explicacao: "len() devolve quantos itens a lista (ou letras o texto) tem." },
        Exercicio { id: "e08", titulo: "Criar uma função", topico: "Funções", nivel: 2,
            enunciado: "Defina a função soma.",
            codigo: "___ soma(a, b):\n    return a + b", resposta: "def",
            dica: "Palavra curta de define.",
            explicacao: "def cria a função; return devolve o resultado para quem chamou." },
        Exercicio { id: "e09", titulo: "Ler do dicionário", topico: "Dicionários", nivel: 3,
            enunciado: "Mostre o nome guardado no dicionário.",
            codigo: "aluno = {\"nome\": \"Ana\", \"idade\": 17}\nprint(aluno[___])", resposta: "\"nome\"",
            dica: "A chave é um texto, com aspas.",
            explicacao: "Dicionário guarda pares chave: valor; aluno[\"nome\"] lê pela chave." },
        Exercicio { id: "e10", titulo: "Contagem regressiva", topico: "Repetição", nivel: 3,
            enunciado: "Repita enquanto n for maior que zero.",
            codigo: "n = 3\nwhile n ___ 0:\n    print(n)\n    n -= 1", resposta: ">",
            dica: "Só maior, sem o igual.",
            explicacao: "while repete enquanto a condição for verdade; n -= 1 evita laço infinito." },
        Exercicio { id: "e11", titulo: "Perguntar ao usuário", topico: "Entrada", nivel: 3,
            enunciado: "Pergunte o nome e guarde a resposta.",
            codigo: "nome = ___(\"Seu nome: \")\nprint(\"Olá,\", nome)", resposta: "input",
            dica: "Função que lê o que a pessoa digita.",
            explicacao: "input() mostra a pergunta e devolve o texto digitado." },
        Exercicio { id: "e12", titulo: "Importar da biblioteca", topico: "Biblioteca", nivel: 3,
            enunciado: "Traga a raiz quadrada do módulo math.",
            codigo: "from math import ___\nprint(sqrt(16))  # mostra 4.0", resposta: "sqrt",
            dica: "Square root, em inglês.",
            explicacao: "from math import sqrt traz só a função de raiz quadrada." },
    ]
}

/// Normalização gentil: espaços nas pontas e aspas simples/duplas
/// equivalentes. Maiúsculas importam no Python, mas para palavras
/// do exercício aceitamos a caixa trocada e explicamos no retorno.
pub fn normalizar(resposta: &str) -> String {
    let t = resposta.trim();
    let sem_aspas = if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"'))
            || (t.starts_with('\'') && t.ends_with('\'')))
    {
        &t[1..t.len() - 1]
    } else {
        t
    };
    sem_aspas.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn resposta_correta(ex: &Exercicio, dada: &str) -> bool {
    let a = normalizar(dada);
    let b = normalizar(ex.resposta);
    a == b || a.to_lowercase() == b.to_lowercase()
}

#[derive(Debug, Clone)]
pub struct Detalhe {
    pub id: String,
    pub correta: bool,
    pub dada: String,
    pub certa: String,
    pub explicacao: String,
}

#[derive(Debug, Clone)]
pub struct Resultado {
    pub acertos: usize,
    pub total: usize,
    pub percentual: u32,
    pub medalha: String,
    pub proximo: Option<String>,
    pub detalhes: Vec<Detalhe>,
}

pub fn corrigir(respostas: &[(String, String)]) -> Resultado {
    let lista = exercicios();
    let mut detalhes = Vec::new();
    let mut acertos = 0;
    let mut proximo: Option<String> = None;
    for ex in &lista {
        let dada = respostas
            .iter()
            .find(|(id, _)| id == ex.id)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let correta = !dada.trim().is_empty() && resposta_correta(ex, &dada);
        if correta {
            acertos += 1;
        } else if proximo.is_none() {
            proximo = Some(ex.id.to_string());
        }
        detalhes.push(Detalhe {
            id: ex.id.to_string(),
            correta,
            dada,
            certa: ex.resposta.to_string(),
            explicacao: ex.explicacao.to_string(),
        });
    }
    let total = lista.len();
    let percentual = if total == 0 { 0 } else { (acertos * 100 / total) as u32 };
    let medalha = match percentual {
        100 => "trilha completa — primeiros programas dominados",
        75..=99 => "quase lá — revise o próximo exercício",
        50..=74 => "bom caminho — continue pela trilha",
        _ => "começo da trilha — um exercício por vez",
    }
    .to_string();
    Resultado { acertos, total, percentual, medalha, proximo, detalhes }
}

/// Respostas fixas da demo: 9 certas, 2 erradas, 1 em branco.
pub fn respostas_demo() -> Vec<(String, String)> {
    let certas = ["print", "17", "3", ">=", "range", "append", "len", "def", "\"nome\""];
    let mut r: Vec<(String, String)> = certas
        .iter()
        .enumerate()
        .map(|(i, v)| (format!("e{:02}", i + 1), v.to_string()))
        .collect();
    r.push(("e10".to_string(), "<".to_string()));
    r.push(("e11".to_string(), "print".to_string()));
    r // e12 em branco
}

pub fn exercicios_json() -> String {
    let itens: Vec<String> = exercicios()
        .iter()
        .map(|e| {
            format!(
                "{{\"id\":{},\"titulo\":{},\"topico\":{},\"nivel\":{},\"enunciado\":{},\"codigo\":{},\"dica\":{}}}",
                json::texto(e.id), json::texto(e.titulo), json::texto(e.topico),
                e.nivel, json::texto(e.enunciado), json::texto(e.codigo), json::texto(e.dica)
            )
        })
        .collect();
    format!("[{}]", itens.join(","))
}

pub fn resultado_json(r: &Resultado) -> String {
    let detalhes: Vec<String> = r
        .detalhes
        .iter()
        .map(|d| {
            format!(
                "{{\"id\":{},\"correta\":{},\"dada\":{},\"certa\":{},\"explicacao\":{}}}",
                json::texto(&d.id), d.correta, json::texto(&d.dada),
                json::texto(&d.certa), json::texto(&d.explicacao)
            )
        })
        .collect();
    let proximo = match &r.proximo {
        Some(p) => json::texto(p),
        None => "null".to_string(),
    };
    format!(
        "{{\"acertos\":{},\"total\":{},\"percentual\":{},\"medalha\":{},\"proximo\":{},\"detalhes\":[{}]}}",
        r.acertos, r.total, r.percentual, json::texto(&r.medalha), proximo,
        detalhes.join(",")
    )
}

pub fn demo_json() -> String {
    let resultado = corrigir(&respostas_demo());
    format!(
        "{{\"ok\":true,\"demo\":{{\"agente\":\"ara111\",\"nome\":\"Python Essencial\",\
         \"data_referencia\":\"{DATA_REFERENCIA}\",\"simulacao_local\":true,\
         \"exercicios\":{},\"resultado_exemplo\":{}}}}}",
        exercicios_json(),
        resultado_json(&resultado)
    )
}

pub fn relatorio_demo() -> String {
    let lista = exercicios();
    let r = corrigir(&respostas_demo());
    let mut s = format!(
        "ARA 111 · Python Essencial — demo offline (referência {DATA_REFERENCIA})\n\
         Trilha de {} exercícios de completar lacunas, níveis 1 a 3.\n\n",
        lista.len()
    );
    for ex in &lista {
        let d = r.detalhes.iter().find(|d| d.id == ex.id).unwrap();
        let marca = if d.correta { "✓" } else { "✗" };
        s.push_str(&format!(
            "  {marca} {} {} (nível {}, {}) — resposta: {}\n",
            ex.id, ex.titulo, ex.nivel, ex.topico, ex.resposta
        ));
    }
    s.push_str(&format!(
        "\nExemplo de correção: {}/{} acertos ({}%) — {}\nPróximo exercício sugerido: {}\n",
        r.acertos,
        r.total,
        r.percentual,
        r.medalha,
        r.proximo.as_deref().unwrap_or("nenhum, trilha completa")
    ));
    s
}
