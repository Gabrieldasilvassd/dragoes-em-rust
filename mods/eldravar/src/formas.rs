//! Asas e efeitos especiais: que modelos 3D cada um usa e como eles giram. O desenho vem de arte/efeitos.py.
use std::f64::consts::{FRAC_PI_3, TAU};

pub struct Parte {
    /// Nome em assets/eldravar/items/fx.
    pub modelo: &'static str,
    /// Altura do centro, a partir dos pés.
    pub altura: f32,
    pub escala: f32,
    /// Radianos por tique em volta do próprio eixo.
    giro: f64,
    /// Para onde o eixo cai e quanto.
    lado: f64,
    tombo: f64,
    /// -1 ou 1 nas asas, que seguem o corpo e batem.
    pub asa: f64,
}
const fn g(modelo: &'static str, altura: f32, escala: f32, giro: f64) -> Parte {
    Parte { modelo, altura, escala, giro, lado: 0.0, tombo: 0.0, asa: 0.0 }
}
const fn t(modelo: &'static str, altura: f32, escala: f32, giro: f64, lado: f64, tombo: f64) -> Parte {
    Parte { modelo, altura, escala, giro, lado, tombo, asa: 0.0 }
}
const fn asas(e: &'static str, d: &'static str) -> [Parte; 2] {
    [Parte { modelo: e, altura: 1.4, escala: 1.5, giro: 0.0, lado: 0.0, tombo: 0.0, asa: -1.0 }, Parte { modelo: d, altura: 1.4, escala: 1.5, giro: 0.0, lado: 0.0, tombo: 0.0, asa: 1.0 }]
}
pub static FORMAS: [(&str, &[Parte]); 24] = [
    ("asas_dragao", &asas("asas_dragao_e", "asas_dragao_d")),
    ("asas_fogo", &asas("asas_fogo_e", "asas_fogo_d")),
    ("asas_raio", &asas("asas_raio_e", "asas_raio_d")),
    ("asas_gelo", &asas("asas_gelo_e", "asas_gelo_d")),
    ("asas_anjo", &asas("asas_anjo_e", "asas_anjo_d")),
    ("asas_reais", &asas("asas_reais_e", "asas_reais_d")),
    ("halo", &[t("halo", 2.25, 0.62, 0.03, 0.4, 0.14)]),
    ("pulso", &[g("pulso", 0.06, 1.15, 0.01)]),
    ("dna", &[g("dna", 0.95, 1.15, 0.05)]),
    ("arcoiris", &[g("arcoiris", 0.95, 1.1, 0.06)]),
    ("molecula", &[t("orbita_azul", 1.0, 0.95, 0.17, 0.0, FRAC_PI_3), t("orbita_rosa", 1.0, 0.95, 0.14, 2.0 * FRAC_PI_3, FRAC_PI_3), t("orbita_verde", 1.0, 0.95, 0.2, 4.0 * FRAC_PI_3, FRAC_PI_3)]),
    ("nuvem", &[g("nuvem", 2.75, 0.95, 0.0)]),
    ("raios", &[g("raios", 0.85, 1.1, 0.02)]),
    ("runa", &[g("runa_fora", 0.05, 1.2, 0.015), g("runa_dentro", 0.09, 1.2, -0.025)]),
    ("planetas", &[t("planeta_marte", 1.15, 0.8, 0.11, 0.5, 0.25), t("planeta_terra", 0.95, 1.05, 0.075, 2.4, 0.2), t("planeta_saturno", 0.8, 1.3, 0.05, 4.2, 0.16)]),
    ("escudo", &[g("escudo", 0.95, 0.95, 0.03)]),
    ("vortice", &[g("vortice_a", 0.8, 0.95, 0.16), g("vortice_b", 0.8, 0.95, 0.11)]),
    ("aura_fogo", &[g("aura_fora", 0.06, 1.2, 0.05), g("aura_dentro", 0.06, 1.2, -0.07), t("aura_alto", 1.6, 0.95, 0.09, 0.0, 0.1)]),
    ("furia", &[g("furia", 0.85, 1.1, -0.02)]),
    ("correntes", &[t("corrente", 1.0, 0.85, 0.025, 0.7, 0.42), t("corrente", 1.0, 0.85, -0.025, 0.7 + TAU / 2.0, 0.42)]),
    ("serpente", &[g("serpente", 0.95, 1.15, 0.055)]),
    ("coroa", &[g("coroa", 2.12, 0.62, 0.025)]),
    ("galaxia", &[g("galaxia", 0.08, 1.3, -0.02)]),
    ("cubo", &[t("cubo_verde", 1.0, 1.25, 0.03, 0.3, 0.62), t("cubo_rosa", 1.0, 0.95, -0.045, 2.1, 0.62)]),
];
pub fn partes(chave: &str) -> &'static [Parte] {
    FORMAS.iter().find(|f| f.0 == chave).map_or(&[], |f| f.1)
}

type Q = [f64; 4];
fn vezes(a: Q, b: Q) -> Q {
    [a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1], a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0], a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3], a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]]
}
fn em_pe(a: f64) -> Q {
    [0.0, (a / 2.0).sin(), 0.0, (a / 2.0).cos()]
}
impl Parte {
    /// Giro neste tique, como quatérnio XYZW. `corpo` é a direção do corpo em graus, usada só pelas asas.
    pub fn rotacao(&self, tique: u64, corpo: f32) -> [f32; 4] {
        #[allow(clippy::cast_precision_loss)]
        let q = tique as f64;
        let r = if self.asa == 0.0 {
            let tomba = [0.0, 0.0, (self.tombo / 2.0).sin(), (self.tombo / 2.0).cos()];
            // O eixo tombado também passeia devagar, para o desenho não ficar parado no mesmo lugar.
            let lado = self.lado + if self.tombo > 0.0 { q * 0.008 } else { 0.0 };
            vezes(vezes(em_pe(lado % TAU), tomba), em_pe(q * self.giro % TAU))
        } else {
            em_pe(-f64::from(corpo).to_radians() + self.asa * (0.42 + 0.3 * (q * 0.13).sin()))
        };
        #[allow(clippy::cast_possible_truncation)]
        r.map(|v| v as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zonas::ENFEITES;

    #[test]
    fn todo_efeito_tem_modelo_e_giro_valido() {
        let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/resources/assets/eldravar/items/fx/");
        for e in ENFEITES.iter().filter(|e| matches!(e.tipo, 2 | 3)) {
            let v = partes(e.chave);
            assert!((1..=3).contains(&v.len()), "{} sem modelo", e.chave);
            for p in v {
                assert!(std::path::Path::new(&format!("{pasta}{}.json", p.modelo)).exists(), "falta {}", p.modelo);
                for q in [0, 7, 1_000_003, 90_000_000] {
                    let r = p.rotacao(q, -137.0);
                    assert!((r.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() < 1e-3, "{}: {r:?}", p.modelo);
                }
            }
        }
    }

    /// Para a prévia: `FORMAS=arquivo cargo test previa -- --ignored`
    #[test]
    #[ignore = "só escreve a prévia"]
    fn previa() {
        let tudo: Vec<_> = ENFEITES.iter().filter(|e| matches!(e.tipo, 2 | 3)).map(|e| (e.chave, e.nome, partes(e.chave).iter().map(|p| (p.modelo, p.altura, p.escala, (0..48).map(|i| p.rotacao(200 + i * 2, 0.0)).collect::<Vec<_>>())).collect::<Vec<_>>())).collect();
        std::fs::write(std::env::var("FORMAS").unwrap(), serde_json::to_vec(&tudo).unwrap()).unwrap();
    }
}
