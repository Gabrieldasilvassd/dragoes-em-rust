//! As ilhas no céu, desenhadas em `arte/zonas.py`: onde ficam, quem entra e os números do farm. Sem mundo aqui, só contas.
pub const LOBBY: usize = 0;
pub const DUELO: usize = 1;
pub const PVP: usize = 2;
pub const BOSQUE: usize = 3;
pub const FORNALHA: usize = 5;
pub const MASMORRA: usize = 6;

pub struct Zona {
    pub chave: &'static str,
    pub nome: &'static str,
    pub centro: [i32; 2],
    pub raio: i32,
    /// Distância da chegada ao centro, para o sul. Quem chega olha para o centro.
    pub chegada: i32,
    /// Nível de evolução para entrar.
    pub nivel: usize,
}
/// Altura do chão das ilhas: a mesma `CEU` de `arte/zonas_dados.py`, com os mesmos centros.
pub const CHAO: i32 = 215;
pub const ZONAS: [Zona; 7] = [
    Zona { chave: "lobby", nome: "Lobby", centro: [20_000, 20_000], raio: 115, chegada: 88, nivel: 0 },
    Zona { chave: "duelo", nome: "Arena de Duelo", centro: [20_600, 20_000], raio: 62, chegada: 23, nivel: 0 },
    Zona { chave: "pvp", nome: "Campo de Batalha", centro: [19_400, 20_000], raio: 100, chegada: 0, nivel: 0 },
    Zona { chave: "bosque", nome: "Bosque Sombrio", centro: [20_000, 20_600], raio: 100, chegada: 66, nivel: 0 },
    Zona { chave: "cripta", nome: "Cripta Esquecida", centro: [20_600, 20_600], raio: 100, chegada: 70, nivel: 5 },
    Zona { chave: "fornalha", nome: "Fornalha", centro: [19_400, 20_600], raio: 100, chegada: 68, nivel: 10 },
    Zona { chave: "masmorra", nome: "Masmorra", centro: [20_000, 19_400], raio: 80, chegada: 62, nivel: 15 },
];
/// Oito chegadas do Campo de Batalha, longe umas das outras.
pub const CHEGADAS_PVP: [[i32; 2]; 8] = [[0, 72], [62, 40], [73, 14], [50, -56], [0, -74], [-54, -52], [-72, 14], [-34, 62]];

impl Zona {
    pub fn ponto(&self, x: i32, h: i32, z: i32) -> [f64; 3] {
        [f64::from(self.centro[0] + x) + 0.5, f64::from(CHAO + h), f64::from(self.centro[1] + z) + 0.5]
    }
    pub fn entrada(&self) -> [f64; 3] {
        self.ponto(0, 1, self.chegada)
    }
}
/// A zona em que está um ponto, da raiz da ilha até bem acima dela.
pub fn em(p: [f64; 3]) -> Option<usize> {
    if p[1] < f64::from(CHAO - 75) {
        return None;
    }
    ZONAS.iter().position(|z| (0..2).all(|i| (p[i * 2] - f64::from(z.centro[i])).abs() <= f64::from(z.raio + 25)))
}

/// Monstro, nome, vida e ataque das áreas de farm, na ordem bosque, cripta, fornalha.
pub type Monstro = (&'static str, &'static str, u16, u8);
pub const MONSTROS: [[Monstro; 3]; 3] = [
    [("spider", "Tecelã do Bosque", 20, 3), ("vindicator", "Renegado", 24, 4), ("pillager", "Batedor Renegado", 20, 3)],
    [("husk", "Sepultado", 36, 6), ("wither_skeleton", "Guardião de Ossos", 40, 7), ("husk", "Coveiro Maldito", 46, 7)],
    [("blaze", "Brasa Errante", 50, 8), ("wither_skeleton", "Forjado em Cinzas", 60, 10), ("magma_cube", "Coração de Magma", 40, 8)],
];
/// O que cai em cada área: item e chance em 100.
pub const MATERIAIS: [(&str, u64); 3] = [("eldravar:casca_ancestral", 50), ("eldravar:osso_maldito", 45), ("eldravar:brasa_viva", 40)];
pub const CORACAO: &str = "eldravar:coracao_do_dragao";

pub const NIVEL_FINAL: usize = 20;
pub const TITULOS: [&str; 5] = ["Aprendiz", "Caçador", "Matador de Dragões", "Senhor das Chamas", "Lenda de Eldravar"];
/// O preço do próximo nível: item, quantidade e coroas.
pub fn preco(nivel: usize) -> (&'static str, u64, u64) {
    let passo = (nivel % 5) as u64;
    let coroas = 10 * (nivel as u64 + 1);
    match nivel / 5 {
        n @ 0..=2 => (MATERIAIS[n].0, 8 + 6 * passo + 8 * n as u64, coroas),
        _ => (CORACAO, 1 + passo, coroas),
    }
}
/// Vida e dano a mais: 1 de vida por nível e meio coração de dano a cada 4.
pub fn bonus(nivel: usize) -> (f64, f64) {
    #[allow(clippy::cast_precision_loss)]
    let n = nivel.min(NIVEL_FINAL) as f64;
    (n, n / 4.0)
}

/// Enfeites: chave, nome, preço em coroas (0 só sai na roleta) e nível.
pub struct Enfeite {
    pub chave: &'static str,
    pub nome: &'static str,
    pub tipo: usize,
    pub preco: u64,
    pub nivel: usize,
    /// Partícula do rastro ou da aura.
    pub particula: &'static str,
}
pub const TIPOS: [(&str, &str); 5] = [("rastro", "Rastros"), ("aura", "Auras"), ("asas", "Asas"), ("especial", "Especiais"), ("acao", "Ação")];
const fn p(tipo: usize, chave: &'static str, nome: &'static str, preco: u64, nivel: usize, particula: &'static str) -> Enfeite {
    Enfeite { chave, nome, tipo, preco, nivel, particula }
}
pub const ENFEITES: [Enfeite; 71] = [
    p(0, "fumaca", "Fumaça", 40, 0, "minecraft:smoke"),
    p(0, "chamas", "Pegadas de Fogo", 80, 2, "minecraft:flame"),
    p(0, "neve", "Neve Fina", 80, 2, "minecraft:snowflake"),
    p(0, "notas", "Bardo", 100, 3, "minecraft:note"),
    p(0, "cerejeira", "Pétalas", 150, 5, "minecraft:cherry_leaves"),
    p(0, "almas", "Fogo das Almas", 220, 8, "minecraft:soul_fire_flame"),
    p(0, "vagalumes", "Vaga-lumes", 90, 2, "minecraft:firefly"),
    p(0, "esmeraldas", "Pó de Esmeralda", 120, 4, "minecraft:happy_villager"),
    p(0, "polen", "Pólen Dourado", 140, 4, "minecraft:wax_on"),
    p(0, "portal", "Portal", 160, 6, "minecraft:portal"),
    p(0, "centelhas", "Centelhas", 180, 6, "minecraft:electric_spark"),
    p(0, "cobre", "Fogo Verde", 220, 8, "minecraft:copper_fire_flame"),
    p(0, "tinta", "Tinta de Luz", 260, 10, "minecraft:glow"),
    p(0, "vazio", "Passos do Vazio", 320, 12, "minecraft:reverse_portal"),
    p(0, "coracoes", "Corações", 0, 0, "minecraft:heart"),
    p(0, "estrelas", "Poeira de Estrelas", 0, 0, "minecraft:end_rod"),
    p(1, "encanto", "Runas", 120, 3, "minecraft:enchant"),
    p(1, "brasas", "Anel de Brasas", 200, 6, "minecraft:flame"),
    p(1, "faiscas", "Tempestade", 260, 9, "minecraft:electric_spark"),
    p(1, "sombra", "Sombra", 260, 9, "minecraft:squid_ink"),
    p(1, "cometas", "Cometas", 160, 4, "minecraft:end_rod"),
    p(1, "redemoinho", "Redemoinho de Fogo", 240, 8, "minecraft:flame"),
    p(1, "onda", "Onda de Luz", 280, 9, "minecraft:end_rod"),
    p(1, "invocacao", "Invocação", 340, 11, "minecraft:soul_fire_flame"),
    p(1, "tornado", "Tornado de Almas", 400, 13, "minecraft:soul_fire_flame"),
    p(1, "icosfera", "Esfera Estelar", 500, 15, "minecraft:end_rod"),
    p(1, "orbita", "Três Luas", 100, 2, "minecraft:glow"),
    p(1, "diadema", "Diadema de Chamas", 140, 4, "minecraft:flame"),
    p(1, "grilhoes", "Grilhões Verdes", 180, 6, "minecraft:copper_fire_flame"),
    p(1, "enxame", "Enxame de Vaga-lumes", 110, 3, "minecraft:firefly"),
    p(1, "petalas", "Chuva de Pétalas", 130, 4, "minecraft:cherry_leaves"),
    p(1, "nevoa", "Névoa de Neve", 150, 5, "minecraft:snowflake"),
    p(1, "guia", "Estrela-Guia", 170, 6, "minecraft:glow"),
    p(1, "festival", "Festival", 420, 13, "minecraft:firework"),
    p(1, "feixe", "Feixe Arcano", 260, 8, "minecraft:witch"),
    p(1, "casulo", "Casulo Elétrico", 300, 10, "minecraft:electric_spark"),
    p(1, "estouro", "Estouro", 360, 12, "minecraft:firework"),
    p(1, "borboleta", "Borboleta de Luz", 480, 14, "minecraft:end_rod"),
    p(1, "espirito", "Espíritos", 0, 0, "minecraft:soul_fire_flame"),
    p(1, "bencao", "Bênção Antiga", 0, 0, "minecraft:totem_of_undying"),
    p(2, "asas_fogo", "Asas de Fogo", 400, 10, ""),
    p(2, "asas_gelo", "Asas de Gelo", 400, 10, ""),
    p(2, "asas_raio", "Asas de Tempestade", 600, 14, ""),
    p(2, "asas_dragao", "Asas de Dragão", 900, 18, ""),
    p(2, "asas_anjo", "Asas de Luz", 0, 0, ""),
    p(2, "asas_reais", "Asas Reais", 0, 0, ""),
    // Ação: aparece na flecha, no golpe, no bloco quebrado, no abate e no teleporte.
    p(4, "acao_fogo", "Mão de Fogo", 200, 5, "minecraft:flame"),
    p(4, "acao_magia", "Mão Arcana", 240, 7, "minecraft:enchanted_hit"),
    p(4, "acao_luz", "Mão de Luz", 280, 9, "minecraft:end_rod"),
    p(4, "acao_alma", "Mão das Almas", 320, 11, "minecraft:soul_fire_flame"),
    p(4, "acao_trovao", "Mão do Trovão", 380, 13, "minecraft:electric_spark"),
    p(4, "acao_festa", "Mão da Festa", 0, 0, "minecraft:firework"),
    p(4, "acao_amor", "Mão do Coração", 0, 0, "minecraft:heart"),
    // Os modelos 3D das asas e destes ficam em formas.rs.
    p(3, "halo", "Halo", 80, 2, ""),
    p(3, "pulso", "Onda de Calor", 100, 3, ""),
    p(3, "dna", "Hélice Dupla", 150, 4, ""),
    p(3, "arcoiris", "Arco-íris", 180, 5, ""),
    p(3, "molecula", "Molécula", 200, 6, ""),
    p(3, "nuvem", "Nuvem de Chuva", 220, 7, ""),
    p(3, "raios", "Raios", 260, 8, ""),
    p(3, "runa", "Círculo Mágico", 280, 9, ""),
    p(3, "planetas", "Planetas", 300, 10, ""),
    p(3, "escudo", "Esfera de Energia", 320, 11, ""),
    p(3, "vortice", "Vórtice", 340, 12, ""),
    p(3, "aura_fogo", "Aura de Fogo", 360, 12, ""),
    p(3, "furia", "Raios da Fúria", 380, 13, ""),
    p(3, "correntes", "Correntes", 420, 14, ""),
    p(3, "serpente", "Dragão Serpente", 700, 16, ""),
    p(3, "coroa", "Coroa de Fogo", 0, 0, ""),
    p(3, "galaxia", "Galáxia", 0, 0, ""),
    p(3, "cubo", "Cubo de Luz", 0, 0, ""),
];
pub fn enfeite(chave: &str) -> Option<&'static Enfeite> {
    ENFEITES.iter().find(|e| e.chave == chave)
}

/// A roleta, na ordem das doze cores da roda. Os pesos somam 100 e aparecem no menu.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Premio {
    Coroas(u64),
    Material(usize, i32),
    Enfeite,
    Nada,
}
pub const GIRO: u64 = 15;
pub const RODA: [(Premio, u64); 12] = [
    (Premio::Coroas(200), 1), (Premio::Coroas(5), 15), (Premio::Material(0, 8), 12), (Premio::Coroas(10), 14),
    (Premio::Nada, 8), (Premio::Enfeite, 5), (Premio::Coroas(20), 9), (Premio::Material(1, 6), 10),
    (Premio::Nada, 7), (Premio::Coroas(60), 3), (Premio::Material(2, 4), 8), (Premio::Coroas(15), 8),
];
/// A casa da roda para um número de 0 a 99.
pub fn sorteada(mut n: u64) -> usize {
    for (i, (_, peso)) in RODA.iter().enumerate() {
        if n < *peso {
            return i;
        }
        n -= peso;
    }
    0
}
/// Em que casa a roda está depois de `t` de `total` tiques: gira rápido, freia e para em `alvo`.
pub fn casa_da_roda(alvo: usize, t: u64, total: u64) -> usize {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let passo = {
        let resta = 1.0 - (t.min(total) as f64 / total as f64);
        ((48 + alvo) as f64 * (1.0 - resta.powi(3))).round() as usize
    };
    passo % RODA.len()
}
/// A lâmpada de cada casa, a partir do centro do lobby.
pub fn lampada(i: usize) -> [i32; 3] {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let (x, y) = { let a = i as f64 * std::f64::consts::TAU / 12.0; ((a.sin() * 11.0).round() as i32, (a.cos() * 11.0).round() as i32) };
    [x, 16 + y, -84]
}
/// As plataformas da Corrida da Torre: o canto de cada uma, a partir do centro do lobby.
pub const SALTOS: usize = 31;
pub fn salto(i: usize) -> [i32; 3] {
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    { let a = i as f64 * 0.32; [(55.0 + a.cos() * 12.0).round() as i32, 1 + i as i32, (-55.0 + a.sin() * 12.0).round() as i32] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zonas_nao_se_misturam() {
        for (i, z) in ZONAS.iter().enumerate() {
            assert_eq!(em(z.entrada()), Some(i), "{}", z.nome);
            assert_eq!(em([z.entrada()[0], 64.0, z.entrada()[2]]), None, "o chão do mundo embaixo não é zona");
        }
        assert_eq!(em([0.0, 230.0, 0.0]), None);
    }

    #[test]
    fn roleta_paga_o_que_promete() {
        assert_eq!(RODA.iter().map(|r| r.1).sum::<u64>(), 100);
        for (i, (_, peso)) in RODA.iter().enumerate() {
            assert_eq!((0..100).filter(|n| sorteada(*n) == i).count() as u64, *peso);
            assert_eq!(casa_da_roda(i, 100, 100), i);
        }
        // Em média, a casa devolve menos coroas do que cobra: girar não fabrica dinheiro.
        let volta: u64 = RODA.iter().map(|(p, peso)| if let Premio::Coroas(c) = p { c * peso } else { 0 }).sum();
        assert!(volta < GIRO * 100, "{volta}");
    }

    #[test]
    fn evoluir_fica_mais_caro_e_nunca_pede_o_impossivel() {
        for n in 0..NIVEL_FINAL {
            let (item, quantos, coroas) = preco(n);
            assert!(quantos > 0 && quantos <= 64 && coroas > 0);
            // O material de cada faixa vem de uma área em que esse nível já entra.
            let area = MATERIAIS.iter().position(|m| m.0 == item).map_or(MASMORRA, |i| BOSQUE + i);
            assert!(ZONAS[area].nivel <= n, "nível {n} pede {item}");
        }
        assert!(ENFEITES.iter().all(|e| e.nivel <= NIVEL_FINAL && ENFEITES.iter().filter(|o| o.chave == e.chave).count() == 1));
    }

    #[test]
    fn saltos_sao_possiveis() {
        for i in 1..SALTOS {
            let (a, b) = (salto(i - 1), salto(i));
            // Plataformas de 2 blocos: o vão entre elas é a distância menos 2, e subindo 1 dá para pular até 3.
            let vao = |k: usize| f64::from(((a[k] - b[k]).abs() - 2).max(0));
            assert!(b[1] - a[1] == 1 && vao(0).hypot(vao(2)) <= 3.0, "salto {i}");
        }
    }
}
