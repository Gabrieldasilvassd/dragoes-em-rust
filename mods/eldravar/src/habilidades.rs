//! A árvore de habilidades: seis ramos de cinco degraus. Só contas; a tela e os efeitos ficam em `reino/arvore.rs`.

pub const CURA: usize = 0;
pub const MAGIA: usize = 1;
pub const ESPADA: usize = 2;
pub const ESCUDO: usize = 3;
pub const ARCO: usize = 4;
pub const FORCA: usize = 5;
pub const DEGRAUS: u8 = 5;

pub type Ramos = [u8; 6];
pub struct Ramo {
    pub chave: &'static str,
    pub nome: &'static str,
    pub cor: &'static str,
    pub icone: &'static str,
    /// Nome e efeito de cada degrau.
    pub degraus: [(&'static str, &'static str); 5],
}
pub const RAMOS: [Ramo; 6] = [
    Ramo { chave: "cura", nome: "Cura", cor: "green", icone: "minecraft:glistering_melon_slice", degraus: [
        ("Fôlego", "Recupera meio coração a cada 8 segundos."), ("Sangue Forte", "A cada 7 segundos."), ("Vigor", "A cada 6 segundos."), ("Renascer", "A cada 5 segundos."),
        ("Segunda Chance", "A cada 4 segundos. Com pouca vida, cura 4 corações na hora (uma vez por minuto)."),
    ] },
    Ramo { chave: "magia", nome: "Magia", cor: "light_purple", icone: "minecraft:blaze_rod", degraus: [
        ("Centelha", "Agache e use uma vara de blaze: raio mágico de 6 de dano, a cada 3 segundos."), ("Chama Viva", "8 de dano."), ("Toque de Gelo", "10 de dano e deixa o alvo lento."), ("Mente Clara", "12 de dano, a cada 2 segundos."),
        ("Tempestade Arcana", "14 de dano, e o golpe explode em quem estiver perto do alvo."),
    ] },
    Ramo { chave: "espada", nome: "Espada", cor: "red", icone: "minecraft:iron_sword", degraus: [
        ("Fio Afiado", "Com espada na mão: 6% mais dano."), ("Corte Firme", "12% mais dano."), ("Mão Leve", "18% mais dano e golpes mais rápidos."), ("Duelista", "24% mais dano."),
        ("Sede de Batalha", "30% mais dano, e cada golpe devolve um pouco de vida."),
    ] },
    Ramo { chave: "escudo", nome: "Escudo", cor: "blue", icone: "minecraft:shield", degraus: [
        ("Guarda", "Com escudo na mão: 2 de armadura a mais."), ("Pés no Chão", "4 de armadura e menos empurrão."), ("Muralha", "6 de armadura."), ("Baluarte", "8 de armadura."),
        ("Espinhos de Aço", "10 de armadura, e quem bate de perto se machuca."),
    ] },
    Ramo { chave: "arco", nome: "Arco e Flecha", cor: "yellow", icone: "minecraft:bow", degraus: [
        ("Mira", "Flechas com 10% mais dano."), ("Olho de Águia", "20% mais dano."), ("Ponta de Aço", "30% mais dano."), ("Caçada", "40% mais dano."),
        ("Flecha de Gelo", "50% mais dano, e a flecha deixa o alvo lento."),
    ] },
    Ramo { chave: "forca", nome: "Força", cor: "gold", icone: "minecraft:netherite_axe", degraus: [
        ("Braço Forte", "Meio ponto de dano com qualquer arma."), ("Impacto", "1 ponto de dano."), ("Fúria", "1,5 ponto de dano."), ("Golpe Pesado", "2 pontos de dano."),
        ("Força de Dragão", "3 pontos de dano."),
    ] },
];

/// O próximo degrau custa o número dele: o primeiro 1 ponto, o quinto 5.
pub fn gastos(r: &Ramos) -> u64 {
    r.iter().map(|n| u64::from(*n) * (u64::from(*n) + 1) / 2).sum()
}
/// Um ponto por nível de evolução e um por andar novo de dungeon.
pub fn ganhos(evolucao: usize, andares: u64) -> u64 {
    evolucao as u64 + andares
}
/// Sobe um degrau, se houver ponto.
pub fn subir(r: &mut Ramos, ramo: usize, ganhos: u64) -> Result<(), String> {
    let n = *r.get(ramo).ok_or("Esse ramo não existe.")?;
    if n >= DEGRAUS {
        return Err("Esse ramo já está completo.".into());
    }
    let (custo, livres) = (u64::from(n) + 1, ganhos.saturating_sub(gastos(r)));
    if livres < custo {
        return Err(format!("Custa {custo} pontos e você tem {livres}. Suba de nível em /evoluir ou vença andares novos nas dungeons."));
    }
    r[ramo] = n + 1;
    Ok(())
}
/// O nível de poder da telinha: evolução, degraus e andares vencidos.
pub fn poder(evolucao: usize, r: &Ramos, andares: u64) -> u64 {
    ganhos(evolucao, andares) + r.iter().map(|n| u64::from(*n)).sum::<u64>()
}

#[test]
fn arvore_cobra_degrau_a_degrau_e_nunca_fica_devendo() {
    let mut r = Ramos::default();
    assert!(subir(&mut r, CURA, 0).is_err());
    for _ in 0..DEGRAUS {
        subir(&mut r, CURA, 15).unwrap();
    }
    assert!((gastos(&r), subir(&mut r, CURA, 99).is_err(), subir(&mut r, MAGIA, 15).is_err()) == (15, true, true));
    assert!(subir(&mut r, 6, 99).is_err());
    // Tudo completo cabe no que se ganha jogando: 20 níveis e 80 andares.
    assert!(gastos(&[DEGRAUS; 6]) <= ganhos(20, 80));
    assert_eq!(poder(3, &[1, 0, 2, 0, 0, 0], 4), 10);
}
