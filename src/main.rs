use clap::{Parser, Subcommand, ValueEnum};
use encomendas_cli::{Fila, Prioridade};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "encomendas",
    about = "Controle de encomendas: fila por prazo e prioridade, direto do terminal",
    version
)]
struct Cli {
    /// Arquivo onde a fila fica salva
    #[arg(long, global = true, default_value = "encomendas.json")]
    arquivo: PathBuf,

    #[command(subcommand)]
    comando: Comando,
}

#[derive(Subcommand)]
enum Comando {
    /// Adiciona uma encomenda à fila
    Adicionar {
        /// Nome do cliente
        cliente: String,
        /// O que foi encomendado
        descricao: String,
        /// Prazo de entrega, formato AAAA-MM-DD
        #[arg(long)]
        prazo: String,
        /// Prioridade da encomenda
        #[arg(long, value_enum, default_value_t = PrioridadeArg::Normal)]
        prioridade: PrioridadeArg,
    },
    /// Lista as encomendas pendentes na ordem de trabalho
    Listar {
        /// Inclui as já entregues no fim da lista
        #[arg(long)]
        todas: bool,
    },
    /// Marca uma encomenda como entregue
    Entregar {
        /// Número da encomenda
        id: u64,
    },
    /// Remove uma encomenda da fila
    Remover {
        /// Número da encomenda
        id: u64,
    },
    /// Mostra os números da fila
    Estatisticas,
}

#[derive(Clone, Copy, ValueEnum)]
enum PrioridadeArg {
    Baixa,
    Normal,
    Alta,
}

impl From<PrioridadeArg> for Prioridade {
    fn from(valor: PrioridadeArg) -> Self {
        match valor {
            PrioridadeArg::Baixa => Prioridade::Baixa,
            PrioridadeArg::Normal => Prioridade::Normal,
            PrioridadeArg::Alta => Prioridade::Alta,
        }
    }
}

fn executar(cli: Cli) -> Result<(), String> {
    let mut fila = Fila::carregar(&cli.arquivo)?;

    match cli.comando {
        Comando::Adicionar {
            cliente,
            descricao,
            prazo,
            prioridade,
        } => {
            let encomenda = fila.adicionar(cliente, descricao, prazo, prioridade.into())?;
            println!(
                "Encomenda #{} registrada: {} para {}, prazo {}, prioridade {}.",
                encomenda.id, encomenda.descricao, encomenda.cliente, encomenda.prazo,
                encomenda.prioridade
            );
            fila.salvar(&cli.arquivo)?;
        }
        Comando::Listar { todas } => {
            let pendentes = fila.pendentes_ordenadas();
            if pendentes.is_empty() {
                println!("Nenhuma encomenda pendente. Fila limpa.");
            } else {
                println!("Fila de entregas, na ordem de trabalho:");
                for encomenda in &pendentes {
                    println!(
                        "  #{} [{}] {} — {} (prioridade {})",
                        encomenda.id,
                        encomenda.prazo,
                        encomenda.cliente,
                        encomenda.descricao,
                        encomenda.prioridade
                    );
                }
            }
            if todas {
                let entregues: Vec<_> =
                    fila.encomendas.iter().filter(|e| e.entregue).collect();
                if !entregues.is_empty() {
                    println!("Já entregues:");
                    for encomenda in entregues {
                        println!(
                            "  #{} [{}] {} — {}",
                            encomenda.id, encomenda.prazo, encomenda.cliente, encomenda.descricao
                        );
                    }
                }
            }
        }
        Comando::Entregar { id } => {
            let encomenda = fila.dar_baixa(id)?;
            println!(
                "Encomenda #{} entregue: {} para {}.",
                encomenda.id, encomenda.descricao, encomenda.cliente
            );
            fila.salvar(&cli.arquivo)?;
        }
        Comando::Remover { id } => {
            let encomenda = fila.remover(id)?;
            println!(
                "Encomenda #{} removida: {} para {}.",
                encomenda.id, encomenda.descricao, encomenda.cliente
            );
            fila.salvar(&cli.arquivo)?;
        }
        Comando::Estatisticas => {
            let numeros = fila.estatisticas();
            println!("Total registradas: {}", numeros.total);
            println!("Pendentes:         {}", numeros.pendentes);
            println!("Entregues:         {}", numeros.entregues);
            println!("Urgentes na fila:  {}", numeros.urgentes);
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match executar(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mensagem) => {
            eprintln!("Erro: {mensagem}");
            ExitCode::FAILURE
        }
    }
}
