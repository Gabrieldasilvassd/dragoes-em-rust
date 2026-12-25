//! Disputa entre reinos: os pontos da semana, quem vence e as vitórias. Quem paga e avisa é `reino`.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Chave (a mesma do time no jogo), nome e cor.
pub const REINOS: [(&str, &str, &str); 3] = [("norvendal", "Norvendal", "§9"), ("solmar", "Solmar", "§6"), ("brasmonte", "Brasmonte", "§c")];
pub const PREMIO: u64 = 40;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Disputa {
    pub semana: u64,
    /// Quem ajudou cada reino nesta semana, e com quantos pontos.
    pub pontos: [BTreeMap<String, u64>; 3],
    pub vitorias: [u64; 3],
    pub ultimo: String,
}

impl Disputa {
    pub fn total(&self, reino: usize) -> u64 {
        self.pontos[reino].values().sum()
    }
    /// Encerra a semana e abre a próxima. Devolve o resultado e quem recebe prêmio; empate premia todos os empatados.
    pub fn fechar(&mut self, semana: u64) -> Option<(String, Vec<String>)> {
        self.semana = semana;
        let totais = [0, 1, 2].map(|r| self.total(r));
        let maior = totais.into_iter().max().filter(|n| *n > 0)?;
        let mut premiados = Vec::new();
        let mut nomes = Vec::new();
        for (r, pontos) in std::mem::take(&mut self.pontos).into_iter().enumerate() {
            if totais[r] == maior {
                self.vitorias[r] += 1;
                nomes.push(REINOS[r].1);
                premiados.extend(pontos.into_keys());
            }
        }
        self.ultimo = format!("{} com {maior} pontos", nomes.join(" e "));
        Some((self.ultimo.clone(), premiados))
    }
}

#[test]
fn vence_quem_soma_mais_e_empate_premia_os_dois() {
    let mut d = Disputa::default();
    assert_eq!(d.fechar(1), None, "semana sem pontos não tem vencedor");
    d.pontos[0].insert("a".into(), 3);
    d.pontos[1].insert("b".into(), 2);
    d.pontos[1].insert("c".into(), 2);
    assert_eq!(d.fechar(2), Some(("Solmar com 4 pontos".into(), vec!["b".into(), "c".into()])));
    assert_eq!((d.semana, d.total(0), d.vitorias), (2, 0, [0, 1, 0]));
    assert_eq!(d.fechar(2), None, "não paga duas vezes");
    d.pontos[0].insert("a".into(), 5);
    d.pontos[2].insert("d".into(), 5);
    assert_eq!(d.fechar(3).unwrap().1, ["a", "d"]);
    assert_eq!(d.vitorias, [1, 1, 1]);
}
