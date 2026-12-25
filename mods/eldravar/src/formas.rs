//! Efeitos especiais: a forma que cada um desenha em volta do corpo. Só conta aqui: entra o tempo, saem os pontos de pó colorido.
use std::f64::consts::{PI, TAU};

/// Lugar a partir dos pés, cor e tamanho do grão. O grão grande dura mais na tela.
pub type Grao = ([f64; 3], [u8; 3], f32);
/// De quantos em quantos tiques cada forma é redesenhada.
pub const PASSO: u64 = 2;

/// Número de 0 a 1 que só depende da semente: o raio muda de lugar, mas o teste vê sempre o mesmo.
fn acaso(n: u64) -> f64 {
    let mut x = n.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    #[allow(clippy::cast_precision_loss)]
    { ((x ^ (x >> 31)) >> 11) as f64 / (1_u64 << 53) as f64 }
}
fn arco_iris(f: f64) -> [u8; 3] {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    [0.0, 1.0, 2.0].map(|k| (((f + k / 3.0) * TAU).sin() * 0.5 + 0.5).mul_add(215.0, 40.0) as u8)
}
fn linha(v: &mut Vec<Grao>, a: [f64; 3], b: [f64; 3], n: u32, cor: [u8; 3], g: f32) {
    for i in 0..n {
        let f = f64::from(i) / f64::from(n);
        v.push(([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * f), cor, g));
    }
}
/// Raio quebrado de um ponto ao outro.
fn raio(v: &mut Vec<Grao>, a: [f64; 3], b: [f64; 3], semente: u64, cores: [[u8; 3]; 2]) {
    let mut antes = a;
    for i in 1..=5_u64 {
        #[allow(clippy::cast_precision_loss)]
        let f = i as f64 / 5.0;
        let torto = if i == 5 { 0.0 } else { 0.34 };
        let p = [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * f + (acaso(semente * 31 + i * 7 + k as u64) - 0.5) * torto);
        linha(v, antes, p, 4, cores[usize::from(i % 2 == 0)], 0.45);
        antes = p;
    }
}
fn roda(raio: f64, a: f64, y: f64) -> [f64; 3] {
    [a.cos() * raio, y, a.sin() * raio]
}

pub fn desenhar(chave: &str, tique: u64) -> Vec<Grao> {
    #[allow(clippy::cast_precision_loss)]
    let t = tique as f64;
    let vez = tique / PASSO;
    let mut v: Vec<Grao> = Vec::new();
    match chave {
        "molecula" => {
            // Três órbitas inclinadas; em cada uma corre um elétron com rastro.
            for (k, cor) in [[80, 220, 255], [255, 90, 200], [150, 255, 90]].into_iter().enumerate() {
                let giro = k as f64 * PI / 3.0 + t * 0.01;
                let orbita = |a: f64| {
                    let (x, y) = (a.cos() * 1.25, a.sin() * 1.05);
                    [x * giro.cos(), 1.0 + y, x * giro.sin()]
                };
                let e = t * 0.16 + k as f64 * 2.1;
                v.push((orbita(e), [255, 255, 255], 1.3));
                v.extend((1..5).map(|i| (orbita(e - f64::from(i) * 0.09), cor, 0.9)));
                v.extend((0..5).map(|i| (orbita((f64::from(i) + (vez % 6) as f64 / 6.0) * TAU / 5.0), cor, 0.35)));
            }
        }
        "raios" | "furia" => {
            let cores = if chave == "raios" { [[120, 190, 255], [240, 250, 255]] } else { [[220, 20, 30], [255, 150, 120]] };
            // Cada raio fica quatro desenhos no mesmo lugar e some: dá o pisca-pisca.
            for k in 0..3_u64 {
                let s = (vez + k * 2) / 4 * 3 + k;
                if (vez + k * 2) % 4 < 2 {
                    let (a, b) = (acaso(s) * TAU, acaso(s + 99) * 1.6 + 0.7);
                    raio(&mut v, roda(0.75, a, 0.1 + acaso(s + 5) * 0.8), roda(0.95, a + b, 1.1 + acaso(s + 9) * 1.1), s, cores);
                }
            }
            v.extend((0..4).map(|i| (roda(0.8, acaso(vez * 4 + i) * TAU, acaso(vez * 9 + i) * 2.0), cores[1], 0.4)));
        }
        "dna" => {
            for i in 0..12 {
                let y = f64::from(i) * 0.19;
                let a = y * 2.6 + t * 0.07;
                let (p, q) = (roda(0.85, a, y), roda(0.85, a + PI, y));
                v.push((p, [70, 160, 255], 0.75));
                v.push((q, [255, 80, 130], 0.75));
                // Um degrau por vez, para não encher a tela.
                if (vez + i as u64) % 6 == 0 { linha(&mut v, p, q, 7, [230, 230, 240], 0.35); }
            }
        }
        "halo" => {
            let y = 2.28 + (t * 0.06).sin() * 0.05;
            v.extend((0..16).map(|i| (roda(0.42, f64::from(i) * TAU / 16.0 + t * 0.03, y), [255, 226, 110], 0.6)));
            v.push((roda(0.42, t * 0.2, y), [255, 255, 240], 1.0));
        }
        "planetas" => {
            for (k, (cor, g)) in [([255, 170, 60], 1.3_f32), ([90, 150, 255], 1.6), ([220, 80, 60], 1.1), ([210, 190, 140], 1.9)].into_iter().enumerate() {
                let n = k as f64;
                let (r, a) = (0.8 + n * 0.27, t * (0.05 - n * 0.009) + n * 1.9);
                let y = 1.05 + (a + n).sin() * 0.22;
                v.push((roda(r, a, y), cor, g));
                v.push((roda(r, a - 0.12, 1.05 + (a - 0.12 + n).sin() * 0.22), cor, 0.4));
                if k == 3 { let c = roda(r, a, y); v.extend((0..6).map(|i| { let q = roda(0.26, f64::from(i) * TAU / 6.0 + t * 0.1, 0.0); ([c[0] + q[0], c[1] + q[0] * 0.4, c[2] + q[2]], [235, 220, 180], 0.35) })); }
            }
        }
        "vortice" => {
            for i in 0..18 {
                let f = f64::from(i) / 18.0;
                for lado in [0.0, PI] {
                    v.push((roda(0.35 + f * 0.95, f * 7.0 - t * 0.22 + lado, f * 2.1), if lado > 0.0 { [150, 50, 230] } else { [60, 20, 120] }, 0.7));
                }
            }
        }
        "nuvem" => {
            v.extend((0..9_u64).map(|i| { let a = acaso(i + vez * 9) * TAU; let r = acaso(i + 50 + vez * 9).sqrt() * 0.62; (roda(r, a, 2.75 + acaso(i + vez * 3) * 0.22), [[92, 98, 112], [140, 146, 160]][(i % 2) as usize], 1.7) }));
            // Gotas caindo: cada uma tem a sua fase.
            v.extend((0..8_u64).map(|i| { let q = roda(0.2 + acaso(i) * 0.42, acaso(i + 20) * TAU, 0.0); ([q[0], 2.6 - (t * 0.16 + acaso(i + 70) * 2.6) % 2.6, q[2]], [80, 140, 255], 0.4) }));
            if vez % 24 < 2 { raio(&mut v, [0.1, 2.7, 0.35], roda(0.9, acaso(vez / 24) * TAU, 0.1), vez / 24, [[255, 240, 120], [255, 255, 235]]); }
        }
        "runa" => {
            let g = t * 0.005;
            let y = 0.08;
            let p = |i: u32, r: f64, s: f64| roda(r, f64::from(i) * PI / 3.0 + s, y);
            // Metade do desenho por vez: o pó dura o bastante para parecer inteiro.
            if vez % 2 == 0 {
                v.extend((0..30).map(|i| (roda(1.35, f64::from(i) * TAU / 30.0 - g, y), [170, 90, 255], 0.55)));
            } else {
                for i in 0..6 { linha(&mut v, p(i, 1.3, g), p(i + 2, 1.3, g), 7, [120, 220, 255], 0.5); }
            }
            v.push((roda(1.35, t * 0.15, y + 0.1 + (t * 0.1).sin().abs() * 0.5), [255, 255, 255], 0.8));
        }
        "escudo" => {
            // Esfera de pontos espalhados por igual, girando.
            for i in 0..26 {
                let f = (f64::from(i) + 0.5) / 26.0;
                let (h, a) = (1.0 - 2.0 * f, f64::from(i) * 2.399_963 + t * 0.015);
                let r = (1.0 - h * h).sqrt() * 1.3;
                v.push((roda(r, a, 1.15 + h * 1.15), if (i as u64 + vez) % 9 == 0 { [235, 255, 255] } else { [40, 190, 220] }, 0.6));
            }
        }
        "coroa" => {
            for i in 0..18 {
                let a = f64::from(i) * TAU / 18.0 + t * 0.025;
                v.push((roda(0.4, a, 2.12), [255, 190, 40], 0.55));
                if i % 3 == 0 {
                    let alto = 0.2 + (t * 0.3 + f64::from(i)).sin().abs() * 0.16;
                    linha(&mut v, roda(0.4, a, 2.16), roda(0.44, a, 2.16 + alto), 3, [255, 110, 20], 0.5);
                    v.push((roda(0.44, a, 2.18 + alto), [255, 240, 150], 0.45));
                }
            }
        }
        "serpente" => {
            // Dragão-serpente que sobe em espiral; a cabeça é maior e tem olhos e chifres.
            let corpo = |s: f64| roda(0.95 + (s * 0.5).sin() * 0.1, s, 1.1 + (s * 0.45).sin() * 0.8);
            let c = t * 0.07;
            for i in 0..22 {
                let f = f64::from(i);
                #[allow(clippy::cast_possible_truncation)]
                v.push((corpo(c - f * 0.3), if i % 4 == 0 { [170, 255, 120] } else { [30, 150, 70] }, (1.25 - f * 0.04) as f32));
            }
            let h = corpo(c + 0.08);
            for l in [-0.1, 0.1] {
                let f = 1.0 + l;
                v.push(([h[0] * f, h[1] + 0.07, h[2] * f], [255, 210, 40], 0.4));
                v.push(([h[0] * f, h[1] + 0.24, h[2] * f], [240, 235, 210], 0.4));
            }
        }
        "galaxia" => {
            for i in 0..24 {
                let f = f64::from(i % 12) / 12.0;
                let a = f * 3.4 - t * 0.05 + f64::from(i / 12) * PI;
                v.push((roda(0.3 + f * 1.3, a, 0.12 + (t * 0.05 + f * 5.0).sin() * 0.05), if f < 0.35 { [255, 235, 190] } else if i % 2 == 0 { [120, 110, 255] } else { [240, 110, 220] }, 0.8));
            }
            v.extend((0..3).map(|i| (roda(acaso(vez * 3 + i) * 1.6, acaso(vez * 5 + i) * TAU, 0.2 + acaso(vez + i) * 0.5), [255, 255, 255], 0.35)));
        }
        "cubo" => {
            // Cubo de luz com outro dentro, girando ao contrário. As arestas se revezam.
            for (lado, giro, cor, resto) in [(1.05, t * 0.009, [70, 255, 200], 0), (0.6, -t * 0.012, [255, 90, 220], 1)] {
                let canto = |i: u32| {
                    let sinal = |b: u32| if i >> b & 1 == 1 { 1.0 } else { -1.0 };
                    let (x, z) = (sinal(0) * lado, sinal(2) * lado);
                    [x * giro.cos() - z * giro.sin(), 1.05 + sinal(1) * lado, x * giro.sin() + z * giro.cos()]
                };
                if vez % 2 != resto { continue; }
                for i in 0..8_u32 { for b in 0..3 { if i >> b & 1 == 0 { linha(&mut v, canto(i), canto(i | 1 << b), 4, cor, 0.45); } } }
            }
        }
        "arcoiris" => {
            for i in 0..20 {
                let f = f64::from(i) / 20.0;
                v.push((roda(0.9, f * TAU * 1.5 + t * 0.09, f * 2.1), arco_iris(f + t * 0.004), 0.95));
            }
        }
        "pulso" => {
            for k in 0..3 {
                let f = (t * 0.022 + f64::from(k) / 3.0) % 1.0;
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let cor = [(255.0 * (1.0 - f * 0.6)) as u8, (120.0 * (1.0 - f)) as u8, 60];
                v.extend((0..14).map(|i| (roda(0.3 + f * 1.5, f64::from(i) * TAU / 14.0 + f64::from(k), 0.1 + f * 0.25), cor, 0.7)));
            }
        }
        "correntes" => {
            // Quatro correntes saem do chão e prendem o peito.
            for k in 0..4 {
                let a = f64::from(k) * PI / 2.0 + 0.4;
                for i in 0..8 {
                    let f = f64::from(i) / 8.0;
                    let mole = (f * PI).sin() * (0.22 + (t * 0.05).sin() * 0.05);
                    v.push((roda(1.6 - f * 1.15, a, 0.05 + f * 1.25 - mole), if (i as u64 + vez / 2) % 8 == 0 { [255, 120, 60] } else if i % 2 == 0 { [70, 72, 84] } else { [150, 152, 165] }, 0.75));
                }
            }
        }
        _ => {}
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zonas::ENFEITES;

    #[test]
    fn toda_forma_desenha_perto_do_corpo_e_sem_pesar() {
        for e in ENFEITES.iter().filter(|e| e.tipo == 3) {
            let mut total = 0;
            for i in 0..600 {
                let v = desenhar(e.chave, i * PASSO);
                total += v.len();
                assert!(v.len() <= 80, "{} desenha {} pontos de uma vez", e.chave, v.len());
                assert!(v.iter().all(|(p, _, g)| p[0].hypot(p[2]) < 2.2 && (-0.2..3.4).contains(&p[1]) && *g > 0.0), "{} saiu do lugar", e.chave);
            }
            assert!((600..600 * 52).contains(&total), "{}: {} pontos por desenho", e.chave, total / 600);
        }
    }

    /// Para a prévia: `FORMAS=arquivo cargo test previa -- --ignored`
    #[test]
    #[ignore = "só escreve a prévia"]
    fn previa() {
        let tudo: std::collections::BTreeMap<_, _> = ENFEITES.iter().filter(|e| e.tipo == 3).map(|e| (e.chave, (e.nome, (0..60).map(|i| desenhar(e.chave, 200 + i * PASSO)).collect::<Vec<_>>()))).collect();
        std::fs::write(std::env::var("FORMAS").unwrap(), serde_json::to_vec(&tudo).unwrap()).unwrap();
    }
}
