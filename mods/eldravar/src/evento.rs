//! Eventos da semana: a agenda, a pontuação e a geometria. Quem mexe em saldo e avisa os jogadores é `reino`.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

const DIA: u64 = 86_400;
/// Horário de Brasília, sem horário de verão.
const FUSO: u64 = 3 * 3600;
pub const DURACAO: u64 = 30 * 60;
/// Não começa um evento atrasado que teria menos que isto pela frente.
const MINIMO: u64 = 5 * 60;
pub const AVISO: u64 = 10 * 60;
const PREMIOS: [u64; 3] = [60, 40, 25];
const PRESENCA: u64 = 10;

pub const TESOURO: usize = 0;
pub const CACA: usize = 1;
pub const CORRIDA: usize = 2;

pub struct Tipo {
    pub chave: &'static str,
    pub nome: &'static str,
    pub regra: &'static str,
}
pub const TIPOS: [Tipo; 3] = [
    Tipo { chave: "tesouro", nome: "Tesouro Perdido", regra: "Há um tesouro escondido perto da capital. O aviso acima da barra diz se está quente ou frio. Chegue a pé até o lugar para achar. Quem acha mais tesouros vence." },
    Tipo { chave: "caca", nome: "Grande Caçada", regra: "Cada monstro derrotado vale 1 ponto, e os mais fortes valem 3. Quem fizer mais pontos vence." },
    Tipo { chave: "corrida", nome: "Corrida dos Céus", regra: "Montado no seu dragão, passe pelos 8 anéis em volta da capital e volte ao primeiro. Vale o seu melhor tempo, e dá para tentar de novo quantas vezes quiser." },
];

pub const DIAS: [&str; 7] = ["segunda", "terça", "quarta", "quinta", "sexta", "sábado", "domingo"];
/// Dia (0 é segunda), hora de Brasília e tipo.
pub const AGENDA: [(u64, u64, usize); 9] = [
    (0, 20, TESOURO), (1, 20, CACA), (2, 20, CORRIDA), (3, 20, TESOURO), (4, 20, CACA),
    (5, 16, TESOURO), (5, 20, CORRIDA), (6, 16, CACA), (6, 20, CORRIDA),
];

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Evento {
    pub tipo: usize,
    /// Zero quando não há evento.
    pub fim: u64,
    /// Início da última sessão da agenda que já começou, para não repetir.
    pub agenda: u64,
    pub inscritos: BTreeSet<String>,
    /// Pontos ou, na corrida, o melhor tempo em centésimos de segundo.
    pub pontos: BTreeMap<String, u64>,
    pub tesouro: [i32; 2],
    /// Resultado do último evento.
    pub ultimo: String,
}

impl Evento {
    pub fn tipo(&self) -> &'static Tipo {
        &TIPOS[self.tipo.min(TIPOS.len() - 1)]
    }
    pub fn anotar(&mut self, id: &str, valor: u64) {
        if self.tipo == CORRIDA {
            let melhor = self.pontos.entry(id.into()).or_insert(valor);
            *melhor = valor.min(*melhor);
        } else {
            *self.pontos.entry(id.into()).or_default() += valor;
        }
    }
    /// Colocação (0 é o primeiro), jogador e marca. Empate divide a colocação.
    pub fn placar(&self) -> Vec<(usize, &str, u64)> {
        let melhor = |a: u64, b: u64| if self.tipo == CORRIDA { a < b } else { a > b };
        let mut v: Vec<_> = self.pontos.iter().map(|(id, p)| (self.pontos.values().filter(|o| melhor(**o, *p)).count(), id.as_str(), *p)).collect();
        v.sort_unstable();
        v
    }
    pub fn marca(&self, valor: u64) -> String {
        match self.tipo {
            CORRIDA => format!("{}m{:02},{:02}s", valor / 6000, valor / 100 % 60, valor % 100),
            _ if valor == 1 => "1 ponto".into(),
            _ => format!("{valor} pontos"),
        }
    }
}

/// Coroas e pontos de clã pela colocação.
pub fn premio(lugar: usize) -> (u64, u64) {
    (PREMIOS.get(lugar).copied().unwrap_or(PRESENCA), [3, 2].get(lugar).copied().unwrap_or(1))
}

/// Sessões de ontem até daqui a oito dias, em ordem: (início, tipo).
fn sessoes(agora: u64) -> Vec<(u64, usize)> {
    let hoje = agora.saturating_sub(FUSO) / DIA;
    let mut v: Vec<_> = (hoje.saturating_sub(1)..hoje + 9)
        // O dia zero da contagem foi uma quinta-feira.
        .flat_map(|dia| AGENDA.iter().filter(move |s| s.0 == (dia + 3) % 7).map(move |s| (dia * DIA + FUSO + s.1 * 3600, s.2)))
        .collect();
    v.sort_unstable();
    v
}
pub fn corrente(agora: u64) -> Option<(u64, usize)> {
    sessoes(agora).into_iter().find(|s| s.0 <= agora && agora + MINIMO < s.0 + DURACAO)
}
pub fn proxima(agora: u64) -> Option<(u64, usize)> {
    sessoes(agora).into_iter().find(|s| s.0 > agora)
}
pub fn quando(inicio: u64) -> String {
    let local = inicio.saturating_sub(FUSO);
    format!("{} às {}h", DIAS[usize::try_from((local / DIA + 3) % 7).unwrap_or(0)], local % DIA / 3600)
}

/// Pontos por monstro. Dragões ficam de fora: podem ter dono.
pub fn valor(monstro: &str) -> u64 {
    match monstro.trim_start_matches("minecraft:") {
        "witch" | "ravager" | "evoker" | "vindicator" | "enderman" | "phantom" | "guardian" | "elder_guardian" | "warden" | "breeze" | "blaze" | "wither_skeleton" | "piglin_brute" => 3,
        "zombie" | "husk" | "drowned" | "zombie_villager" | "skeleton" | "stray" | "bogged" | "parched" | "creeper" | "spider" | "cave_spider" | "pillager" | "vex" | "slime" | "magma_cube" | "silverfish" | "endermite" | "ghast" | "hoglin" | "zoglin" | "piglin" | "zombified_piglin" => 1,
        _ => 0,
    }
}

pub const ANEIS: usize = 8;
pub const RAIO_ANEL: f64 = 7.0;
/// Os anéis formam um círculo de 90 blocos em volta da capital, subindo e descendo acima das torres.
pub fn anel(centro: [f64; 3], i: usize) -> [f64; 3] {
    #[allow(clippy::cast_precision_loss)]
    let a = (i % ANEIS) as f64 * std::f64::consts::TAU / ANEIS as f64;
    [centro[0] - 90.0 * a.sin(), centro[1] + 65.0 + if i % 2 == 0 { 0.0 } else { 12.0 }, centro[2] + 90.0 * a.cos()]
}
/// Para onde virar para chegar ao alvo, olhando com esse giro.
pub fn seta(de: [f64; 3], giro: f32, para: [f64; 3]) -> &'static str {
    let (dx, dz) = (para[0] - de[0], para[2] - de[2]);
    let falta = ((-dx).atan2(dz).to_degrees() - f64::from(giro) + 180.0).rem_euclid(360.0) - 180.0;
    match falta {
        -25.0..=25.0 => "em frente",
        25.0..=140.0 => "à direita",
        -140.0..=-25.0 => "à esquerda",
        _ => "atrás de você",
    }
}
pub fn calor(distancia: f64) -> &'static str {
    match distancia {
        ..8.0 => "§4§lPELANDO! Desça e procure aqui",
        ..25.0 => "§cMuito quente",
        ..60.0 => "§6Quente",
        ..110.0 => "§eMorno",
        ..180.0 => "§bFrio",
        _ => "§9Gelado",
    }
}

#[test]
fn agenda_segue_o_horario_de_brasilia() {
    // 24/12/2026, quinta-feira, 20h em Brasília são 23h em Greenwich.
    let quinta = 1_798_153_200;
    assert_eq!(corrente(quinta), Some((quinta, TESOURO)));
    assert_eq!(corrente(quinta - 1), None);
    assert_eq!(corrente(quinta + 24 * 60), Some((quinta, TESOURO)));
    assert_eq!(corrente(quinta + 26 * 60), None, "faltando pouco, não começa mais");
    assert_eq!(proxima(quinta - 1), Some((quinta, TESOURO)));
    assert_eq!(proxima(quinta), Some((quinta + DIA, CACA)));
    assert_eq!(quando(quinta), "quinta às 20h");
    assert_eq!(proxima(quinta + DIA).map(|s| quando(s.0)).as_deref(), Some("sábado às 16h"));
}
#[test]
fn placar_ordena_e_divide_empate() {
    let mut e = Evento { tipo: CACA, ..Evento::default() };
    for (id, n) in [("a", 2), ("b", 5), ("a", 3), ("c", 1)] {
        e.anotar(id, n);
    }
    assert_eq!(e.placar(), [(0, "a", 5), (0, "b", 5), (2, "c", 1)]);
    let mut e = Evento { tipo: CORRIDA, ..Evento::default() };
    for (id, n) in [("a", 7000), ("b", 6500), ("a", 6150), ("a", 9000)] {
        e.anotar(id, n);
    }
    assert_eq!(e.placar(), [(0, "a", 6150), (1, "b", 6500)]);
    assert_eq!(e.marca(6150), "1m01,50s");
    assert_eq!((premio(0), premio(2), premio(9)), ((60, 3), (25, 1), (10, 1)));
}
#[test]
fn seta_aponta_o_proximo_anel() {
    let c = [0.0; 3];
    assert_eq!(anel(c, 0), anel(c, ANEIS));
    // Giro 0 olha para o sul (z positivo); o oeste fica à direita.
    assert_eq!(["em frente", "à direita", "atrás de você", "à esquerda"], [0, 2, 4, 6].map(|i| seta(c, 0.0, anel(c, i))));
    assert_eq!(seta(c, 450.0, [-10.0, 0.0, 0.0]), "em frente");
}
