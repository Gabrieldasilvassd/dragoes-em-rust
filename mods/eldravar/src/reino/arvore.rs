//! A árvore de habilidades no jogo: a tela, a compra dos degraus e o que cada um faz. As contas ficam em `habilidades.rs`.
use super::*;
use super::loja::{self, item};
use crate::habilidades::{self as hab, ARCO, CURA, DEGRAUS, ESCUDO, ESPADA, FORCA, MAGIA, RAMOS, Ramos};
use moddedmc_api::{equipment::{self, Equipment}, mobs::{AttributeModifiers, AttributeOperation}};

static EXTRA: OnceLock<(Equipment, AttributeModifiers)> = OnceLock::new();
/// Lidos do registro de tempos em tempos, para não abrir os dados a cada golpe.
static TEM: Mutex<BTreeMap<Id, Ramos>> = Mutex::new(BTreeMap::new());
static ESPERA: Mutex<BTreeMap<(Id, usize), u64>> = Mutex::new(BTreeMap::new());
/// Dano extra a aplicar depois do golpe que o causou: dimensão, alvo, autor, tipo e quanto.
static GOLPES: Mutex<Vec<(String, i32, i32, &'static str, f32)>> = Mutex::new(Vec::new());
static APLICANDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Primeiro número dos botões desta tela, que usa a mesma janela da loja.
pub(super) const BOTAO: u64 = 4000;
const COLUNAS: [usize; 6] = [1, 2, 3, 5, 6, 7];

pub(super) fn start() -> Result<(), InterfaceUnavailable> {
    let e = equipment::require()?;
    e.require_living_hands()?;
    let _ = EXTRA.set((e, mobs::require_attribute_modifiers()?));
    Ok(())
}
fn ramos(id: &str) -> Ramos {
    tranca(&TEM).get(id).copied().unwrap_or_default()
}
fn ler(world: World<'_>, id: &str) {
    if let Ok(r) = ver(world, |d| d.contas.get(id).map(|c| c.habilidades).unwrap_or_default()) {
        tranca(&TEM).insert(id.into(), r);
    }
}
/// Verdadeiro uma vez a cada `tiques` para essa pessoa e esse ramo.
fn pronto(id: &str, ramo: usize, tiques: u64) -> bool {
    let agora = TIQUE.load(std::sync::atomic::Ordering::Relaxed);
    let mut m = tranca(&ESPERA);
    m.retain(|_, t| *t > agora);
    let livre = !m.contains_key(&(id.to_string(), ramo));
    if livre {
        m.insert((id.into(), ramo), agora + tiques);
    }
    livre
}
fn na_mao(e: Entity<'_>, principal: bool) -> String {
    EXTRA.get().and_then(|x| x.0.living_held_item(e, principal)).unwrap_or_default()
}
fn espada(item: &str) -> bool {
    item.ends_with("_sword") || item.contains("espada") || item.contains("lamina")
}
fn escudo(e: Entity<'_>) -> bool {
    [true, false].iter().any(|m| na_mao(e, *m).ends_with("shield"))
}

pub(super) fn comando(world: World<'_>, q: &Quem<'_>, sub: &str, args: &[&str]) -> Res {
    if sub == "melhorar" {
        let qual = args.first().copied().unwrap_or_default();
        let n = RAMOS.iter().position(|r| r.chave == qual).ok_or("Ramos: cura, magia, espada, escudo, arco, forca.")?;
        let texto = mudar(world, |d| {
            let c = d.conta(&q.id);
            let ganhos = hab::ganhos(c.evolucao, c.andares());
            hab::subir(&mut c.habilidades, n, ganhos)?;
            let i = usize::from(c.habilidades[n]) - 1;
            Ok(format!("§6{}: {}!§r {}", RAMOS[n].nome, RAMOS[n].degraus[i].0, RAMOS[n].degraus[i].1))
        })?;
        ler(world, &q.id);
        return Ok(texto);
    }
    abrir(world, &q.player, &q.id)
}

/// Seis galhos, dos quais se sobe de baixo para cima, com o tronco no meio.
pub(super) fn abrir(world: World<'_>, player: &Player<'_>, id: &str) -> Res {
    let (r, ganhos, poder) = ver(world, |d| d.contas.get(id).map_or((Ramos::default(), 0, 0), |c| (c.habilidades, hab::ganhos(c.evolucao, c.andares()), hab::poder(c.evolucao, &c.habilidades, c.andares()))))?;
    let livres = ganhos.saturating_sub(hab::gastos(&r));
    let mut casas: loja::Casas = (0..54).map(|i| (i, (None, item("minecraft:black_stained_glass_pane", " ", "white", &[], false)))).collect();
    for h in 1..5 {
        casas.insert(4 + 9 * h, (None, item("minecraft:stripped_dark_oak_log", "Árvore de Habilidades", "gold", &[("Suba cada galho de baixo para cima.".into(), "gray")], false)));
    }
    casas.insert(4, (None, item("minecraft:nether_star", &format!("Poder {poder}"), "gold", &[("Evolução, habilidades e andares de dungeon.".into(), "gray")], false)));
    casas.insert(49, (None, item("minecraft:experience_bottle", &format!("Você tem {livres} pontos"), "aqua", &[
        ("1 ponto por nível em /evoluir.".into(), "gray"), ("1 ponto por andar novo de cada dungeon.".into(), "gray"), ("O degrau 1 custa 1 ponto, o 5 custa 5.".into(), "gray"),
    ], false)));
    for (i, (ramo, coluna)) in RAMOS.iter().zip(COLUNAS).enumerate() {
        let tem = r[i];
        casas.insert(45 + coluna, (None, item(ramo.icone, ramo.nome, ramo.cor, &[(format!("Degrau {tem} de {DEGRAUS}"), "gray")], false)));
        for (g, (nome, faz)) in (1..=DEGRAUS).zip(ramo.degraus) {
            let casa = coluna + 9 * usize::from(DEGRAUS - g);
            let linhas = |estado: String, cor| [(faz.to_string(), "gray"), (estado, cor)];
            let botao = BOTAO + 10 * i as u64;
            casas.insert(casa, if g <= tem {
                (None, item(ramo.icone, nome, ramo.cor, &linhas("Aprendido".into(), "green"), true))
            } else if g == tem + 1 && livres >= u64::from(g) {
                (Some(botao), item("minecraft:lime_dye", nome, "white", &linhas(format!("Clique para aprender: {g} pontos"), "green"), false))
            } else if g == tem + 1 {
                (Some(botao), item("minecraft:yellow_dye", nome, "white", &linhas(format!("Custa {g} pontos e você tem {livres}"), "red"), false))
            } else {
                (None, item("minecraft:gray_dye", nome, "dark_gray", &linhas(format!("Aprenda antes o degrau {}", g - 1), "red"), false))
            });
        }
    }
    loja::tela(world, player, id, "Árvore de Habilidades", 54, casas)
}

/// A cada 10 tiques: o que vale enquanto a pessoa está no jogo.
fn valer(api: &Api, world: World<'_>, e: Entity<'_>, id: &str, tick: u64) {
    if tick % 100 == 0 || !tranca(&TEM).contains_key(id) {
        ler(world, id);
    }
    let (Some((_, forca)), r) = (EXTRA.get(), ramos(id)) else { return };
    let [n_espada, n_escudo, n_forca] = [ESPADA, ESCUDO, FORCA].map(|i| f64::from(r[i]));
    let (com_espada, com_escudo) = (r[ESPADA] > 0 && espada(&na_mao(e, true)), r[ESCUDO] > 0 && escudo(e));
    let se = |vale: bool, n: f64| if vale { n } else { 0.0 };
    for (atributo, chave, n, conta) in [
        ("minecraft:attack_damage", "eldravar:espada", se(com_espada, 0.06 * n_espada), AttributeOperation::AddMultipliedTotal),
        ("minecraft:attack_speed", "eldravar:espada", se(com_espada && r[ESPADA] >= 3, 0.15), AttributeOperation::AddMultipliedTotal),
        ("minecraft:armor", "eldravar:escudo", se(com_escudo, 2.0 * n_escudo), AttributeOperation::AddValue),
        ("minecraft:knockback_resistance", "eldravar:escudo", se(com_escudo && r[ESCUDO] >= 2, 0.4), AttributeOperation::AddValue),
        ("minecraft:attack_damage", "eldravar:forca", se(true, if r[FORCA] == DEGRAUS { 3.0 } else { 0.5 * n_forca }), AttributeOperation::AddValue),
    ] {
        forca.set(e, atributo, chave, n, conta, false);
    }
    let n = u64::from(r[CURA]);
    if n > 0 {
        if tick % (20 * (9 - n)) == 0 {
            api.mobs.heal(e, 1.0);
        }
        if n == 5 && api.mobs.health(e).is_some_and(|(vida, _)| vida > 0.0 && vida <= 6.0) && pronto(id, CURA, 1200) {
            api.mobs.heal(e, 8.0);
            api.mobs.message(e, "§aSegunda Chance!", true);
        }
    }
}

/// Dano que vale no próximo tique, fora do golpe que o causou.
pub(super) fn agendar(world: World<'_>, alvo: i32, autor: i32, tipo: &'static str, dano: f32) {
    tranca(&GOLPES).push((world.dimension_id().unwrap_or_default().into(), alvo, autor, tipo, dano));
}

/// O golpe já valeu: o que as habilidades dos dois lados acrescentam.
pub(super) fn acertou(api: &Api, world: World<'_>, vitima: Entity<'_>, autor: i32, tipo: &str, bruto: f32, dano: f32) {
    if APLICANDO.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    super::aventura::torre::acertou(api, world, vitima, autor, tipo, bruto, dano);
    let Some((id, arma)) = api.entities.with_entity(world, autor, |a| Some((hex(api.mobs.uuid(a)?), na_mao(a, true)))).flatten() else { return };
    let (r, tipo) = (ramos(&id), tipo.trim_start_matches("minecraft:"));
    let (mut golpes, dim) = (Vec::new(), world.dimension_id().unwrap_or_default().to_string());
    if tipo == "arrow" && r[ARCO] > 0 {
        // O alvo ainda está no intervalo entre golpes: só a diferença para o primeiro conta.
        golpes.push((dim.clone(), vitima.id(), autor, "minecraft:arrow", bruto * (1.0 + 0.1 * f32::from(r[ARCO]))));
        if r[ARCO] == DEGRAUS {
            vitima.add_effect("minecraft:slowness", 60, 1, false, true);
        }
    }
    if tipo == "player_attack" && r[ESPADA] == DEGRAUS && espada(&arma) {
        api.entities.with_entity(world, autor, |a| api.mobs.heal(a, (dano * 0.1).min(1.5)));
    }
    if matches!(tipo, "player_attack" | "mob_attack") && vitima.as_player().is_some() && api.mobs.uuid(vitima).map(hex).is_some_and(|v| ramos(&v)[ESCUDO] == DEGRAUS) && escudo(vitima) {
        golpes.push((dim.clone(), autor, vitima.id(), "minecraft:thorns", 3.0));
    }
    tranca(&GOLPES).append(&mut golpes);
}
/// O que cada pessoa já tem no quadro do canto e quando foi vista: quem volta ao servidor recebe de novo.
static PAINEL: Mutex<BTreeMap<Id, (u64, u64, usize, u64)>> = Mutex::new(BTreeMap::new());

/// O quadro é do mod do jogo; sem ele, a mesma linha aparece um instante acima dos itens.
fn painel(api: &Api, world: World<'_>, e: Entity<'_>, id: &str, tick: u64) {
    let (Some(p), Ok((coroas, nivel, poder))) = (e.as_player(), ver(world, |d| d.contas.get(id).map_or((0, 0, 0), |c| (c.coroas, c.evolucao, hab::poder(c.evolucao, &c.habilidades, c.andares()))))) else { return };
    let antes = tranca(&PAINEL).insert(id.into(), (tick, coroas, nivel, poder));
    if antes.is_some_and(|a| tick.saturating_sub(a.0) < 60 && (a.1, a.2, a.3) == (coroas, nivel, poder)) {
        return;
    }
    let com = [format!("{coroas} coroas"), format!("Nível {nivel} de {}", crate::zonas::NIVEL_FINAL), format!("Poder {poder}")];
    api.vida.send_component(p, &serde_json::json!({"translate": "eldravar.painel", "fallback": "%s | %s | %s", "with": com}).to_string(), true);
}

pub(super) fn tique(world: World<'_>, tick: u64) {
    let (Some(api), Some(dim)) = (API.get(), world.dimension_id()) else { return };
    let golpes: Vec<_> = tranca(&GOLPES).extract_if(.., |g| g.0 == dim).collect();
    APLICANDO.store(true, std::sync::atomic::Ordering::Relaxed);
    for (_, alvo, autor, tipo, dano) in golpes {
        api.entities.with_entity(world, alvo, |e| e.hurt_by(autor, tipo, dano));
    }
    APLICANDO.store(false, std::sync::atomic::Ordering::Relaxed);
    if tick % 10 == 0 {
        for n in api.entities.players(world) {
            api.entities.with_entity(world, n, |e| if let Some(id) = api.mobs.uuid(e).map(hex) {
                valer(api, world, e, &id, tick);
                if tick % 20 == 0 { painel(api, world, e, &id, tick); }
            });
        }
    }
}

/// Agachar e usar uma vara de blaze solta o raio mágico.
pub(super) fn magia(api: &Api, c: &PreUseRay<'_>) -> bool {
    if !c.main_hand || !c.sneaking || ler_item(c.stack_nbt).is_none_or(|i| i.1 != "minecraft:blaze_rod") {
        return false;
    }
    let Some(id) = api.mobs.uuid(c.player).map(hex) else { return false };
    let n = ramos(&id)[MAGIA];
    if n == 0 {
        return false;
    }
    if !pronto(&id, MAGIA, if n >= 4 { 40 } else { 60 }) {
        api.mobs.message(c.player, "Sua magia ainda está voltando.", true);
        return true;
    }
    let vai: [f64; 3] = std::array::from_fn(|i| c.end[i] - c.eye[i]);
    let tamanho = vai.iter().map(|k| k * k).sum::<f64>().sqrt().max(0.01);
    let ponto = |t: f64| -> [f64; 3] { std::array::from_fn(|i| c.eye[i] + vai[i] / tamanho * t) };
    let alcance = c.world.clip_colliders(c.eye, ponto(28.0)).map_or(28.0, |h| (0..3).map(|i| (h.location.0[i] - c.eye[i]).powi(2)).sum::<f64>().sqrt());
    // Só monstros e jogadores: aldeões, bichos e dragões ficam de fora.
    let perto = |p: [f64; 3], raio: f64| -> Vec<(i32, f64)> {
        api.entities.entities_in(c.world, p.map(|k| k - raio), p.map(|k| k + raio), c.player.id()).into_iter().filter_map(|n| {
            api.entities.with_entity(c.world, n, |e| {
                let v = e.view()?;
                let d = (0..3).map(|i| (v.position[i] + if i == 1 { 1.0 } else { 0.0 } - p[i]).powi(2)).sum::<f64>().sqrt();
                (e.as_player().is_some() || evento::valor(e.type_id()) > 0).then_some((n, d))
            }).flatten()
        }).collect()
    };
    let mut t = 1.0;
    let mut alvo = None;
    while t < alcance && alvo.is_none() {
        let p = ponto(t);
        api.efeitos.particles(c.world, "minecraft:witch", p, [0.05; 3], 0.0, 2);
        alvo = perto(p, 1.0).into_iter().filter(|a| a.1 < 1.3).min_by(|a, b| a.1.total_cmp(&b.1)).map(|a| (a.0, p));
        t += 0.5;
    }
    let dano = 4.0 + 2.0 * f32::from(n);
    let fim = alvo.map_or_else(|| ponto(alcance), |a| a.1);
    api.efeitos.particles(c.world, if n == DEGRAUS { "minecraft:explosion" } else { "minecraft:enchanted_hit" }, fim, [0.3; 3], 0.2, 12);
    api.efeitos.play_sound(c.world, c.eye, "minecraft:entity.illusioner.cast_spell", moddedmc_api::abi::SOUND_NEUTRAL, 1.0, 1.4);
    let (mut golpes, dim) = (Vec::new(), c.world.dimension_id().unwrap_or_default().to_string());
    if let Some((a, _)) = alvo {
        golpes.push((dim.clone(), a, c.player.id(), "minecraft:indirect_magic", dano));
        if n >= 3 {
            api.entities.with_entity(c.world, a, |e| e.add_effect("minecraft:slowness", 60, 1, false, true));
        }
    }
    if n == DEGRAUS {
        golpes.extend(perto(fim, 3.5).into_iter().filter(|p| alvo.is_none_or(|a| a.0 != p.0)).map(|p| (dim.clone(), p.0, c.player.id(), "minecraft:indirect_magic", dano / 2.0)));
    }
    tranca(&GOLPES).append(&mut golpes);
    true
}
