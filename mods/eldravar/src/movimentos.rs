//! Movimentos das auras, adaptados do plugin PlayerParticles, de Esophose (Rosewood Development):
//! <https://github.com/Rosewood-Development/PlayerParticles>
//!
//! Este arquivo segue a licença do original, CC BY-NC-SA 4.0 (sem uso comercial, com crédito e sob a mesma licença):
//! <https://creativecommons.org/licenses/by-nc-sa/4.0/>. Mudanças: passado de Java para Rust, sem guardar estado
//! (tudo sai do número do tique), com medidas próprias e menos partículas para pesar menos na rede.
use std::f64::consts::{PI, TAU};

/// Um ponto em volta do centro do corpo e para onde ele corre; parado se `corre` for zero.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ponto {
    pub onde: [f64; 3],
    pub corre: [f64; 3],
}
const CHAO: f64 = -0.9;

fn parado(x: f64, y: f64, z: f64) -> Ponto {
    Ponto { onde: [x, y, z], corre: [0.0; 3] }
}
/// Vai e volta entre -1 e 1.
fn vaivem(t: f64, meia: f64) -> f64 {
    let f = (t / meia).rem_euclid(2.0);
    if f < 1.0 { f * 2.0 - 1.0 } else { 3.0 - f * 2.0 }
}
fn roda(n: u32, giro: f64) -> impl Iterator<Item = (f64, f64)> {
    (0..n).map(move |i| (giro + TAU * f64::from(i) / f64::from(n)).sin_cos()).map(|(s, c)| (c, s))
}
/// Sai do corpo rente ao chão, em braços que giram (Whirl e Whirlwind).
fn redemoinho(t: f64, bracos: u32, volta: f64, forca: f64) -> Vec<Ponto> {
    roda(bracos, t * TAU / volta).map(|(x, z)| Ponto { onde: [x * 0.3, CHAO, z * 0.3], corre: [x * forca, 0.0, z * forca] }).collect()
}
/// Funil que sobe apertando (Vortex).
fn funil(t: f64, raio: f64, fios: u32, passos: f64) -> Vec<Ponto> {
    let p = t % passos;
    let r = raio * (1.0 - p / passos);
    roda(fios, p * PI / 16.0).map(|(x, z)| parado(x * r, CHAO + p * 2.6 / passos, z * r)).collect()
}
/// Cometas que giram subindo e descendo (Twins; com o raio fechando nas pontas, Quadhelix).
fn cometas(t: f64, n: u32, volta: f64, sobe: f64, altura: f64, fecha: bool) -> Vec<Ponto> {
    let y = vaivem(t, sobe);
    let r = if fecha { 1.35 * (1.0 - y.abs()).max(0.05) } else { 1.0 };
    roda(n, t * TAU / volta).map(|(x, z)| parado(x * r, y * altura, z * r)).collect()
}
/// Dois anéis cruzados em X (Rings).
fn aneis(t: f64, volta: f64) -> Vec<Ponto> {
    roda(4, t * TAU / volta).enumerate().map(|(i, (x, s))| parado(x * 1.1, if i % 2 == 0 { s } else { -s } * 0.9, s * 1.1)).collect()
}
/// Um fio que desenha uma esfera inteira em volta do corpo (Companion).
fn novelo(t: f64, passos: f64) -> Vec<Ponto> {
    [0.0, 0.5].map(|k| {
        let a = PI * (t / passos + k).fract();
        let r = a.sin() * 1.25;
        let (s, c) = (a * TAU * 1.5 + k * TAU).sin_cos();
        parado(r * c, a.cos() * 1.25, r * s)
    }).to_vec()
}
/// Mola inteira girando de uma vez (Spiral).
fn mola(t: f64, n: u32) -> Vec<Ponto> {
    (0..n).map(|i| {
        let k = f64::from(i) / f64::from(n);
        let (s, c) = (k * TAU * 2.0 + t * TAU / 45.0).sin_cos();
        parado(c * 0.95, CHAO + k * 2.1, s * 0.95)
    }).collect()
}
/// Círculo no chão com brasas correndo para o centro, nos dois sentidos (Invocation).
fn invocacao(t: f64, raio: f64) -> Vec<Ponto> {
    let g = t * TAU / 90.0;
    let mut v: Vec<_> = [g, -g].into_iter().flat_map(|g| roda(3, g)).map(|(x, z)| Ponto { onde: [x * raio, CHAO, z * raio], corre: [-x * 0.09, 0.0, -z * 0.09] }).collect();
    if t % 10.0 == 0.0 {
        v.extend(roda(36, 0.0).map(|(x, z)| parado(x * raio, CHAO, z * raio)));
    }
    v
}
/// Onda que se abre no chão (Pulse).
fn onda(t: f64, espera: f64) -> Vec<Ponto> {
    if t % espera != 0.0 { return Vec::new() }
    roda(36, 0.0).map(|(x, z)| Ponto { onde: [x * 0.4, CHAO, z * 0.4], corre: [x * 0.2, 0.0, z * 0.2] }).collect()
}
/// Esfera de triângulos que gira nos três eixos (Icosphere).
fn icosfera(t: f64, raio: f64, espera: f64) -> Vec<Ponto> {
    if t % espera != 0.0 { return Vec::new() }
    let f = (1.0 + 5f64.sqrt()) / 2.0;
    let cantos: Vec<[f64; 3]> = [-1.0, 1.0].into_iter().flat_map(|a| [-f, f].map(|b| [[0.0, a, b], [a, b, 0.0], [b, 0.0, a]])).flatten().collect();
    let gira = |[x, y, z]: [f64; 3]| {
        let ((sx, cx), (sy, cy)) = ((t * 0.006).sin_cos(), (t * 0.009).sin_cos());
        let (y, z) = (y * cx - z * sx, y * sx + z * cx);
        let k = raio / f.hypot(1.0);
        parado((x * cy + z * sy) * k, y * k, (z * cy - x * sy) * k)
    };
    let mut v = Vec::new();
    for (i, a) in cantos.iter().enumerate() {
        for b in &cantos[i + 1..] {
            // As arestas são os pares de cantos a distância 2.
            if ((0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>() - 4.0).abs() < 1e-6 {
                v.extend([0.0, 0.25, 0.5, 0.75].map(|k| gira([0, 1, 2].map(|e| a[e] + (b[e] - a[e]) * k))));
            }
        }
    }
    v
}

/// Anéis que sobem do chão à cabeça (Beam).
fn feixe(t: f64, passos: f64) -> Vec<Ponto> {
    let p = t % passos;
    if p % 2.0 != 0.0 { return Vec::new() }
    roda(12, 0.0).map(|(x, z)| parado(x, CHAO + 2.1 * p / passos, z)).collect()
}
/// Quatro correntes que sobem do chão para o corpo (Chains).
fn grilhoes() -> Vec<Ponto> {
    (0..6).flat_map(|i| {
        let n = -0.2 + 0.8 * f64::from(i) / 6.0;
        [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)].map(|(a, b)| parado(a * (1.0 - n), n - 0.7, b * (1.0 - n)))
    }).collect()
}
/// Pontos espalhados numa esfera (Sphere), com sorteio que só depende do tique.
fn casulo(t: f64, n: u32) -> Vec<Ponto> {
    (0..n).map(|i| {
        let k = (t % 10_000.0) * f64::from(n) + f64::from(i);
        let y = (k * 0.754_877_666).fract() * 2.0 - 1.0;
        let (s, c) = ((k * 0.569_840_291).fract() * TAU).sin_cos();
        let r = (1.0 - y * y).sqrt() * 1.3;
        parado(r * c, y * 1.3, r * s)
    }).collect()
}
/// Funil estreito que estoura no topo (Popper).
fn estouro(t: f64) -> Vec<Ponto> {
    let p = t % 34.0;
    if p < 33.0 { return roda(2, p * PI / 16.0).map(|(x, z)| parado(x * (1.0 - p / 33.0), CHAO + p * 0.08, z * (1.0 - p / 33.0))).collect() }
    fogos(24, 0.12).into_iter().map(|q| Ponto { onde: [0.0, 1.8, 0.0], ..q }).collect()
}
/// Faíscas para todo lado a partir de um ponto (o estouro de Celebration).
pub fn fogos(n: u32, forca: f64) -> Vec<Ponto> {
    (0..n).map(|i| {
        let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let (s, c) = (f64::from(i) * 2.399_963).sin_cos();
        let r = (1.0 - y * y).sqrt();
        Ponto { onde: [0.0; 3], corre: [r * c * forca, y * forca, r * s * forca] }
    }).collect()
}
/// Curva da borboleta nas costas (Wings). `corpo` em graus.
fn borboleta(t: f64, corpo: f32) -> Vec<Ponto> {
    if t % 20.0 != 0.0 { return Vec::new() }
    let (sy, cy) = (-f64::from(corpo).to_radians()).sin_cos();
    (0..72).map(|i| {
        let a = f64::from(i) * TAU / 72.0;
        let r = (a.cos().exp() - 2.0 * (a * 4.0).cos() - (a / 12.0).sin().powi(5)) / 2.0;
        let (x, z) = (a.sin() * r, -0.35);
        parado(x * cy + z * sy, a.cos() * r + 0.2, z * cy - x * sy)
    }).collect()
}

/// Número entre 0 e 1 que só depende da conta, para a aura não guardar estado.
fn sorteio(k: f64, qual: f64) -> f64 {
    ((k % 100_000.0) * qual).fract()
}
/// Pontos soltos numa caixa: em volta do corpo (Normal e Thick), na cabeça (Overhead) ou nos pés (Feet).
fn soltos(t: f64, n: u32, meio: f64, alto: f64, lado: f64) -> Vec<Ponto> {
    (0..n).map(|i| {
        let k = t * f64::from(n) + f64::from(i);
        let [x, y, z] = [0.754_877_666, 0.569_840_291, 0.618_033_989].map(|q| sorteio(k, q) * 2.0 - 1.0);
        parado(x * lado, meio + y * alto, z * lado)
    }).collect()
}
/// Foguetinhos que sobem e estouram em volta (Celebration).
fn festival(t: f64) -> Vec<Ponto> {
    let (vez, p) = ((t / 24.0).floor(), t % 24.0);
    let (s, c) = (sorteio(vez, 0.754_877_666) * TAU).sin_cos();
    let r = 1.2 + sorteio(vez, 0.569_840_291) * 0.7;
    if p < 12.0 { return vec![parado(c * r, CHAO + p * 0.22, s * r)] }
    if p > 12.0 { return Vec::new() }
    fogos(24, 0.1).into_iter().map(|q| Ponto { onde: [c * r, 1.75, s * r], ..q }).collect()
}

/// O que a aura solta neste tique.
pub fn pontos(chave: &str, tique: u64, corpo: f32) -> Vec<Ponto> {
    #[allow(clippy::cast_precision_loss)]
    let t = tique as f64;
    match chave {
        "encanto" => cometas(t, 4, 60.0, 45.0, 1.1, true),
        "brasas" => aneis(t, 32.0),
        "faiscas" if tique % 2 == 0 => mola(t, 20),
        "sombra" => redemoinho(t, 3, 50.0, 0.12),
        "espirito" => novelo(t, 100.0),
        "bencao" => funil(t, 1.6, 3, 50.0),
        "cometas" => cometas(t, 2, 50.0, 30.0, 0.95, false),
        "redemoinho" => redemoinho(t, 3, 40.0, 0.16),
        "onda" => onda(t, 24.0),
        "invocacao" => invocacao(t, 2.2),
        "tornado" => funil(t, 1.9, 4, 60.0),
        "icosfera" => icosfera(t, 1.7, 60.0),
        "orbita" => roda(3, t * TAU / 70.0).map(|(x, z)| parado(x, 0.1, z)).collect(),
        "diadema" => roda(2, t * TAU / 30.0).map(|(x, z)| parado(x * 0.45, 1.15, z * 0.45)).collect(),
        "grilhoes" if tique % 8 == 0 => grilhoes(),
        "feixe" => feixe(t, 24.0),
        "casulo" => casulo(t, 9),
        "estouro" => estouro(t),
        "enxame" => soltos(t, 2, 0.0, 0.9, 0.7),
        "petalas" => soltos(t, 1, 1.5, 0.1, 0.6),
        "nevoa" => soltos(t, 2, -0.8, 0.1, 0.6),
        "guia" => vec![parado(0.6, 1.1 + (t * 0.08).sin() * 0.12, 0.35)],
        "festival" => festival(t),
        "borboleta" => borboleta(t, corpo),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zonas::ENFEITES;

    #[test]
    fn toda_aura_se_mexe_perto_do_corpo_e_nao_pesa() {
        for e in ENFEITES.iter().filter(|e| e.tipo == 1) {
            let v: Vec<_> = (90_000_000..90_000_240).map(|t| pontos(e.chave, t, 30.0)).collect();
            let n: usize = v.iter().map(Vec::len).sum();
            assert!((240..=240 * 10).contains(&n), "{}: {n} em 240 tiques", e.chave);
            assert!(v.iter().flatten().all(|p| p.onde[0].hypot(p.onde[2]) < 2.3 && (-2.0..2.1).contains(&p.onde[1])), "{} longe", e.chave);
        }
        assert_eq!(icosfera(0.0, 1.0, 1.0).len(), 30 * 4);
    }

    /// Para a prévia: `MOVIMENTOS=arquivo cargo test movimentos -- --ignored`
    #[test]
    #[ignore = "só escreve a prévia"]
    fn escreve() {
        let Ok(f) = std::env::var("MOVIMENTOS") else { return };
        let tudo: Vec<_> = ENFEITES.iter().filter(|e| e.tipo == 1).map(|e| (e.nome, e.particula, (0..240).map(|t| pontos(e.chave, t, 180.0).iter().map(|p| (p.onde, p.corre)).collect::<Vec<_>>()).collect::<Vec<_>>())).collect();
        std::fs::write(f, serde_json::to_vec(&tudo).unwrap()).unwrap();
    }
}
