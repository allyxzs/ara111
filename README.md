![ARA 111 Python Essencial em ação](assets/demo.gif)

# ARA 111 · Python Essencial

<img src="assets/logo.svg" width="96" alt="Logo do ARA 111">

**Primeiros programas em Python com exercícios guiados — complete a lacuna, confira, avance.**

Parte da família ARA de agentes locais e privados. O 111 roda só na sua
máquina (`127.0.0.1:1110`), sem CDN, sem telemetria e sem crates
externas: Rust só com a biblioteca padrão.

![Interface do ARA 111](assets/print.png)

## O que ele faz

- **Trilha de 12 exercícios** de completar lacunas, em pílulas
  clicáveis, dos níveis 1 a 3: `print`, variáveis, soma, `if`, `for`
  com `range`, listas (`append`/`len`), `def`, dicionário, `while`,
  `input` e `from math import sqrt`.
- **Conferência na hora** com normalização gentil (espaços e aspas
  simples/duplas equivalentes), dica antes de responder e explicação
  depois — errar mostra a lacuna certa e o porquê.
- **Placar e próximo passo**: acertos, percentual, medalha em
  português e o próximo exercício sugerido (o primeiro ainda não
  resolvido).
- **Sem vazar gabarito**: a API de demo entrega os exercícios sem as
  respostas; a correção acontece no servidor local.

## Exemplo conferido (demo offline)

Saída real de `./bin/ara111 demo` (respostas fixas de exemplo,
referência 2026-12-16):

```text
ARA 111 · Python Essencial — demo offline (referência 2026-12-16)
Trilha de 12 exercícios de completar lacunas, níveis 1 a 3.

  ✓ e01 Primeiro print (nível 1, Saída) — resposta: print
  ✓ e02 Guardar um número (nível 1, Variáveis) — resposta: 17
  ✓ e03 Conta de soma (nível 1, Variáveis) — resposta: 3
  ✓ e04 Comparar idade (nível 1, Decisão) — resposta: >=
  ✓ e05 Repetir com for (nível 2, Repetição) — resposta: range
  ✓ e06 Adicionar na lista (nível 2, Listas) — resposta: append
  ✓ e07 Tamanho da lista (nível 2, Listas) — resposta: len
  ✓ e08 Criar uma função (nível 2, Funções) — resposta: def
  ✓ e09 Ler do dicionário (nível 3, Dicionários) — resposta: "nome"
  ✗ e10 Contagem regressiva (nível 3, Repetição) — resposta: >
  ✗ e11 Perguntar ao usuário (nível 3, Entrada) — resposta: input
  ✗ e12 Importar da biblioteca (nível 3, Biblioteca) — resposta: sqrt

Exemplo de correção: 9/12 acertos (75%) — quase lá — revise o próximo exercício
Próximo exercício sugerido: e10
```

![Exercícios por nível](assets/grafico.svg)

## Como rodar

Requer Rust (cargo). Nenhuma crate externa é baixada.

```sh
./bin/ara111 demo                            # demonstração offline
./bin/ara111 exercicios                      # lista a trilha (sem respostas)
./bin/ara111 corrigir exemplo/respostas.json # corrige um arquivo de respostas
./bin/ara111 grafico assets/grafico.svg      # regenera o gráfico
./bin/ara111 serve                           # http://127.0.0.1:1110/
make check                                   # testes + gráfico byte a byte
```

O arquivo de respostas é um JSON `{"respostas": {"e01": "print", ...}}`
— veja [`exemplo/respostas.json`](exemplo/respostas.json) (gabarito
completo, 12/12).

## API local

| Rota | O que faz |
| --- | --- |
| `GET /api/health` | `{"ok":true,"agente":"ara111","porta":1110,...}` |
| `GET /api/demo` | exercícios (sem gabarito) + correção de exemplo |
| `POST /api/corrigir` | corpo `{"respostas":{"e01":"print"}}`; devolve placar e detalhes |

## Testes

```sh
cargo test   # 7 testes: trilha, correção, gráfico, JSON e servidor
```

## Privacidade

Tudo local: o servidor escuta só em `127.0.0.1:1110`, nenhuma fonte,
imagem ou script vem da rede, e nenhum dado sai da máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
