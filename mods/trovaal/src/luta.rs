//! Combate dos dragões: mira, ataque montado, efeito de cada elemento e o selvagem que revida.
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

use super::*;

pub const RECARGA: u64 = 60;
const ALCANCE: f64 = 64.0;
const ALCANCE_JATO: f64 = 24.0;
pub const DURACAO_JATO: u64 = 24;
/// Quanto dura a raiva do selvagem depois do último golpe.
const RAIVA: u64 = 400;
const RECARGA_SELVAGEM: u64 = 100;
/// Tempo entre o aviso do selvagem e o ataque: dá para sair da mira.
const AVISO: u64 = 16;
const LENTO: u64 = 80;
const TONTO: u64 = 24;
/// Sem atordoar de novo antes disto, para ninguém ficar preso.
const TONTO_DE_NOVO: u64 = 120;

/// Dragão domado que está recebendo um golpe já aceito pelas regras de combate.
static LIBERADO: AtomicI32 = AtomicI32::new(-1);

fn centro(v: &abi::EntityView) -> [f64; 3] {
    [v.position[0], v.position[1] + 1.0, v.position[2]]
}

/// Dragão domado só é ferido por outro jogador durante um duelo montado. O selvagem guarda raiva de quem bateu.
pub fn ao_ferir(world: World<'_>, mob: Entity<'_>, tipo: &str, _: f32) -> bool {
    let Some(api) = API.get() else { return true };
    let e = estado(api, mob);
    if tipo == "minecraft:lightning_bolt" || (e.choco > 0 && !tipo.contains("kill")) {
        return false;
    }
    let Some((autor, _)) = api.ai.damage_source().filter(|(a, _)| *a >= 0) else { return true };
    let uuid = api.entities.with_entity(world, autor, |a| a.view().filter(|v| v.kind & abi::ENTITY_PLAYER != 0).and_then(|_| api.mobs.uuid(a))).flatten();
    let Some(uuid) = uuid else { return true };
    if e.domado() {
        return e.dono_e(&uuid) || LIBERADO.load(Relaxed) == mob.id();
    }
    if e.crescido() {
        vivos().entry(mob.id()).or_default().raiva = Some((autor, tick_count() + RAIVA));
    }
    true
}

pub fn atacar(api: &Api, world: World<'_>, player: Entity<'_>, mob: Entity<'_>, r: &Raca) {
    let agora = tick_count();
    let recado = |texto| api.mobs.message(player, texto, true);
    let (tonto, carregando) = vivos().get(&mob.id()).map_or((false, false), |v| (agora < v.tonto_ate, v.ataque_em.is_some_and(|t| agora < t + RECARGA)));
    if tonto || carregando {
        recado(if tonto { "Seu dragão está atordoado" } else { "O ataque ainda está carregando" });
        return;
    }
    let mut e = estado(api, mob);
    if e.faminto() {
        recado("Seu dragão está fraco de fome");
        return;
    }
    if !matches!(r.poder, Poder::Jato { .. }) {
        let Some(alvo) = mirar(api, world, player, mob, ALCANCE) else {
            recado("Nada na mira");
            return;
        };
        if let Some(boca) = boca(player) {
            soltar(api, world, r, boca, alvo);
        }
        let (dano, raio) = match r.poder {
            Poder::Estouro { dano, raio, .. } => (dano, raio),
            _ => (14.0, 3.0),
        };
        if atingir(api, world, player, mob, r, alvo, raio, dano * e.forca()) {
            e.ganhar(5);
            api.mobs.set_state(mob, &e.gravar());
        }
    } else if let Some(v) = player.view() {
        api.effects.play_sound(world, v.position, som(r), abi::SOUND_NEUTRAL, 2.0, 1.0);
    }
    vivos().entry(mob.id()).or_default().ataque_em = Some(agora);
}

fn som(r: &Raca) -> &'static str {
    match r.poder {
        Poder::Jato { som, .. } | Poder::Estouro { som, .. } => som,
        Poder::Raio => "minecraft:entity.lightning_bolt.thunder",
    }
}

fn boca(player: Entity<'_>) -> Option<[f64; 3]> {
    let v = player.view()?;
    let frente = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
    Some(std::array::from_fn(|i| v.position[i] + frente[i] * 3.0 + if i == 1 { 0.6 } else { 0.0 }))
}

/// Só a parte que se vê e ouve do ataque. O raio é de enfeite: não queima blocos e quem fere é `atingir`.
fn soltar(api: &Api, world: World<'_>, r: &Raca, boca: [f64; 3], alvo: [f64; 3]) {
    match r.poder {
        Poder::Raio => {
            api.effects.spawn_visual_lightning(world, alvo);
            rastro(api, world, boca, alvo, "minecraft:electric_spark", 0.2, 3);
        }
        Poder::Estouro { particula, raio, .. } => {
            rastro(api, world, boca, alvo, particula, 0.1, 3);
            api.effects.particles(world, particula, alvo, [raio * 0.4; 3], 0.08, 60);
            api.effects.particles(world, "minecraft:explosion", alvo, [0.5; 3], 0.0, 3);
        }
        Poder::Jato { particula, .. } => rastro(api, world, boca, alvo, particula, 0.7, 4),
    }
    api.effects.play_sound(world, boca, som(r), abi::SOUND_NEUTRAL, 2.0, 1.0);
}

fn rastro(api: &Api, world: World<'_>, boca: [f64; 3], alvo: [f64; 3], particula: &str, abre: f64, quantas: u32) {
    let longe = (0..3).map(|i| (alvo[i] - boca[i]).powi(2)).sum::<f64>().sqrt();
    let passos = (longe / 0.8).ceil().clamp(1.0, 50.0);
    let mut k = 0.0;
    while k <= passos {
        let p = std::array::from_fn(|i| boca[i] + (alvo[i] - boca[i]) * k / passos);
        api.effects.particles(world, particula, p, [abre * (0.3 + k / passos); 3], 0.02, quantas);
        k += 1.0;
    }
}

/// Machuca quem está perto do ponto. Contra dragão montado, o golpe precisa valer primeiro contra o cavaleiro:
/// assim as regras do reino (área protegida, mesmo clã) protegem os dois.
#[allow(clippy::too_many_arguments)]
fn atingir(api: &Api, world: World<'_>, autor: Entity<'_>, mob: Entity<'_>, r: &Raca, ponto: [f64; 3], raio: f64, dano: f32) -> bool {
    let tipo = if autor.id() == mob.id() { "minecraft:mob_attack" } else { "minecraft:player_attack" };
    let (queima, efeito) = match r.poder {
        Poder::Jato { queima, efeito, .. } => (queima, efeito),
        Poder::Estouro { efeito, .. } => (0, efeito),
        Poder::Raio => (0, ""),
    };
    let marcar = |alvo: Entity<'_>| {
        if queima > 0 {
            api.mobs.set_on_fire(alvo, queima);
        }
        if !efeito.is_empty() {
            alvo.add_effect(efeito, 100, 1, false, true);
        }
    };
    let mut vistos = vec![mob.id(), autor.id()];
    let mut acertou = false;
    for id in api.entities.entities_in(world, ponto.map(|c| c - raio), ponto.map(|c| c + raio), mob.id()) {
        // Quem está montado num dragão conta como o dragão.
        let dragao = |id| api.entities.with_entity(world, id, |m| raca(api, m).map(|_| id)).flatten();
        let id = api.entities.with_entity(world, id, |e| e.vehicle()).flatten().and_then(dragao).unwrap_or(id);
        if vistos.contains(&id) {
            continue;
        }
        vistos.push(id);
        api.entities.with_entity(world, id, |alvo| {
            if alvo.view().is_none_or(|v| v.kind & abi::ENTITY_LIVING == 0) {
                return;
            }
            let dele = raca(api, alvo);
            let cavaleiro = dele.and_then(|_| api.mobs.passengers(alvo).first().copied());
            if let Some(c) = cavaleiro {
                let valeu = api.entities.with_entity(world, c, |p| {
                    let valeu = p.hurt_by(autor.id(), tipo, dano * 0.5) == Some(true);
                    if valeu {
                        marcar(p);
                    }
                    valeu
                });
                if valeu != Some(true) {
                    return;
                }
                LIBERADO.store(id, Relaxed);
            }
            let feriu = alvo.hurt_by(autor.id(), tipo, dano) == Some(true);
            LIBERADO.store(-1, Relaxed);
            if !feriu {
                return;
            }
            acertou = true;
            marcar(alvo);
            if let Some(dele) = dele {
                abalar(api, world, alvo, r, cavaleiro);
                barra(api, world, autor.id(), alvo, dele, "trovaal:alvo", "", 2, 100);
            }
        });
    }
    acertou
}

/// O que o elemento faz com outro dragão: fogo queima, gelo deixa lento, raio atordoa.
fn abalar(api: &Api, world: World<'_>, alvo: Entity<'_>, r: &Raca, cavaleiro: Option<i32>) {
    let agora = tick_count();
    let recado = {
        let mut todos = vivos();
        let v = todos.entry(alvo.id()).or_default();
        match r.sangue {
            "trovaal:sangue_gelo" => {
                v.lento_ate = agora + LENTO;
                "§bSeu dragão está congelando: voa mais devagar!"
            }
            "trovaal:sangue_raio" if agora >= v.tonto_ate + TONTO_DE_NOVO || v.tonto_ate == 0 => {
                v.tonto_ate = agora + TONTO;
                "§eSeu dragão foi atordoado!"
            }
            "trovaal:sangue_fogo" => {
                drop(todos);
                api.mobs.set_on_fire(alvo, 100);
                "§6Seu dragão está pegando fogo!"
            }
            _ => return,
        }
    };
    if let Some(c) = cavaleiro {
        api.entities.with_entity(world, c, |p| api.mobs.message(p, recado, true));
    }
}

/// Atordoado perde o comando e desce; com frio, voa a 40%.
pub fn abalado(mob: i32, agora: u64) -> (bool, f64) {
    vivos().get(&mob).map_or((false, 1.0), |v| (agora < v.tonto_ate, if agora < v.lento_ate { 0.4 } else { 1.0 }))
}

pub fn jato(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, passou: u64) {
    let (Poder::Jato { particula, .. }, Some(&cavaleiro)) = (&r.poder, api.mobs.passengers(mob).first()) else { return };
    api.entities.with_entity(world, cavaleiro, |player| {
        let (Some(v), Some(boca)) = (player.view(), boca(player)) else { return };
        let dir = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
        let fim = mirar(api, world, player, mob, ALCANCE_JATO).unwrap_or_else(|| std::array::from_fn(|i| v.position[i] + dir[i] * ALCANCE_JATO));
        rastro(api, world, boca, fim, particula, 0.7, 4);
        if passou.is_multiple_of(6) {
            let mut e = estado(api, mob);
            if atingir(api, world, player, mob, r, fim, 2.5, 5.0 * e.forca()) {
                e.ganhar(2);
                api.mobs.set_state(mob, &e.gravar());
            }
        }
    });
}

fn livre(mob: Entity<'_>, de: [f64; 3], ate: [f64; 3]) -> bool {
    let longe = (0..3).map(|i| (ate[i] - de[i]).powi(2)).sum::<f64>().sqrt();
    let mut d = 0.0;
    while d < longe {
        let p: [f64; 3] = std::array::from_fn(|i| de[i] + (ate[i] - de[i]) * d / longe);
        if mob.collision_box_clear(p, p.map(|c| c - 0.05), p.map(|c| c + 0.05)) == Some(false) {
            return false;
        }
        d += 1.0;
    }
    true
}

/// Metade do lado da caixa de busca: quanto mais longe, mais folga, porque o alvo voa.
fn folga(d: f64) -> f64 {
    0.8 + d * 0.06
}

/// Primeira criatura perto da linha do olhar, ou o bloco em que ela bate. Nunca tão perto que atinja o próprio cavaleiro.
fn mirar(api: &Api, world: World<'_>, player: Entity<'_>, mob: Entity<'_>, alcance: f64) -> Option<[f64; 3]> {
    let v = player.view()?;
    let olho = [v.position[0], v.position[1] + player.eye_height().unwrap_or(1.62), v.position[2]];
    let dir = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
    let ponto = |d: f64| std::array::from_fn::<f64, 3, _>(|i| olho[i] + dir[i] * d);
    let mut d = 6.0;
    while d <= alcance {
        let (p, f) = (ponto(d), folga(d));
        let criatura = api.entities.entities_in(world, p.map(|c| c - f), p.map(|c| c + f), mob.id()).into_iter().find_map(|id| {
            let onde = api.entities.with_entity(world, id, |e| e.view().filter(|v| id != player.id() && v.kind & abi::ENTITY_LIVING != 0).map(|v| centro(&v))).flatten()?;
            livre(mob, olho, onde).then_some(onde)
        });
        if criatura.is_some() {
            return criatura;
        }
        if mob.collision_box_clear(p, p.map(|c| c - 0.05), p.map(|c| c + 0.05)) == Some(false) {
            return Some(ponto(d - 0.5));
        }
        d += 0.5;
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn barra(api: &Api, world: World<'_>, player: i32, mob: Entity<'_>, r: &Raca, id: &str, extra: &str, cor: u8, dura: u32) {
    if let Some((vida, max)) = api.mobs.health(mob) {
        let titulo = format!("{} · nível {} · {vida:.0}/{max:.0}{extra}", r.titulo, estado(api, mob).nivel());
        api.effects.boss_bar(world, player, id, &titulo, (vida / max.max(1.0)).clamp(0.0, 1.0), cor, 0, dura);
    }
}

/// Vida e recarga do próprio dragão, no alto da tela de quem está montado.
pub fn painel(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, agora: u64) {
    let Some(&cavaleiro) = api.mobs.passengers(mob).first() else { return };
    let falta = vivos().get(&mob.id()).and_then(|v| v.ataque_em).map_or(0, |t| (t + RECARGA).saturating_sub(agora));
    let extra = if falta == 0 { " · ataque pronto".to_owned() } else { format!(" · carregando {}s", falta.div_ceil(20)) };
    barra(api, world, cavaleiro, mob, r, "trovaal:meu", &extra, 3, 30);
}

/// Onde está o alvo da raiva, se ela ainda vale.
fn alvo_da_raiva(api: &Api, world: World<'_>, mob: Entity<'_>, agora: u64) -> Option<(i32, [f64; 3])> {
    let (alvo, ate) = vivos().get(&mob.id())?.raiva?;
    let aqui = mob.view()?.position;
    let onde = api.entities.with_entity(world, alvo, |p| p.view().filter(|_| api.mobs.health(p).is_some_and(|(vida, _)| vida > 0.0)).map(|v| centro(&v))).flatten();
    let perto = onde.filter(|p| agora < ate && !estado(api, mob).domado() && (0..3).map(|i| (p[i] - aqui[i]).powi(2)).sum::<f64>() < ALCANCE * ALCANCE);
    if perto.is_none()
        && let Some(v) = vivos().get_mut(&mob.id())
    {
        v.raiva = None;
    }
    perto.map(|p| (alvo, p))
}

/// Selvagem com raiva: mira, avisa com um rugido e, instantes depois, ataca o lugar mirado.
pub fn revidar(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, agora: u64) {
    let Some((alvo, onde)) = alvo_da_raiva(api, world, mob, agora) else { return };
    let Some(aqui) = mob.view().map(|v| centro(&v)) else { return };
    if agora.is_multiple_of(10) {
        barra(api, world, alvo, mob, r, "trovaal:alvo", " · com raiva", 2, 30);
    }
    let (ultimo, mira) = vivos().get(&mob.id()).map_or((None, [0.0; 3]), |v| (v.ataque_em, v.mira));
    if ultimo.is_some_and(|t| t + AVISO == agora) {
        soltar(api, world, r, aqui, mira);
        let forca = estado(api, mob).forca();
        atingir(api, world, mob, mob, r, mira, 2.5, 8.0 * forca);
    } else if ultimo.is_none_or(|t| agora >= t + RECARGA_SELVAGEM) && !abalado(mob.id(), agora).0 && livre(mob, aqui, onde) {
        if let Some(v) = vivos().get_mut(&mob.id()) {
            (v.ataque_em, v.mira) = (Some(agora), onde);
        }
        api.effects.play_sound(world, aqui, "minecraft:entity.ender_dragon.growl", abi::SOUND_NEUTRAL, 3.0, 1.2);
        api.entities.with_entity(world, alvo, |p| api.mobs.message(p, "§cO dragão vai atacar! Desvie!", true));
    }
}

/// Voo do selvagem com raiva, em círculo acima do alvo: velocidade e guinada.
pub fn perseguir(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, atual: [f64; 3]) -> Option<([f64; 3], f32)> {
    let agora = tick_count();
    let (_, alvo) = alvo_da_raiva(api, world, mob, agora)?;
    let aqui = mob.view()?.position;
    let (tonto, freio) = abalado(mob.id(), agora);
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let guinada = (-(alvo[0] - aqui[0])).atan2(alvo[2] - aqui[2]).to_degrees() as f32;
    #[allow(clippy::cast_precision_loss)]
    let volta = (agora % 100_000) as f64 * 0.03 + f64::from(mob.id());
    Some((voo::rondar(aqui, alvo, atual, volta, 0.8 * r.ritmo * freio, tonto), guinada))
}

/// Para a lista do operador.
pub fn situacao(mob: i32) -> &'static str {
    let agora = tick_count();
    match vivos().get(&mob) {
        Some(v) if agora < v.tonto_ate => "tonto",
        Some(v) if agora < v.lento_ate => "lento",
        Some(v) if v.raiva.is_some_and(|(_, ate)| agora < ate) => "raiva",
        _ => "calma",
    }
}
