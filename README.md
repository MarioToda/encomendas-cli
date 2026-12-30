# encomendas-cli

CLI em **Rust** para controle de encomendas: cadastra pedidos, monta a fila
de entregas ordenada por prazo e prioridade, dá baixa nas entregas e mostra
as estatísticas da operação, tudo direto do terminal.

É um projeto de exploração da linguagem, nascido de um problema real de quem
vende por encomenda: saber, sem abrir planilha, qual entrega sai primeiro.

## Como funciona

A fila segue uma regra simples e previsível:

1. **Prazo mais próximo primeiro.** Quem vence antes, sai antes.
2. **No empate, prioridade mais alta primeiro.** Alta passa na frente de
   normal, que passa na frente de baixa.
3. **Entregue sai da fila**, mas fica no histórico para as estatísticas.
   Dar baixa duas vezes na mesma encomenda é erro, não silêncio.

Os dados ficam num arquivo JSON local (`encomendas.json` por padrão), sem
banco de dados e sem servidor.

## Uso

```bash
# Registrar encomendas
encomendas adicionar "Ana" "Bolo de cenoura" --prazo 2027-01-10
encomendas adicionar "Bruno" "Torta salgada" --prazo 2027-01-09 --prioridade alta
encomendas adicionar "Carla" "Bolo de chocolate" --prazo 2027-01-10 --prioridade baixa

# Ver a fila na ordem de trabalho
encomendas listar
# Fila de entregas, na ordem de trabalho:
#   #2 [2027-01-09] Bruno — Torta salgada (prioridade alta)
#   #1 [2027-01-10] Ana — Bolo de cenoura (prioridade normal)
#   #3 [2027-01-10] Carla — Bolo de chocolate (prioridade baixa)

# Dar baixa numa entrega
encomendas entregar 2

# Números da operação
encomendas estatisticas
```

Outros comandos: `remover <id>` tira uma encomenda da fila,
`listar --todas` inclui as já entregues, e `--arquivo <caminho>` troca o
arquivo de dados. `encomendas --help` mostra tudo.

## Rodando o projeto

Requer Rust estável instalado via [rustup](https://rustup.rs).

```bash
cargo run -- adicionar "Ana" "Bolo de cenoura" --prazo 2027-01-10
cargo run -- listar
cargo test
```

## O que este projeto exercita em Rust

- **Structs e enums** modelando o domínio, com `Prioridade` como enum em vez
  de texto solto
- **`Result` e propagação de erro** com `?`, mensagens claras para quem usa
- **Iteradores** para filtrar, ordenar e contar sem laço manual
- **Serde** para persistência em JSON com tipos seguros
- **Clap** com derive para a interface de comandos
- **Testes unitários** cobrindo ordenação da fila, baixa duplicada, prazo
  inválido e persistência
- **CI no GitHub Actions** rodando `cargo test` a cada push

## Estrutura

```
src/
  lib.rs    núcleo: fila, ordenação, regras e testes
  main.rs   interface de comandos (clap)
```

## Autor

**Mario Toda Ribeiro**, desenvolvedor de soluções digitais em Fortaleza, CE.

- Portfólio: [mariotoda.github.io](https://mariotoda.github.io)
- LinkedIn: [linkedin.com/in/mariotodaribeiro](https://www.linkedin.com/in/mariotodaribeiro)
- GitHub: [github.com/MarioToda](https://github.com/MarioToda)

---

*Order management CLI written in Rust as a language exploration project:
deadline-and-priority queue, delivery check-off and operation stats, with
serde persistence, clap interface, unit tests and CI.*
