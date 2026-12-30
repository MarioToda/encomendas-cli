//! Núcleo do controle de encomendas.
//!
//! A fila de entregas é ordenada por prazo e, em caso de empate, pela
//! prioridade mais alta primeiro. Encomenda entregue sai da fila, mas fica
//! no histórico para as estatísticas.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prioridade {
    Baixa,
    Normal,
    Alta,
}

impl Prioridade {
    fn peso(self) -> u8 {
        match self {
            Prioridade::Baixa => 0,
            Prioridade::Normal => 1,
            Prioridade::Alta => 2,
        }
    }
}

impl std::fmt::Display for Prioridade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let texto = match self {
            Prioridade::Baixa => "baixa",
            Prioridade::Normal => "normal",
            Prioridade::Alta => "alta",
        };
        write!(f, "{texto}")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Encomenda {
    pub id: u64,
    pub cliente: String,
    pub descricao: String,
    /// Prazo no formato AAAA-MM-DD. Nesse formato, a ordem alfabética é a
    /// ordem cronológica, o que dispensa uma biblioteca de datas aqui.
    pub prazo: String,
    pub prioridade: Prioridade,
    pub entregue: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Fila {
    pub encomendas: Vec<Encomenda>,
}

impl Fila {
    pub fn carregar(caminho: &Path) -> Result<Fila, String> {
        if !caminho.exists() {
            return Ok(Fila::default());
        }
        let conteudo = fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
        if conteudo.trim().is_empty() {
            return Ok(Fila::default());
        }
        serde_json::from_str(&conteudo)
            .map_err(|e| format!("arquivo {} inválido: {e}", caminho.display()))
    }

    pub fn salvar(&self, caminho: &Path) -> Result<(), String> {
        let conteudo = serde_json::to_string_pretty(self)
            .map_err(|e| format!("não consegui serializar a fila: {e}"))?;
        fs::write(caminho, conteudo)
            .map_err(|e| format!("não consegui gravar {}: {e}", caminho.display()))
    }

    pub fn adicionar(
        &mut self,
        cliente: String,
        descricao: String,
        prazo: String,
        prioridade: Prioridade,
    ) -> Result<&Encomenda, String> {
        validar_prazo(&prazo)?;
        let id = self.encomendas.iter().map(|e| e.id).max().unwrap_or(0) + 1;
        self.encomendas.push(Encomenda {
            id,
            cliente,
            descricao,
            prazo,
            prioridade,
            entregue: false,
        });
        Ok(self.encomendas.last().expect("acabou de ser inserida"))
    }

    /// Pendentes na ordem de trabalho: prazo mais próximo primeiro e, no
    /// empate, prioridade mais alta primeiro.
    pub fn pendentes_ordenadas(&self) -> Vec<&Encomenda> {
        let mut pendentes: Vec<&Encomenda> =
            self.encomendas.iter().filter(|e| !e.entregue).collect();
        pendentes.sort_by(|a, b| comparar(a, b));
        pendentes
    }

    pub fn dar_baixa(&mut self, id: u64) -> Result<&Encomenda, String> {
        let encomenda = self
            .encomendas
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("encomenda {id} não encontrada"))?;
        if encomenda.entregue {
            return Err(format!("encomenda {id} já foi entregue"));
        }
        encomenda.entregue = true;
        Ok(encomenda)
    }

    pub fn remover(&mut self, id: u64) -> Result<Encomenda, String> {
        let posicao = self
            .encomendas
            .iter()
            .position(|e| e.id == id)
            .ok_or_else(|| format!("encomenda {id} não encontrada"))?;
        Ok(self.encomendas.remove(posicao))
    }

    pub fn estatisticas(&self) -> Estatisticas {
        Estatisticas {
            total: self.encomendas.len(),
            pendentes: self.encomendas.iter().filter(|e| !e.entregue).count(),
            entregues: self.encomendas.iter().filter(|e| e.entregue).count(),
            urgentes: self
                .encomendas
                .iter()
                .filter(|e| !e.entregue && e.prioridade == Prioridade::Alta)
                .count(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Estatisticas {
    pub total: usize,
    pub pendentes: usize,
    pub entregues: usize,
    pub urgentes: usize,
}

fn comparar(a: &Encomenda, b: &Encomenda) -> Ordering {
    a.prazo
        .cmp(&b.prazo)
        .then_with(|| b.prioridade.peso().cmp(&a.prioridade.peso()))
        .then_with(|| a.id.cmp(&b.id))
}

/// Valida o formato AAAA-MM-DD com faixas plausíveis de mês e dia.
pub fn validar_prazo(prazo: &str) -> Result<(), String> {
    let erro = || format!("prazo inválido: {prazo:?}. Use o formato AAAA-MM-DD, ex.: 2027-01-15");
    let partes: Vec<&str> = prazo.split('-').collect();
    if partes.len() != 3 || partes[0].len() != 4 || partes[1].len() != 2 || partes[2].len() != 2 {
        return Err(erro());
    }
    let ano: u32 = partes[0].parse().map_err(|_| erro())?;
    let mes: u32 = partes[1].parse().map_err(|_| erro())?;
    let dia: u32 = partes[2].parse().map_err(|_| erro())?;
    if !(2000..=2100).contains(&ano) || !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(erro());
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn fila_de_exemplo() -> Fila {
        let mut fila = Fila::default();
        fila.adicionar(
            "Ana".into(),
            "Bolo de cenoura".into(),
            "2027-01-10".into(),
            Prioridade::Normal,
        )
        .unwrap();
        fila.adicionar(
            "Bruno".into(),
            "Torta salgada".into(),
            "2027-01-09".into(),
            Prioridade::Baixa,
        )
        .unwrap();
        fila.adicionar(
            "Carla".into(),
            "Bolo de chocolate".into(),
            "2027-01-10".into(),
            Prioridade::Alta,
        )
        .unwrap();
        fila
    }

    #[test]
    fn ids_sao_sequenciais() {
        let fila = fila_de_exemplo();
        let ids: Vec<u64> = fila.encomendas.iter().map(|e| e.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn fila_ordena_por_prazo_e_prioridade() {
        let fila = fila_de_exemplo();
        let ordem: Vec<&str> = fila
            .pendentes_ordenadas()
            .iter()
            .map(|e| e.cliente.as_str())
            .collect();
        // Bruno vence antes; entre Ana e Carla, mesmo prazo, Carla é alta.
        assert_eq!(ordem, vec!["Bruno", "Carla", "Ana"]);
    }

    #[test]
    fn baixa_tira_da_fila_e_nao_repete() {
        let mut fila = fila_de_exemplo();
        fila.dar_baixa(2).unwrap();
        assert_eq!(fila.pendentes_ordenadas().len(), 2);
        assert!(fila.dar_baixa(2).is_err());
        assert!(fila.dar_baixa(99).is_err());
    }

    #[test]
    fn prazo_invalido_e_recusado() {
        let mut fila = Fila::default();
        for prazo in ["10/01/2027", "2027-13-01", "2027-01-32", "amanhã", ""] {
            assert!(
                fila.adicionar("Ana".into(), "Bolo".into(), prazo.into(), Prioridade::Normal)
                    .is_err(),
                "prazo {prazo:?} deveria ser recusado"
            );
        }
        assert!(validar_prazo("2027-01-15").is_ok());
    }

    #[test]
    fn estatisticas_contam_pendentes_entregues_e_urgentes() {
        let mut fila = fila_de_exemplo();
        fila.dar_baixa(1).unwrap();
        assert_eq!(
            fila.estatisticas(),
            Estatisticas {
                total: 3,
                pendentes: 2,
                entregues: 1,
                urgentes: 1,
            }
        );
    }

    #[test]
    fn salvar_e_carregar_preserva_a_fila() {
        let caminho = std::env::temp_dir().join("encomendas-cli-teste.json");
        let fila = fila_de_exemplo();
        fila.salvar(&caminho).unwrap();
        let carregada = Fila::carregar(&caminho).unwrap();
        assert_eq!(carregada.encomendas.len(), 3);
        assert_eq!(carregada.encomendas[2].cliente, "Carla");
        let _ = fs::remove_file(&caminho);
    }
}
