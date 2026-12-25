//! As torres: vinte andares, quatro temas. Plantas, monstros, chefes, cartas e prêmios, tudo em contas, sem mundo aqui.
//! As plantas vêm de `arte/plantas.py`, a mesma que `arte/torres.py` desenha. O jogo em si fica em `reino/torre.rs`.
use std::sync::LazyLock;

use serde::Deserialize;

pub const ANDARES: usize = 20;
/// Do piso de um andar ao piso do seguinte.
pub const ALTURA: i32 = 11;
/// Do marco (que fica 13 acima do mar) ao piso do primeiro andar.
pub const BASE: i32 = -9;
/// Até onde vai o que é da torre: a ilha inteira, e não só a parede.
pub const RAIO: f64 = 108.0;
/// Parede de fora, por dentro: o anel da escada termina aqui.
pub const PAREDE: f64 = 57.5;

#[derive(Deserialize)]
pub struct Segredo {
    pub bau: [i32; 2],
    pub parede: Vec<[i32; 2]>,
}
#[derive(Deserialize)]
pub struct Planta {
    pub arena: i32,
    pub entrada: [i32; 2],
    /// Centro e meia largura de cada sala de selo.
    pub salas: Vec<[i32; 3]>,
    pub portas: Vec<[i32; 2]>,
    pub grade: Vec<[i32; 2]>,
    pub baus: Vec<[i32; 2]>,
    pub segredos: Vec<Segredo>,
    pub armadilhas: Vec<[i32; 2]>,
    pub corredor: Vec<[i32; 2]>,
}
pub static PLANTAS: LazyLock<Vec<Planta>> = LazyLock::new(|| serde_json::from_str(include_str!("torres.json")).expect("plantas geradas por plantas.py"));

/// Ataques dos chefes. Os oito primeiros e a Lâmina seguem os tempos e alcances de Bosses of Mass Destruction (LGPL-3.0).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Golpe {
    /// Explosão em volta do chefe.
    Estouro,
    /// Fila de rachaduras na direção do alvo.
    Onda,
    /// Três espinhos seguidos onde a pessoa estiver.
    Cacada,
    /// O chefe cai do alto em cima do alvo.
    Queda,
    /// Leque de projéteis.
    Salva,
    /// Um só, enorme.
    Cometa,
    /// Avança em linha reta.
    Investida,
    /// Feixe contínuo que persegue.
    Raio,
    /// Escuridão para todos.
    Cegueira,
    /// Anéis que crescem no chão: dá para pular.
    Aneis,
    /// Esporos venenosos espalhados.
    Esporos,
    /// Corte que atravessa a arena.
    Lamina,
    Capangas,
    /// Some e aparece longe.
    Sumico,
}
use Golpe::{Aneis, Capangas, Cacada, Cegueira, Cometa, Esporos, Estouro, Investida, Lamina, Onda, Queda, Raio, Salva, Sumico};

pub struct Rei {
    pub nome: &'static str,
    /// Item cujo modelo animado o mod do jogo desenha.
    pub modelo: &'static str,
    pub escala: f32,
    /// Largura do corpo que apanha, em vezes o de um devastador.
    pub corpo: f64,
    /// Blocos por tique; zero não sai do lugar.
    pub passo: f64,
    pub golpes: &'static [Golpe],
    /// Animação de cada ataque, na ordem de `golpes`.
    pub clipes: &'static [&'static str],
}
pub struct Lenda {
    pub item: &'static str,
    pub nome: &'static str,
    pub lema: &'static str,
    pub encantos: &'static [(&'static str, i32)],
}
/// Tipo, nome, vida e ataque no primeiro andar.
pub type Monstro = (&'static str, &'static str, u16, u8);
pub struct Tema {
    pub chave: &'static str,
    pub nome: &'static str,
    pub selo: &'static str,
    pub falsa: &'static str,
    pub particula: &'static str,
    pub monstros: [Monstro; 5],
    pub chefes: [(&'static str, &'static str, f64); 4],
    pub menores: [Golpe; 4],
    pub rei: Rei,
    pub lendas: [Lenda; 4],
    pub ovos: [&'static str; 2],
}
const fn l(item: &'static str, nome: &'static str, lema: &'static str, encantos: &'static [(&'static str, i32)]) -> Lenda {
    Lenda { item, nome, lema, encantos }
}
pub static TEMAS: [Tema; 4] = [
    Tema {
        chave: "gelo", nome: "Torre de Hrimgar", selo: "minecraft:lapis_block", falsa: "minecraft:cracked_stone_bricks", particula: "minecraft:snowflake",
        monstros: [("zombie", "Servo Congelado", 20, 4), ("stray", "Arqueiro da Geada", 18, 3), ("spider", "Aranha da Neve", 16, 4), ("vindicator", "Carrasco do Gelo", 24, 6), ("wither_skeleton", "Cavaleiro da Nevasca", 30, 6)],
        chefes: [("zombie", "Skadi, a Primeira Guarda", 1.7), ("stray", "Ymir, o Arco de Gelo", 1.8), ("vindicator", "Bjorn Meia-Noite", 1.7), ("wither_skeleton", "Hel, a Pálida", 1.6)],
        menores: [Cacada, Salva, Aneis, Estouro],
        rei: Rei { nome: "Hrimgar, o Rei Congelado", modelo: "eldravar:chefe_lich", escala: 1.0, corpo: 0.8, passo: 0.10, golpes: &[Salva, Cometa, Capangas, Sumico, Aneis], clipes: &["summon_missiles", "summon_fireball", "summon_minions", "teleport", "rage_mode"] },
        lendas: [
            l("minecraft:netherite_helmet", "Coroa de Hrimgar", "Quem a usa não sente frio, nem medo.", &[("protection", 5), ("respiration", 3), ("aqua_affinity", 1), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_sword", "Presa do Inverno", "Corta o ar antes de cortar a carne.", &[("sharpness", 6), ("looting", 3), ("sweeping_edge", 3), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:bow", "Sopro da Geada", "A corda canta quando neva.", &[("power", 7), ("punch", 2), ("infinity", 1), ("unbreaking", 4)]),
            l("minecraft:netherite_sword", "Hrimfang, a Última Neve", "Só quatro reis a empunharam. Nenhum a devolveu.", &[("sharpness", 8), ("looting", 5), ("sweeping_edge", 4), ("knockback", 2), ("unbreaking", 6), ("mending", 1)]),
        ],
        ovos: ["trovaal:ovo_gelo", "trovaal:ovo_trovaal"],
    },
    Tema {
        chave: "sol", nome: "Torre do Sol Caído", selo: "minecraft:gold_block", falsa: "minecraft:chiseled_red_sandstone", particula: "minecraft:wax_on",
        monstros: [("husk", "Peregrino Seco", 22, 4), ("skeleton", "Arqueiro do Sol", 18, 3), ("cave_spider", "Escorpião das Tumbas", 14, 3), ("pillager", "Saqueador do Templo", 24, 5), ("blaze", "Fagulha do Sol", 26, 6)],
        chefes: [("husk", "Nefer, o Porteiro", 1.8), ("skeleton", "Atum, o Olho Aceso", 1.8), ("vindicator", "Sekhem, a Lâmina do Templo", 1.7), ("blaze", "Ra-Him, a Brasa Viva", 1.8)],
        menores: [Onda, Cacada, Estouro, Queda],
        rei: Rei { nome: "O Monólito do Sol Caído", modelo: "eldravar:chefe_obelisco", escala: 1.15, corpo: 1.3, passo: 0.0, golpes: &[Estouro, Onda, Cacada, Queda, Capangas], clipes: &["summon"; 5] },
        lendas: [
            l("minecraft:netherite_chestplate", "Peitoral do Meio-Dia", "Brilha mesmo no fundo da terra.", &[("protection", 5), ("thorns", 3), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_axe", "Machado do Eclipse", "Um golpe, uma sombra a menos.", &[("sharpness", 6), ("efficiency", 5), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:crossbow", "Voz de Rá", "Três flechas saem, uma ordem se cumpre.", &[("quick_charge", 4), ("multishot", 1), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_sword", "Solaris, a Lâmina que Amanhece", "Forjada com o último raio antes da queda.", &[("sharpness", 8), ("fire_aspect", 3), ("looting", 5), ("sweeping_edge", 4), ("unbreaking", 6), ("mending", 1)]),
        ],
        ovos: ["trovaal:ovo_raio", "trovaal:ovo_trovaal"],
    },
    Tema {
        chave: "forja", nome: "Torre de Vulkar", selo: "minecraft:redstone_block", falsa: "minecraft:gilded_blackstone", particula: "minecraft:flame",
        monstros: [("zombie", "Mineiro Queimado", 22, 4), ("magma_cube", "Gota da Forja", 16, 4), ("skeleton", "Vigia de Cinza", 18, 3), ("wither_skeleton", "Ferreiro Morto", 28, 6), ("blaze", "Sopro do Fole", 28, 6)],
        chefes: [("zombie", "Brokk, o Primeiro Martelo", 1.8), ("wither_skeleton", "Sindri, o Aprendiz", 1.6), ("blaze", "Surt, a Boca da Fornalha", 1.8), ("vindicator", "Durin Quebra-Aço", 1.8)],
        menores: [Estouro, Onda, Cacada, Investida],
        rei: Rei { nome: "Vulkar, o Punho da Forja", modelo: "eldravar:chefe_manopla", escala: 1.1, corpo: 1.3, passo: 0.13, golpes: &[Investida, Raio, Estouro, Cegueira, Capangas], clipes: &["punch_start", "laser_eye_start", "swirl_punch", "cast", "cast"] },
        lendas: [
            l("minecraft:netherite_boots", "Passos de Vulkar", "A lava abre caminho para eles.", &[("protection", 5), ("feather_falling", 5), ("depth_strider", 3), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_pickaxe", "Quebra-Montanha", "A montanha não reclamou. Não deu tempo.", &[("efficiency", 7), ("fortune", 4), ("unbreaking", 5), ("mending", 1)]),
            l("minecraft:mace", "Martelo do Primeiro Ferreiro", "Quanto mais alto o salto, mais curta a luta.", &[("density", 6), ("wind_burst", 2), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_axe", "Vulkaris, a Fome da Forja", "Ainda está quente. Sempre estará.", &[("sharpness", 8), ("fire_aspect", 3), ("looting", 4), ("efficiency", 6), ("unbreaking", 6), ("mending", 1)]),
        ],
        ovos: ["trovaal:ovo_fogo", "trovaal:ovo_trovaal"],
    },
    Tema {
        chave: "necropole", nome: "Torre de Morwen", selo: "minecraft:amethyst_block", falsa: "minecraft:chiseled_deepslate", particula: "minecraft:soul",
        monstros: [("skeleton", "Ossos sem Nome", 18, 3), ("zombie", "Enterrado Vivo", 22, 4), ("cave_spider", "Viúva da Cripta", 14, 3), ("bogged", "Arqueiro do Lodo", 22, 4), ("wither_skeleton", "Guarda de Morwen", 30, 6)],
        chefes: [("skeleton", "Orfeu, o Coveiro", 1.8), ("bogged", "Lethe, a que Esquece", 1.8), ("zombie", "Caronte sem Barco", 1.9), ("wither_skeleton", "Nyx, o Véu", 1.7)],
        menores: [Cacada, Esporos, Aneis, Capangas],
        rei: Rei { nome: "Morwen, a Flor do Vazio", modelo: "eldravar:chefe_flor", escala: 0.6, corpo: 1.3, passo: 0.0, golpes: &[Cacada, Aneis, Esporos, Lamina, Capangas], clipes: &["spike", "spike_wave", "spore", "leaf_blade", "blossom"] },
        lendas: [
            l("minecraft:netherite_leggings", "Grevas do Coveiro", "Já andaram mais debaixo da terra que em cima.", &[("protection", 5), ("swift_sneak", 3), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_sword", "Sussurro de Morwen", "Ela diz o nome de quem vai cair.", &[("sharpness", 5), ("smite", 6), ("looting", 4), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:trident", "Ferrão do Vazio", "Sempre volta. Nem sempre sozinho.", &[("impaling", 6), ("loyalty", 3), ("channeling", 1), ("unbreaking", 4), ("mending", 1)]),
            l("minecraft:netherite_chestplate", "Manto da Rainha Morta", "Foi costurado para um corpo que não morre.", &[("protection", 7), ("thorns", 4), ("unbreaking", 6), ("mending", 1)]),
        ],
        ovos: ["trovaal:ovo_trovaal", "trovaal:ovo_gelo"],
    },
];

/// O que muda em cada andar, para nenhum ser igual ao outro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Regra {
    Calmo,
    Enxame,
    Nevoa,
    Meteoros,
    Elite,
}
pub fn regra(n: usize) -> Regra {
    if n < 3 || n % 5 == 0 { Regra::Calmo } else { [Regra::Enxame, Regra::Nevoa, Regra::Meteoros, Regra::Elite][(n / 5 + n) % 4] }
}
impl Regra {
    pub fn aviso(self) -> &'static str {
        match self {
            Self::Calmo => "",
            Self::Enxame => "Enxame: eles vêm em bando, porém mais fracos.",
            Self::Nevoa => "Névoa: a luz some de tempos em tempos.",
            Self::Meteoros => "Teto instável: saia de cima dos círculos no chão.",
            Self::Elite => "Elite: poucos, mas cada um vale por três.",
        }
    }
}
pub fn e_rei(n: usize) -> bool {
    n % 5 == 0
}
/// Vida e ataque de um monstro no andar `n`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
pub fn forca((_, _, vida, ataque): Monstro, n: usize, elite: bool) -> (u16, u8) {
    let passo = n.saturating_sub(1) as f64;
    let peso = match (regra(n), elite) { (_, true) => 2.2, (Regra::Enxame, _) => 0.6, _ => 1.0 };
    ((f64::from(vida) * (1.0 + 0.2 * passo) * peso).round() as u16, (f64::from(ataque) + 0.8 * passo + if elite { 2.0 } else { 0.0 }).round() as u8)
}
/// Quantas vagas de monstros tem cada sala e quantos vêm em cada uma.
pub fn vagas(n: usize, gente: usize) -> (u8, usize) {
    let base = 4 + n / 4 + 2 * gente.saturating_sub(1);
    (if n < 8 { 2 } else { 3 }, match regra(n) { Regra::Enxame => base * 8 / 5, Regra::Elite => base / 2 + 1, _ => base }.min(18))
}
/// Vida, armadura e ataque do chefe. A vida para em 1024, o máximo do jogo: dali em diante quem cresce é a armadura.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
pub fn chefe(n: usize, gente: usize) -> (u16, f64, f32) {
    let vida = (if e_rei(n) { 160 + 60 * n } else { 70 + 32 * n }) as f64 * (1.0 + 0.6 * gente.saturating_sub(1) as f64);
    (vida.min(1024.0) as u16, (4.0 + 0.5 * n as f64 + (vida / 1024.0 - 1.0).max(0.0) * 8.0).min(28.0), 6.0 + 1.5 * n as f32)
}
/// Os dois golpes do guardião de um andar comum, sempre diferentes entre si.
pub fn menores(n: usize) -> [usize; 2] {
    [(n - 1) % 4, (n + n / 5 % 3) % 4]
}
#[test]
fn golpes_de_todo_andar() {
    for t in &TEMAS {
        for n in 1..=ANDARES {
            let [a, b] = menores(n);
            assert!(a != b && a < t.menores.len() && b < t.menores.len(), "{n}");
            assert!((e_rei(n) || (n - 1) % 5 < t.chefes.len()) && t.rei.golpes.len() == t.rei.clipes.len() && t.rei.golpes.len() >= 2);
        }
    }
}
/// Tiques entre um ataque e o próximo; `fase` vai de 0 a 2 conforme a vida cai.
pub fn descanso(n: usize, fase: u8) -> u64 {
    (90 - 2 * n as u64 - 14 * u64::from(fase)).max(24)
}

/// Cartas: chave, nome, efeito de cada cópia, ícone e quantas dá para juntar.
pub const CARTAS: [(&str, &str, &str, u8); 14] = [
    ("forca", "Força", "+12% de dano", 5),
    ("vida", "Vigor", "+4 de vida", 5),
    ("ferro", "Pele de Ferro", "+3 de armadura", 5),
    ("passo", "Passo Leve", "+7% de velocidade", 4),
    ("sangue", "Vampiro", "Golpes curam 6% do dano", 4),
    ("espinho", "Espinhos", "Quem bate leva 3 de dano", 4),
    ("critico", "Crítico", "+12% de chance de golpe dobrado", 5),
    ("cura", "Regeneração", "Recupera 1 de vida a cada 4 s", 3),
    ("carrasco", "Carrasco", "+20% de dano em chefes", 4),
    ("fenix", "Fênix", "Levanta uma vez, sem sacrifício", 2),
    ("ganancia", "Ganância", "+1 item em cada baú", 3),
    ("explosao", "Explosão", "Quem você derruba explode", 4),
    ("maos", "Mãos Rápidas", "+10% de velocidade de ataque", 4),
    ("geada", "Toque Gelado", "Golpes deixam lento", 1),
];
pub const FORCA: usize = 0;
pub const VIDA: usize = 1;
pub const FERRO: usize = 2;
pub const PASSO: usize = 3;
pub const SANGUE: usize = 4;
pub const ESPINHO: usize = 5;
pub const CRITICO: usize = 6;
pub const CURA: usize = 7;
pub const CARRASCO: usize = 8;
pub const FENIX: usize = 9;
pub const GANANCIA: usize = 10;
pub const EXPLOSAO: usize = 11;
pub const MAOS: usize = 12;
pub const GEADA: usize = 13;
pub type Mao = [u8; 14];

/// Três cartas diferentes que ainda cabem na mão.
pub fn oferecer(mao: &Mao, mut sorte: impl FnMut(u64) -> u64) -> [u8; 3] {
    let mut livres: Vec<u8> = (0u8..).zip(CARTAS.iter().zip(mao)).filter(|(_, (c, n))| **n < c.3).map(|(i, _)| i).collect();
    std::array::from_fn(|_| if livres.is_empty() { 0 } else { livres.swap_remove(usize::try_from(sorte(livres.len() as u64)).unwrap_or(0)) })
}

/// Quanto do golpe chega de verdade, na conta do jogo: armadura, resistência dela e encantos de proteção.
pub fn dano_final(tipo: &str, bruto: f32, armadura: f64, dureza: f64, protecao: i32) -> f32 {
    let tipo = tipo.trim_start_matches("minecraft:");
    let direto = matches!(tipo, "magic" | "indirect_magic" | "wither" | "on_fire" | "fall" | "drown" | "starve" | "in_wall" | "cramming" | "generic" | "freeze" | "sonic_boom");
    let g = f64::from(bruto);
    let passou = if direto { g } else { g * (1.0 - (armadura / 5.0).max(armadura - 4.0 * g / (dureza + 8.0)).min(20.0) / 25.0) };
    #[allow(clippy::cast_possible_truncation)]
    { (passou * (1.0 - f64::from(protecao.clamp(0, 20)) / 25.0)) as f32 }
}

/// Faixa de raridade do andar: 0 comum, 1 rara, 2 épica, 3 lendária.
pub fn faixa(n: usize) -> usize {
    (n.saturating_sub(1) / 5).min(3)
}
pub const RARIDADE: [(&str, &str); 4] = [("Comum", "white"), ("Raro", "aqua"), ("Épico", "light_purple"), ("Lendário", "gold")];
pub enum Achado {
    /// Item simples, de um a um limite.
    Pilha(&'static str, u64, u64),
    /// Peça encantada: material, com encantos do nível dado.
    Peca(&'static str, i32),
    Ovo,
    Lenda,
    Coroas(u64, u64),
}
use Achado::{Coroas, Lenda as Lendaria, Ovo, Peca, Pilha};
/// O que pode sair em cada faixa, com o peso de cada coisa.
pub static SAQUE: [&[(u64, Achado)]; 4] = [
    &[(18, Coroas(3, 8)), (14, Pilha("minecraft:arrow", 8, 24)), (12, Pilha("minecraft:cooked_beef", 4, 10)), (10, Pilha("minecraft:golden_apple", 1, 2)), (8, Pilha("minecraft:iron_ingot", 4, 10)), (8, Pilha("eldravar:casca_ancestral", 2, 5)), (18, Peca("iron", 2)), (6, Peca("diamond", 1)), (3, Pilha("minecraft:experience_bottle", 6, 14)), (2, Ovo)],
    &[(14, Coroas(8, 18)), (12, Pilha("minecraft:golden_apple", 2, 4)), (10, Pilha("minecraft:diamond", 1, 4)), (9, Pilha("eldravar:osso_maldito", 3, 6)), (8, Pilha("minecraft:spectral_arrow", 12, 32)), (24, Peca("diamond", 3)), (8, Pilha("trovaal:osso", 2, 5)), (6, Peca("netherite", 1)), (4, Ovo), (3, Pilha("minecraft:totem_of_undying", 1, 1))],
    &[(12, Coroas(18, 35)), (10, Pilha("minecraft:diamond", 3, 8)), (9, Pilha("eldravar:brasa_viva", 4, 8)), (9, Pilha("minecraft:golden_apple", 3, 6)), (24, Peca("netherite", 4)), (10, Peca("diamond", 5)), (6, Pilha("minecraft:totem_of_undying", 1, 1)), (6, Pilha("minecraft:netherite_ingot", 1, 2)), (6, Pilha("eldravar:coracao_do_dragao", 1, 1)), (6, Ovo), (2, Lendaria)],
    &[(10, Coroas(35, 70)), (8, Pilha("minecraft:netherite_ingot", 1, 3)), (8, Pilha("minecraft:enchanted_golden_apple", 1, 2)), (9, Pilha("eldravar:coracao_do_dragao", 1, 3)), (28, Peca("netherite", 5)), (9, Pilha("minecraft:totem_of_undying", 1, 2)), (9, Ovo), (12, Lendaria), (4, Pilha("minecraft:nether_star", 1, 1))],
];
pub fn sortear(faixa: usize, numero: u64) -> &'static Achado {
    let lista = SAQUE[faixa.min(3)];
    let mut resto = numero % lista.iter().map(|a| a.0).sum::<u64>();
    for (peso, a) in lista {
        if resto < *peso {
            return a;
        }
        resto -= peso;
    }
    &lista[0].1
}

/// Rumo e distância, para os boatos: só oito direções e a distância arredondada.
pub fn rumo(de: [f64; 2], para: [f64; 2]) -> String {
    let (dx, dz) = (para[0] - de[0], para[1] - de[1]);
    let nomes = ["leste", "sudeste", "sul", "sudoeste", "oeste", "noroeste", "norte", "nordeste"];
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (i, longe) = ((dz.atan2(dx) / std::f64::consts::FRAC_PI_4).round().rem_euclid(8.0) as usize, (dx.hypot(dz) / 100.0).round() as i64 * 100);
    format!("a uns {} blocos, no rumo {}", longe.max(100), nomes[i % 8])
}

#[test]
fn torres_tem_vinte_plantas_que_ficam_mais_dificeis() {
    assert_eq!(PLANTAS.len(), ANDARES);
    for (i, p) in PLANTAS.iter().enumerate() {
        assert!(p.salas.len() >= 3 && p.baus.len() >= 5 && p.segredos.len() == 2 && p.corredor.len() > 10 && !p.portas.is_empty() && !p.armadilhas.is_empty(), "andar {}", i + 1);
        assert_eq!(p.grade.is_empty(), i + 1 == ANDARES);
        // Nenhum monstro solto nasce dentro da arena nem de uma sala.
        assert!(p.corredor.iter().all(|c| f64::from(c[0]).hypot(f64::from(c[1])) > f64::from(p.arena) && p.salas.iter().all(|s| (c[0] - s[0]).abs() > s[2] || (c[1] - s[1]).abs() > s[2])));
    }
    for t in &TEMAS {
        assert_eq!(t.rei.golpes.len(), t.rei.clipes.len());
        for n in 2..=ANDARES {
            let (a, b) = (forca(t.monstros[0], n - 1, true), forca(t.monstros[0], n, true));
            assert!(a.0 < b.0 && a.1 <= b.1);
        }
    }
    for n in 1..=ANDARES {
        assert!(chefe(n, 1).0 <= 1024 && chefe(n, 5).0 <= 1024 && chefe(n, 5).1 <= 28.0);
        assert!(descanso(n, 2) < descanso(n, 0) && vagas(n, 9).1 <= 18);
    }
    assert!(chefe(20, 1).0 > chefe(5, 1).0 && chefe(5, 1).0 > chefe(4, 1).0);
}
#[test]
fn cartas_saque_e_golpe_final() {
    let mut mao = Mao::default();
    let tres = oferecer(&mao, |n| n - 1);
    assert!(tres[0] != tres[1] && tres[1] != tres[2] && tres[0] != tres[2]);
    mao[FENIX] = CARTAS[FENIX].3;
    for k in 0..50 {
        assert!(!oferecer(&mao, |n| k % n).contains(&9));
    }
    // Toda faixa alcança o primeiro e o último prêmio, e só a mais alta e a épica dão lenda.
    for (f, s) in SAQUE.iter().enumerate() {
        let total: u64 = s.iter().map(|a| a.0).sum();
        assert_eq!((0..total).any(|k| matches!(sortear(f, k), Lendaria)), f >= 2);
    }
    // Contas conhecidas do jogo: diamante completo (20 de armadura, 8 de dureza) contra 10 de dano.
    assert!((dano_final("minecraft:mob_attack", 10.0, 20.0, 8.0, 0) - 3.0).abs() < 0.01);
    assert!((dano_final("mob_attack", 10.0, 0.0, 0.0, 0) - 10.0).abs() < 0.01);
    assert!((dano_final("magic", 10.0, 20.0, 8.0, 10) - 6.0).abs() < 0.01);
    assert_eq!(rumo([0.0, 0.0], [0.0, -930.0]), "a uns 900 blocos, no rumo norte");
}
