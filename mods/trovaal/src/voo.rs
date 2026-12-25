//! Velocidade do Trovaal montado, em blocos por tique (20 tiques = 1 segundo).

const VOO: f64 = 0.9;
const VOO_RAPIDO: f64 = 1.5;
const CHAO: f64 = 0.28;
const SUBIDA: f64 = 0.55;
const RESPOSTA: f64 = 0.16;
const GRAVIDADE: f64 = 0.08;

pub struct Comando {
    pub frente: f64,
    pub lado: f64,
    pub sobe: bool,
    pub desce: bool,
    pub corre: bool,
    pub guinada: f64,
    pub inclinacao: f64,
    pub no_chao: bool,
    /// 1 é a velocidade do Trovaal.
    pub ritmo: f64,
}

/// Direção do olhar no padrão do jogo: guinada 0 é +Z, inclinação positiva olha para baixo.
pub fn direcao(guinada: f64, inclinacao: f64) -> [f64; 3] {
    let (g, i) = (guinada.to_radians(), inclinacao.to_radians());
    [-g.sin() * i.cos(), -i.sin(), g.cos() * i.cos()]
}

pub fn velocidade(atual: [f64; 3], c: &Comando) -> [f64; 3] {
    let lado = direcao(c.guinada - 90.0, 0.0);
    if c.no_chao && !c.sobe {
        let f = direcao(c.guinada, 0.0);
        let mut v = std::array::from_fn(|i| (f[i] * c.frente + lado[i] * c.lado * 0.6) * CHAO * if c.corre { 1.5 } else { 1.0 });
        v[1] = -GRAVIDADE; // mantém o contato com o chão
        return v;
    }
    let ritmo = c.ritmo * if c.corre { VOO_RAPIDO } else { VOO };
    let f = direcao(c.guinada, if c.frente > 0.0 { c.inclinacao } else { 0.0 });
    let mut alvo: [f64; 3] = std::array::from_fn(|i| f[i] * c.frente * ritmo * if c.frente < 0.0 { 0.4 } else { 1.0 } + lado[i] * c.lado * ritmo * 0.5);
    alvo[1] += SUBIDA * (f64::from(c.sobe) - f64::from(c.desce));
    std::array::from_fn(|i| atual[i] + (alvo[i] - atual[i]) * RESPOSTA)
}

/// Selvagem em luta: gira 13 blocos em volta e 7 acima do alvo. Atordoado, só desce.
pub fn rondar(aqui: [f64; 3], alvo: [f64; 3], atual: [f64; 3], volta: f64, maximo: f64, tonto: bool) -> [f64; 3] {
    let meta = [alvo[0] + volta.cos() * 13.0, alvo[1] + 7.0, alvo[2] + volta.sin() * 13.0];
    let falta: [f64; 3] = std::array::from_fn(|i| (meta[i] - aqui[i]) * 0.1);
    let rapidez = falta.iter().map(|c| c * c).sum::<f64>().sqrt();
    let quer = if tonto { [0.0, -SUBIDA, 0.0] } else { falta.map(|c| c * (maximo / rapidez.max(maximo))) };
    std::array::from_fn(|i| atual[i] + (quer[i] - atual[i]) * RESPOSTA)
}

#[test]
fn selvagem_ronda_o_alvo_e_cai_atordoado() {
    let alvo = [100.0, 80.0, 100.0];
    let (mut p, mut v) = ([60.0, 64.0, 100.0], [0.0; 3]);
    for t in 0..600 {
        v = rondar(p, alvo, v, f64::from(t) * 0.03, 0.72, false);
        assert!(v.iter().map(|c| c * c).sum::<f64>().sqrt() <= 0.73);
        p = std::array::from_fn(|i| p[i] + v[i]);
    }
    let longe = (p[0] - alvo[0]).hypot(p[2] - alvo[2]);
    assert!((6.0..20.0).contains(&longe) && p[1] > alvo[1] + 4.0, "{p:?}");
    assert!((0..24).fold(v, |v, _| rondar(p, alvo, v, 0.0, 0.72, true))[1] < -0.4);
}

#[test]
fn voo_responde_aos_comandos() {
    let base = || Comando { frente: 0.0, lado: 0.0, sobe: false, desce: false, corre: false, guinada: 0.0, inclinacao: 0.0, no_chao: false, ritmo: 1.0 };
    let firme = |c: Comando| (0..200).fold([0.0; 3], |v, _| velocidade(v, &c));
    let perto = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
    assert!(perto(firme(base()), [0.0; 3])); // sem comando, paira
    assert!(perto(firme(Comando { frente: 1.0, ..base() }), [0.0, 0.0, VOO]));
    assert!(firme(Comando { frente: 1.0, ritmo: 1.3, ..base() })[2] > VOO * 1.2);
    assert!(firme(Comando { frente: 1.0, corre: true, ..base() })[2] > VOO);
    assert!(firme(Comando { frente: 1.0, inclinacao: 45.0, ..base() })[1] < -0.5); // mergulha
    assert!(firme(Comando { lado: 1.0, ..base() })[0] > 0.1); // olhando para +Z, esquerda é +X
    assert!(firme(Comando { sobe: true, no_chao: true, ..base() })[1] > 0.5); // decola
    assert!(firme(Comando { desce: true, ..base() })[1] < -0.5);
}
