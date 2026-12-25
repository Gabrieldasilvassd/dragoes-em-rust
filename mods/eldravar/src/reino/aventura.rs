//! O que acontece nas ilhas do céu: viagem, proteção, caça, evolução, masmorra, duelo, jogos do lobby, roleta, enfeites e o livro do operador.
use super::*;
use crate::{formas, movimentos};
use crate::zonas::{self, BOSQUE, CHAO, CHEGADAS_PVP, CORACAO, DUELO, ENFEITES, Enfeite, FORNALHA, GIRO, LOBBY, MASMORRA, MATERIAIS, MONSTROS, Monstro, NIVEL_FINAL, PVP, Premio, RODA, TIPOS, TITULOS, ZONAS};
use moddedmc_api::{abi::{SOUND_NEUTRAL, heightmap}, effects::ParticleOption, mobs::{AttributeModifiers, AttributeOperation, SpawnEggs}, stacks::{ItemInterpolation, ItemTransforms}};

pub(super) mod torre;

pub(super) struct Extra {
    ovos: SpawnEggs,
    forca: AttributeModifiers,
    modelos: ItemTransforms,
    giros: ItemInterpolation,
}
static EXTRA: OnceLock<Extra> = OnceLock::new();
pub(super) fn start() -> Result<(), InterfaceUnavailable> {
    let ovos = mobs::require_spawn_eggs()?;
    ovos.require_spawn()?;
    let _ = EXTRA.set(Extra { ovos, forca: mobs::require_attribute_modifiers()?, modelos: stacks::require_item_transforms()?, giros: stacks::require_item_interpolation()? });
    Ok(())
}

const APOSTA: u64 = 5;
const LUZES: u64 = 600;
struct Giro { id: Id, casa: usize, inicio: u64, texto: String, raro: bool }
struct Luta { a: Id, b: Id, inicio: u64 }
struct Onda { numero: usize, quando: u64, gente: Vec<Id> }
struct Chao { gente: Vec<Id>, inicio: u64, valendo: bool, caindo: Vec<(Pos, u64)>, total: u64 }
struct Luz { id: Id, alvo: Pos, pontos: u64, fim: u64 }

static GIROS: Mutex<Vec<Giro>> = Mutex::new(Vec::new());
static ACESA: Mutex<Option<usize>> = Mutex::new(None);
static PEDIDOS: Mutex<BTreeMap<Id, (Id, u64)>> = Mutex::new(BTreeMap::new());
static LUTA: Mutex<Option<Luta>> = Mutex::new(None);
/// Quem caiu numa luta sem morrer, quem derrubou e em que zona. O dano é tratado depois, fora do golpe.
static QUEDAS: Mutex<Vec<(Id, Option<Id>, usize)>> = Mutex::new(Vec::new());
static VITIMAS: Mutex<BTreeMap<(Id, Id), u64>> = Mutex::new(BTreeMap::new());
static ONDA: Mutex<Option<Onda>> = Mutex::new(None);
static DESCANSO: Mutex<u64> = Mutex::new(0);
static CHAO_SOME: Mutex<Option<Chao>> = Mutex::new(None);
static LUZ: Mutex<Option<Luz>> = Mutex::new(None);
/// Corrida da Torre: última plataforma de controle e quando começou.
static TORRE: Mutex<BTreeMap<Id, (usize, u64)>> = Mutex::new(BTreeMap::new());
/// Enfeites em uso, lidos do registro de tempos em tempos para não abrir os dados a cada tique.
type Roupa = ([Option<&'static Enfeite>; 5], bool);
static VESTIDOS: Mutex<BTreeMap<Id, Roupa>> = Mutex::new(BTreeMap::new());
/// Quem está experimentando um efeito da loja, e até que tique.
static PROVAS: Mutex<BTreeMap<Id, (&'static Enfeite, u64)>> = Mutex::new(BTreeMap::new());

fn sorte(n: u64) -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::hash::RandomState::new().build_hasher().finish() % n
}
pub(super) fn tique_agora() -> u64 {
    TIQUE.load(std::sync::atomic::Ordering::Relaxed)
}
fn por_id<T>(world: World<'_>, id: &str, f: impl FnOnce(Entity<'_>) -> T) -> Option<T> {
    let api = API.get()?;
    let mut uuid = [0; 16];
    for (i, b) in uuid.iter_mut().enumerate() {
        *b = u8::from_str_radix(id.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    api.entities.with_entity(world, api.mobs.by_uuid(world, &uuid)?, f)
}
fn local(pos: [f64; 3], giro: f32) -> Local {
    Local { dim: SUPERFICIE.into(), pos, olhar: [giro, 0.0] }
}
fn chegada(zona: usize) -> Local {
    if zona != PVP {
        return local(ZONAS[zona].entrada(), 180.0);
    }
    let [x, z] = CHEGADAS_PVP[usize::try_from(sorte(8)).unwrap_or(0)];
    #[allow(clippy::cast_possible_truncation)]
    local(ZONAS[PVP].ponto(x, 1, z), f64::from(x).atan2(f64::from(-z)).to_degrees() as f32)
}
fn levar(e: Entity<'_>, l: &Local) {
    if let Some(api) = API.get() {
        api.travel.teleport(e, &l.dim, l.pos, l.olhar[0], l.olhar[1], |_| ());
    }
}
fn curar(e: Entity<'_>) {
    if let Some(api) = API.get() {
        api.mobs.heal(e, 1000.0);
    }
}
fn som(world: World<'_>, p: [f64; 3], qual: &str, tom: f32) {
    if let Some(api) = API.get() {
        api.efeitos.play_sound(world, p, qual, SOUND_NEUTRAL, 1.0, tom);
    }
}
fn no_lobby(x: i32, h: i32, z: i32) -> Pos {
    Pos { x: ZONAS[LOBBY].centro[0] + x, y: CHAO + h, z: ZONAS[LOBBY].centro[1] + z }
}
fn por(world: World<'_>, blocos: impl IntoIterator<Item = (Pos, &'static str)>) {
    let Some(api) = API.get() else { return };
    let trocas: Vec<BlockUpdate> = blocos.into_iter().filter_map(|(position, b)| Some(BlockUpdate { position, state: api.content.state(b)?, flags: UPDATE_CLIENTS | UPDATE_KNOWN_SHAPE })).collect();
    for parte in trocas.chunks(1024) {
        world.write(parte);
    }
}
fn nivel_de(world: World<'_>, id: &str) -> usize {
    ver(world, |d| d.contas.get(id).map_or(0, |c| c.evolucao)).unwrap_or(0)
}
fn recorde(c: &mut Conta, jogo: &str, valor: u64, menor: bool) -> bool {
    let melhor = c.recordes.get(jogo).is_none_or(|v| if menor { valor < *v } else { valor > *v }) && valor > 0;
    if melhor {
        c.recordes.insert(jogo.into(), valor);
    }
    melhor
}
/// Prêmio em coroas uma vez por dia para cada jogo.
fn diario(d: &mut Dados, id: &str, jogo: &str, valor: u64) -> Result<u64, String> {
    let chave = format!("jogo-{jogo}");
    if d.conta(id).kits.get(&chave).copied().unwrap_or(0) > agora() {
        return Ok(0);
    }
    d.conta(id).kits.insert(chave, agora() + DIA);
    d.creditar(id, valor)?;
    Ok(valor)
}

pub(super) fn comando(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], raiz: &str, sub: &str, args: &[&str]) -> Res {
    match (raiz, sub) {
        ("lobby", _) => viajar(q, pos, chegada(LOBBY)),
        ("mundo", _) => {
            if world.dimension_id() == Some(SUPERFICIE) && zonas::em(pos).is_none() {
                return Err("Você já está no mundo aberto.".into());
            }
            let l = ver(world, |d| d.contas.get(&q.id).and_then(|c| c.saida.clone()).or_else(|| d.warps.get("spawn").cloned()))?.ok_or("A capital ainda não foi marcada.")?;
            viajar(q, pos, l)
        }
        ("ir" | "pve", nome) if !nome.is_empty() => entrar(world, q, pos, ZONAS.iter().position(|z| z.chave == nome).ok_or("Áreas: bosque, cripta, fornalha.")?),
        ("pvp", _) => entrar(world, q, pos, PVP),
        ("dungeon", "comecar") => comecar_masmorra(world, q, pos),
        ("dungeon", "masmorra") => entrar(world, q, pos, MASMORRA),
        ("torre", _) => torre::nivel(world, q, pos, args),
        ("dungeon", _) => torre::comando(world, q, pos, sub, args),
        ("pve", _) => {
            let nivel = nivel_de(world, &q.id);
            let corpo = (BOSQUE..=MASMORRA).map(|i| format!("{}: nível {}{}", ZONAS[i].nome, ZONAS[i].nivel, if nivel < ZONAS[i].nivel { " (fechada para você)" } else { "" })).collect::<Vec<_>>().join("\n");
            let v: Vec<_> = (BOSQUE..=FORNALHA).filter(|i| nivel >= ZONAS[*i].nivel).map(|i| (ZONAS[i].nome.to_string(), format!("pve/{}", ZONAS[i].chave))).collect();
            mostrar(q, "Áreas de caça", format!("Os monstros daqui largam o material para evoluir em /evoluir. Seu nível: {nivel}.\n\n{corpo}"), &v)
        }
        ("duelo", _) => duelo(world, q, pos, sub),
        ("evoluir", _) => evoluir(world, q, sub),
        ("efeitos", _) => efeitos(world, q, sub, args),
        ("roleta", _) => roleta(world, q, pos, sub),
        ("jogo", _) => jogo(world, q, pos, sub),
        _ => Err("Comando desconhecido.".into()),
    }
}

fn entrar(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], zona: usize) -> Res {
    let (z, nivel) = (&ZONAS[zona], nivel_de(world, &q.id));
    if nivel < z.nivel {
        return Err(format!("{} pede o nível {} de evolução e você está no {nivel}. Junte material e use /evoluir.", z.nome, z.nivel));
    }
    let aviso = match zona {
        PVP => " Lá todos podem atacar você. Quem cai volta ao lobby sem perder itens.",
        BOSQUE..=MASMORRA => " Cuidado: nas áreas de caça a morte é de verdade.",
        _ => "",
    };
    Ok(format!("{}{aviso}", viajar(q, pos, chegada(zona))?))
}

// --- evolução
fn evoluir(world: World<'_>, q: &Quem<'_>, sub: &str) -> Res {
    let (api, eu) = (API.get().ok_or("Sistema ainda carregando.")?, q.id.as_str());
    let (nivel, coroas) = ver(world, |d| d.contas.get(eu).map_or((0, 0), |c| (c.evolucao, c.coroas)))?;
    let titulo = TITULOS[(nivel / 5).min(TITULOS.len() - 1)];
    if nivel >= NIVEL_FINAL {
        return Ok(format!("Você é {titulo}, nível {nivel}: o mais alto de Eldravar."));
    }
    let (material, quero, custo) = zonas::preco(nivel);
    let foto = api.trocas.snapshot(q.corpo).ok_or("Inventário ocupado. Tente de novo.")?;
    let (edicoes, tenho) = tirar(&foto.slots, material, if sub == "subir" { quero } else { u64::MAX })?;
    if sub != "subir" {
        let (vida, dano) = zonas::bonus(nivel);
        return mostrar(q, "Evolução", format!("{titulo}, nível {nivel} de {NIVEL_FINAL}\nBônus atual: +{vida} de vida e +{dano} de dano\n\nPara o próximo nível:\n{}: {tenho} de {quero}\nCoroas guardadas: {coroas} de {custo}\n\nO material cai dos monstros das áreas em /pve. Os corações vêm da /dungeon.", nome_item(material)), &[("Evoluir agora".into(), "evoluir/subir".into()), ("Áreas de caça".into(), "pve".into())]);
    }
    if tenho < quero {
        return Err(format!("Faltam {} de {}.", quero - tenho, nome_item(material)));
    }
    let slots: Vec<_> = edicoes.iter().map(|(i, novo)| SlotEdit { slot: *i, expected: &foto.slots[*i as usize], replacement: novo }).collect();
    let texto = mudar_tirando(world, q.corpo, &slots, |d| {
        if d.conta(eu).evolucao != nivel {
            return Err("Tente de novo.".into());
        }
        d.debitar(eu, custo)?;
        d.conta(eu).evolucao = nivel + 1;
        Ok(format!("§6Você evoluiu para o nível {}: {}!§r", nivel + 1, TITULOS[((nivel + 1) / 5).min(TITULOS.len() - 1)]))
    })?;
    fortalecer(q.corpo, nivel + 1);
    curar(q.corpo);
    let p = q.player.position();
    api.efeitos.particles(world, "minecraft:totem_of_undying", [p.x, p.y + 1.0, p.z], [0.5, 0.8, 0.5], 0.4, 80);
    som(world, [p.x, p.y, p.z], "minecraft:entity.player.levelup", 1.0);
    let aberta = ZONAS.iter().find(|z| z.nivel == nivel + 1).map_or(String::new(), |z| format!(" {} está aberta para você.", z.nome));
    Ok(texto + &aberta)
}
fn fortalecer(e: Entity<'_>, nivel: usize) {
    let Some(x) = EXTRA.get() else { return };
    let (vida, dano) = zonas::bonus(nivel);
    // Fica salvo no jogador: sem isso, a vida acima de 20 se perderia a cada entrada.
    x.forca.set(e, "minecraft:max_health", "eldravar:evolucao", vida, AttributeOperation::AddValue, true);
    x.forca.set(e, "minecraft:attack_damage", "eldravar:evolucao", dano, AttributeOperation::AddValue, true);
}

// --- enfeites
fn efeitos(world: World<'_>, q: &Quem<'_>, sub: &str, args: &[&str]) -> Res {
    let eu = q.id.as_str();
    if let Some(aba) = TIPOS.iter().position(|t| t.0 == sub).or_else(|| sub.is_empty().then_some(0)) {
        return loja::abrir(world, &q.player, eu, aba, None);
    }
    let nivel = nivel_de(world, eu);
    let texto = match sub {
        "provar" => {
            let e = zonas::enfeite(palavra(args, 2)?).ok_or("Esse enfeite não existe.")?;
            tranca(&PROVAS).insert(eu.into(), (e, tique_agora() + 300));
            Ok(format!("Experimentando {} por 15 segundos. {}", e.nome, ["Ande para ver o rastro.", "", "Aperte F5 para se ver de fora.", "Aperte F5 para se ver de fora.", "Bata, atire uma flecha ou quebre um bloco."][e.tipo]))
        }
        "tirar" => mudar(world, |d| {
            let c = d.conta(eu);
            for (t, (nome, _)) in TIPOS.iter().enumerate() {
                if args.get(2).is_none_or(|a| a == nome) {
                    c.vaga(t).clear();
                }
            }
            Ok("Enfeite guardado.".to_string())
        }),
        "esconder" => mudar(world, |d| {
            let c = d.conta(eu);
            c.discreto = !c.discreto;
            Ok(if c.discreto { "Só os outros veem o seu rastro e a sua aura agora." } else { "Você voltou a ver o seu rastro e a sua aura." }.to_string())
        }),
        "usar" | "comprar" => {
            let e = zonas::enfeite(palavra(args, 2)?).ok_or("Esse enfeite não existe.")?;
            mudar(world, |d| {
                if sub == "comprar" {
                    if d.conta(eu).enfeites.contains(e.chave) {
                        return Err("Esse já é seu.".into());
                    }
                    if e.preco == 0 || nivel < e.nivel {
                        return Err(if e.preco == 0 { "Esse só sai na roleta.".into() } else { format!("{} pede o nível {}.", e.nome, e.nivel) });
                    }
                    d.debitar(eu, e.preco)?;
                    d.conta(eu).enfeites.insert(e.chave.into());
                } else if !d.conta(eu).enfeites.contains(e.chave) {
                    return Err("Esse ainda não é seu.".into());
                }
                *d.conta(eu).vaga(e.tipo) = e.chave.into();
                Ok(format!("Você está usando {}.", e.nome))
            })
        }
        _ => Err("Use /efeitos.".into()),
    }?;
    vestir(world, eu);
    Ok(texto)
}
/// Onde cada um estava há pouco: o servidor não recebe a velocidade de quem anda, só o lugar.
static PASSOS: Mutex<BTreeMap<Id, [f64; 3]>> = Mutex::new(BTreeMap::new());
impl Conta {
    fn vaga(&mut self, tipo: usize) -> &mut String {
        match tipo { 0..3 => &mut self.uso[tipo], 3 => &mut self.especial, _ => &mut self.acao }
    }
}
fn vestir(world: World<'_>, id: &str) {
    let uso = ver(world, |d| d.contas.get(id).map(|c| ([&c.uso[0], &c.uso[1], &c.uso[2], &c.especial, &c.acao].map(|u| zonas::enfeite(u)), c.discreto))).ok().flatten().unwrap_or_default();
    let mut uso: Roupa = uso;
    if let Some((e, _)) = tranca(&PROVAS).get(id) {
        uso.0[e.tipo] = Some(e);
        uso.1 = false;
    }
    let mut v = tranca(&VESTIDOS);
    if uso.0.iter().any(Option::is_some) { v.insert(id.into(), uso); } else { v.remove(id); }
}
fn enfeitar(api: &Api, world: World<'_>, e: Entity<'_>, id: &str, (uso, discreto): Roupa, tick: u64) {
    let Some(v) = e.view() else { return };
    let p = v.position;
    let antes = if tick % 3 == 0 { tranca(&PASSOS).insert(id.into(), p) } else { None };
    let passo = antes.map_or(0.0, |a| (p[0] - a[0]).hypot(p[2] - a[2]));
    let andando = (0.05..8.0).contains(&passo);
    if let Some(a) = uso[4] {
        if let (Some(de), true) = (antes, passo > 12.0) {
            for q in [de, p] {
                api.efeitos.particles(world, a.particula, [q[0], q[1] + 1.0, q[2]], [0.5; 3], 0.05, 25);
            }
        }
        // ponytail: procura flechas em volta a cada dois tiques; um aviso de disparo sairia mais barato com muita gente.
        if tick % 2 == 0 {
            for n in api.entities.entities_in(world, p.map(|k| k - 40.0), p.map(|k| k + 40.0), -1) {
                api.entities.with_entity(world, n, |f| if f.type_id().ends_with("arrow") && f.projectile_owner() == Some(e.id()) && let Some(f) = f.view() && f.motion.iter().map(|k| k * k).sum::<f64>() > 0.01 {
                    api.efeitos.particles(world, a.particula, f.position, [0.05; 3], 0.0, 2);
                });
            }
        }
    }
    // Quem escondeu os próprios efeitos: manda um a um, só para os outros por perto.
    let publico: Vec<Option<i32>> = if discreto {
        api.entities.players(world).into_iter().filter(|n| api.entities.with_entity(world, *n, |o| api.mobs.uuid(o).map(hex).is_some_and(|o| o != id) && o.view().is_some_and(|o| (0..3).all(|k| (o.position[k] - p[k]).abs() < 40.0))) == Some(true)).map(Some).collect()
    } else {
        vec![None]
    };
    let solta = |qual: &str, onde: [f64; 3], espalha: [f64; 3], forca: f32, n: u32, opcao: ParticleOption<'_>| {
        for quem in &publico {
            api.efeitos.particles_with_options(world, qual, onde, espalha, forca, n, opcao, *quem);
        }
    };
    if let (Some(r), true) = (uso[0], andando) {
        solta(r.particula, [p[0], p[1] + 0.15, p[2]], [0.12, 0.05, 0.12], 0.01, 2, ParticleOption::None);
    }
    for q in uso[1].into_iter().flat_map(|a| movimentos::pontos(a.chave, tick, v.body_yaw).into_iter().map(move |q| (a.particula, q))) {
        // Com contagem zero o jogo lê o espalhamento como direção.
        let (n, forca) = if q.1.corre == [0.0; 3] { (1, 0.0) } else { (0, 1.0) };
        solta(q.0, [p[0] + q.1.onde[0], p[1] + 1.0 + q.1.onde[1], p[2] + q.1.onde[2]], q.1.corre, forca, n, ParticleOption::None);
    }
}

/// A partícula de ação de quem fez, se tiver uma.
fn acao(api: &Api, autor: Entity<'_>) -> Option<&'static str> {
    tranca(&VESTIDOS).get(&hex(api.mobs.uuid(autor)?)).and_then(|u| u.0[4]).map(|a| a.particula)
}
pub(super) fn acertou(world: World<'_>, vitima: Entity<'_>, tipo: &str, bruto: f32, dano: f32, _: f32) {
    let (Some(api), Some(v), true) = (API.get(), vitima.view(), dano > 0.0) else { return };
    let Some((autor, _)) = moddedmc_api::mob_ai::require().ok().and_then(|a| a.damage_source()) else { return };
    arvore::acertou(api, world, vitima, autor, tipo, bruto, dano);
    if let Some(qual) = api.entities.with_entity(world, autor, |a| acao(api, a)).flatten() {
        api.efeitos.particles(world, qual, [v.position[0], v.position[1] + 1.0, v.position[2]], [0.3; 3], 0.08, 12);
    }
}
pub(super) fn quebrou(q: moddedmc_api::block_output::PlayerBreak<'_>) -> moddedmc_api::block_output::BreakDecision {
    if let (Some(api), true) = (API.get(), q.allowed) && let Some(qual) = acao(api, q.player) {
        api.efeitos.particles(q.world, qual, [q.position.x, q.position.y, q.position.z].map(|k| f64::from(k) + 0.5), [0.35; 3], 0.05, 10);
    }
    moddedmc_api::block_output::BreakDecision::Pass
}
pub(super) fn derrubou(m: &living_death::Death<'_>) {
    torre::derrubou(m);
    let (Some(api), Some(autor), Some(v)) = (API.get(), m.causing, m.victim.view()) else { return };
    if let Some(qual) = acao(api, autor) {
        for q in movimentos::fogos(40, 0.22) {
            api.efeitos.particles(m.world, qual, [v.position[0], v.position[1] + 1.4, v.position[2]], q.corre, 1.0, 0);
        }
    }
}

/// Modelos 3D presos em cada pessoa. Vão montados nela: assim o jogo os move junto com o corpo, sem atraso.
struct Vestido { chaves: [&'static str; 2], pecas: Vec<(i32, &'static formas::Parte)>, desde: u64 }
static MODELOS: Mutex<BTreeMap<Id, Vestido>> = Mutex::new(BTreeMap::new());

fn modelar(api: &Api, world: World<'_>, n: i32, e: Entity<'_>, id: &str, uso: &Roupa, tick: u64) {
    let (Some(x), Some(v)) = (EXTRA.get(), e.view()) else { return };
    // Montado num dragão as asas atravessariam a sela.
    let chaves = [uso.0[2].filter(|_| e.vehicle().is_none()), uso.0[3]].map(|u| u.map_or("", |u| u.chave));
    let mut todos = tranca(&MODELOS);
    if todos.get(id).is_some_and(|m| m.chaves != chaves) {
        guardar(api, world, todos.remove(id));
    }
    if chaves == ["", ""] {
        return guardar(api, world, todos.remove(id));
    }
    let vista = |p: &formas::Parte, position| ItemDisplay { position, rotation: p.rotacao(tick, v.body_yaw), scale: p.escala, context: 0, interpolation: 0 };
    // Sempre o lugar de agora: é por ele que o servidor decide quem está perto para ver.
    let onde = [v.position[0], v.position[1] + 1.8, v.position[2]];
    let m = todos.entry(id.into()).or_insert_with(|| {
        let pecas = chaves.iter().flat_map(|c| formas::partes(c)).filter_map(|p| {
            let nbt = fastnbt::to_bytes(&HashMap::from([("id", Value::String("minecraft:paper".into())), ("count", Value::Int(1)), ("components", Value::Compound(HashMap::from([("minecraft:item_model".to_string(), Value::String(format!("eldravar:fx/{}", p.modelo)))])))])).ok()?;
            // O assento fica 1,8 acima dos pés; a altura de cada peça desconta isso. O brilho é o máximo, para acender à noite.
            let t = moddedmc_api::abi::BlockDisplay { position: onde, translation: [0.0, p.altura - 1.8, 0.0], rotation: p.rotacao(tick, v.body_yaw), scale: [p.escala; 3], transform_interpolation: 0, position_interpolation: 0, brightness: 15 << 4 | 15 << 20 };
            Some((x.modelos.spawn(world, &nbt, &t, 0)?, p))
        }).collect();
        Vestido { chaves, pecas, desde: tick }
    });
    let idade = tick.saturating_sub(m.desde);
    // Dois tiques depois de nascer já dá para montar. De tempos em tempos confere: viagem e morte derrubam o que vai montado.
    let firme = idade < 2 || idade % 20 != 2 || m.pecas.iter().all(|(d, _)| api.entities.with_entity(world, *d, |d| d.vehicle() == Some(n) || d.start_riding(n, true)) == Some(true));
    if !firme || m.pecas.is_empty() {
        return guardar(api, world, todos.remove(id));
    }
    for (d, p) in &m.pecas {
        let passo = if p.asa == 0.0 { 4 } else { 2 };
        if tick % passo == 0 {
            x.giros.update(world, *d, &vista(p, onde), i32::try_from(passo).unwrap_or(2));
        }
    }
}
fn guardar(api: &Api, world: World<'_>, m: Option<Vestido>) {
    for (d, _) in m.into_iter().flat_map(|m| m.pecas) {
        api.apoios.remove(world, d);
    }
}

// --- roleta
fn roleta(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], sub: &str) -> Res {
    let (api, eu) = (API.get().ok_or("Sistema ainda carregando.")?, q.id.as_str());
    let hoje = agora() / DIA;
    let gratis = ver(world, |d| d.contas.get(eu).is_none_or(|c| c.giro != hoje))?;
    if sub != "girar" {
        let chances = RODA.iter().map(|(p, peso)| format!("{peso}%: {}", nome_premio(*p))).collect::<Vec<_>>().join("\n");
        return mostrar(q, "Roleta da Sorte", format!("Um giro grátis por dia; os outros custam {GIRO} coroas ganhas no jogo.\n\n{chances}"), &[(if gratis { "Girar de graça".into() } else { format!("Girar por {GIRO} coroas") }, "roleta/girar".into())]);
    }
    if tranca(&GIROS).iter().any(|g| g.id == eu) {
        return Err("A roda ainda está girando.".into());
    }
    let casa = zonas::sorteada(sorte(100));
    let mut raro = matches!(RODA[casa].0, Premio::Enfeite | Premio::Coroas(60 | 200));
    // O prêmio entra na mesma gravação do pagamento: se o servidor cair durante o giro, nada se perde.
    let aplicar = |d: &mut Dados| {
        if d.conta(eu).giro == hoje {
            d.debitar(eu, GIRO)?;
        }
        d.conta(eu).giro = hoje;
        Ok(match RODA[casa].0 {
            Premio::Coroas(n) => {
                d.creditar(eu, n)?;
                format!("ganhou {n} coroas")
            }
            Premio::Enfeite => {
                let faltam: Vec<_> = ENFEITES.iter().filter(|e| !d.conta(eu).enfeites.contains(e.chave)).collect();
                if faltam.is_empty() {
                    raro = false;
                    d.creditar(eu, 40)?;
                    "já tem todos os enfeites e ganhou 40 coroas".into()
                } else {
                    let e = faltam[usize::try_from(sorte(faltam.len() as u64)).unwrap_or(0)];
                    d.conta(eu).enfeites.insert(e.chave.into());
                    format!("liberou {} em /efeitos", e.nome)
                }
            }
            p @ Premio::Material(..) => format!("ganhou {}", nome_premio(p)),
            Premio::Nada => "não ganhou nada desta vez".into(),
        })
    };
    let texto = if let Premio::Material(m, n) = RODA[casa].0 { mudar_dando(world, q.corpo, &item(MATERIAIS[m].0, n)?, aplicar)? } else { mudar(world, aplicar)? };
    tranca(&GIROS).push(Giro { id: eu.into(), casa, inicio: tique_agora(), texto, raro });
    api.efeitos.play_sound(world, pos, "minecraft:block.wooden_button.click_on", SOUND_NEUTRAL, 1.0, 0.8);
    Ok("A roda está girando...".into())
}
fn nome_premio(p: Premio) -> String {
    match p {
        Premio::Coroas(n) => format!("{n} coroas"),
        Premio::Material(m, n) => format!("{n} {}", nome_item(MATERIAIS[m].0)),
        Premio::Enfeite => "um enfeite".into(),
        Premio::Nada => "nada".into(),
    }
}
const DURA_GIRO: u64 = 100;
fn girar(api: &Api, world: World<'_>, tick: u64) {
    let mut prontos = Vec::new();
    {
        let mut giros = tranca(&GIROS);
        let mut acesa = tranca(&ACESA);
        for (n, g) in giros.iter().enumerate() {
            let t = tick.saturating_sub(g.inicio);
            let casa = zonas::casa_da_roda(g.casa, t, DURA_GIRO);
            let mudou = t == 0 || casa != zonas::casa_da_roda(g.casa, t.saturating_sub(1), DURA_GIRO);
            if mudou {
                por_id(world, &g.id, |e| {
                    api.mobs.message(e, &format!("§6» {} «", nome_premio(RODA[casa].0)), true);
                    if let Some(v) = e.view() {
                        som(world, v.position, "minecraft:block.note_block.hat", 1.4);
                    }
                });
            }
            // A roda do lobby mostra o giro mais recente.
            if n + 1 == giros.len() && *acesa != Some(casa) {
                let bloco = |i: usize, b| { let [x, h, z] = zonas::lampada(i); (no_lobby(x, h, z), b) };
                por(world, acesa.map(|i| bloco(i, "minecraft:redstone_lamp[lit=false]")).into_iter().chain([bloco(casa, "minecraft:redstone_lamp[lit=true]")]));
                *acesa = Some(casa);
            }
        }
        giros.retain_mut(|g| {
            let fica = tick < g.inicio + DURA_GIRO;
            if !fica {
                prontos.push((g.id.clone(), std::mem::take(&mut g.texto), g.raro));
            }
            fica
        });
    }
    for (id, texto, raro) in prontos {
        por_id(world, &id, |e| {
            api.mobs.message(e, &format!("§6Roleta:§r você {texto}."), false);
            if let Some(v) = e.view() {
                som(world, v.position, if raro { "minecraft:ui.toast.challenge_complete" } else { "minecraft:entity.experience_orb.pickup" }, 1.0);
                if raro {
                    api.efeitos.particles(world, "minecraft:totem_of_undying", [v.position[0], v.position[1] + 1.5, v.position[2]], [0.6; 3], 0.4, 100);
                }
            }
        });
        if raro {
            let nome = ver(world, |d| d.nome(&id).to_string()).unwrap_or_default();
            anunciar(world, &format!("§6{nome} {texto} na Roleta da Sorte!"));
        }
    }
}

// --- duelo
fn duelo(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], sub: &str) -> Res {
    let (eu, agora) = (q.id.as_str(), tique_agora());
    match sub {
        "" => {
            let v = ver(world, |d| { let mut v: Vec<_> = d.contas.values().filter(|c| c.duelos > 0).map(|c| (c.duelos, c.nome.clone())).collect(); v.sort_by(|a, b| b.cmp(a)); v })?;
            let lista = v.iter().take(5).map(|(n, nome)| format!("{nome}: {n} vitórias")).collect::<Vec<_>>().join("\n");
            mostrar(q, "Duelos", format!("Desafie com /duelo <jogador>. Quem cai perde, sem morrer e sem perder itens.\n\n{lista}"), &[("Assistir na arena".into(), "duelo/assistir".into()), ("Aceitar desafio".into(), "duelo/aceitar".into())])
        }
        "assistir" => viajar(q, pos, chegada(DUELO)),
        "aceitar" => {
            let (outro, _) = tranca(&PEDIDOS).remove(eu).filter(|p| p.1 > agora).ok_or("Ninguém desafiou você no último minuto.")?;
            let mut luta = tranca(&LUTA);
            if luta.is_some() {
                return Err("A arena está ocupada. Tente quando o duelo acabar.".into());
            }
            por_id(world, &outro, |e| { curar(e); levar(e, &local(ZONAS[DUELO].ponto(-13, 1, 0), -90.0)); }).ok_or("Quem desafiou não está mais por perto.")?;
            curar(q.corpo);
            levar(q.corpo, &local(ZONAS[DUELO].ponto(13, 1, 0), 90.0));
            *luta = Some(Luta { a: outro, b: eu.into(), inicio: agora + 120 });
            Ok("Duelo aceito! A luta começa em 6 segundos.".into())
        }
        nome => {
            let outro = ver(world, |d| d.por_nome(nome))??;
            if outro == eu {
                return Err("Você não pode desafiar a si.".into());
            }
            por_id(world, &outro, |_| ()).ok_or("Essa pessoa não está por perto agora.")?;
            tranca(&PEDIDOS).insert(outro.clone(), (eu.into(), agora + 1200));
            avisar(world, &outro, &format!("§6{} desafiou você para um duelo!§r Use /duelo aceitar em até 1 minuto.", q.player.name()));
            Ok("Desafio enviado.".into())
        }
    }
}
fn conduzir_duelo(api: &Api, world: World<'_>, tick: u64) {
    let fim = {
        let luta = tranca(&LUTA);
        let Some(l) = luta.as_ref() else { return };
        if tick < l.inicio {
            if (l.inicio - tick) % 20 == 0 {
                for id in [&l.a, &l.b] {
                    por_id(world, id, |e| { api.mobs.message(e, &format!("§6{}...", (l.inicio - tick) / 20), true); if let Some(v) = e.view() { som(world, v.position, "minecraft:block.note_block.hat", 1.0); } });
                }
            }
            return;
        }
        if tick == l.inicio {
            for id in [&l.a, &l.b] {
                por_id(world, id, |e| { api.mobs.message(e, "§cLutem!", true); if let Some(v) = e.view() { som(world, v.position, "minecraft:entity.ender_dragon.growl", 1.5); } });
            }
        }
        // Sair da arena ou do servidor também é perder.
        let fora = |id: &str| por_id(world, id, |e| e.view().is_none_or(|v| zonas::em(v.position) != Some(DUELO))).unwrap_or(true);
        if fora(&l.a) { Some((Some(l.b.clone()), l.a.clone())) } else if fora(&l.b) { Some((Some(l.a.clone()), l.b.clone())) } else if tick > l.inicio + 3600 { Some((None, l.a.clone())) } else { None }
    };
    if let Some((vence, perde)) = fim {
        encerrar_duelo(world, vence, &perde);
    }
}
fn encerrar_duelo(world: World<'_>, vence: Option<Id>, perde: &str) {
    let Some(l) = tranca(&LUTA).take() else { return };
    for id in [&l.a, &l.b] {
        por_id(world, id, |e| { curar(e); if e.view().is_some_and(|v| zonas::em(v.position) == Some(DUELO)) { levar(e, &chegada(DUELO)); } });
    }
    let texto = match vence {
        Some(v) => mudar(world, |d| { d.conta(&v).duelos += 1; Ok(format!("§6{} venceu {} em um duelo!", d.nome(&v), d.nome(perde))) }),
        None => ver(world, |d| format!("§6O duelo entre {} e {} terminou empatado.", d.nome(&l.a), d.nome(&l.b))),
    };
    if let Ok(t) = texto {
        anunciar(world, &t);
    }
}

// --- dano nas ilhas
/// `Some(true)` impede o golpe, `Some(false)` deixa passar e `None` devolve às regras comuns dos terrenos.
pub(super) fn golpe(world: World<'_>, vitima: Player<'_>, g: &DamageSource<'_>) -> Option<bool> {
    if let Some(impede) = torre::golpe(world, vitima, g) {
        return Some(impede);
    }
    let p = vitima.position();
    let zona = zonas::em([p.x, p.y, p.z]).filter(|_| world.dimension_id() == Some(SUPERFICIE))?;
    let tipo = g.damage_type.trim_start_matches("minecraft:");
    if tipo == "generic_kill" {
        return Some(false);
    }
    if zona == LOBBY || tipo == "fall" {
        return Some(true);
    }
    let api = API.get()?;
    let (eu, vida) = vitima.with_entity_context(|_, e| Some((hex(api.mobs.uuid(e)?), api.mobs.health(e)?.0))).flatten()?;
    let autor = g.causing.filter(|a| a.as_player().is_some()).and_then(|a| api.mobs.uuid(a)).map(hex).filter(|a| *a != eu);
    if zona != DUELO && zona != PVP {
        return Some(autor.is_some());
    }
    if zona == DUELO {
        let luta = tranca(&LUTA);
        let vale = luta.as_ref().is_some_and(|l| tique_agora() >= l.inicio && autor.as_ref().is_some_and(|a| (l.a == eu && l.b == *a) || (l.b == eu && l.a == *a)));
        if !vale {
            return Some(true);
        }
    } else if autor.as_ref().is_some_and(|a| ver(world, |d| d.mesmo_cla(a, &eu)) != Ok(false)) {
        return Some(true);
    }
    let mut quedas = tranca(&QUEDAS);
    if quedas.iter().any(|q| q.0 == eu) {
        return Some(true);
    }
    // ponytail: compara o golpe antes da armadura, então quem tem armadura cai um pouco antes do zero.
    if g.amount >= vida {
        quedas.push((eu, autor, zona));
        return Some(true);
    }
    Some(false)
}
fn tratar_quedas(world: World<'_>) {
    let quedas = std::mem::take(&mut *tranca(&QUEDAS));
    for (perde, vence, zona) in quedas {
        if zona == DUELO {
            encerrar_duelo(world, vence, &perde);
            continue;
        }
        por_id(world, &perde, |e| { curar(e); levar(e, &chegada(LOBBY)); });
        let Some(vence) = vence else {
            avisar(world, &perde, "Você caiu e voltou ao lobby. Seus itens estão com você.");
            continue;
        };
        // A mesma vítima só rende coroas de novo depois de 10 minutos.
        let rende = {
            let mut v = tranca(&VITIMAS);
            v.retain(|_, t| *t > agora());
            v.insert((vence.clone(), perde.clone()), agora() + 600).is_none()
        };
        let texto = mudar(world, |d| {
            d.conta(&vence).abates += 1;
            if rende {
                d.creditar(&vence, 3)?;
            }
            Ok(format!("§c{} derrubou {} no Campo de Batalha.", d.nome(&vence), d.nome(&perde)))
        });
        if let Ok(t) = texto {
            anunciar(world, &t);
        }
    }
}

// --- caça e masmorra
/// O que um monstro das ilhas larga para quem o derrubou.
pub(super) fn espolio(m: &living_death::Death<'_>) -> Vec<Vec<u8>> {
    let Some(zona) = m.victim.view().and_then(|v| zonas::em(v.position)).filter(|z| (BOSQUE..=MASMORRA).contains(z) && m.world.dimension_id() == Some(SUPERFICIE)) else { return Vec::new() };
    if evento::valor(m.victim.type_id()) == 0 || m.causing.is_none_or(|a| a.as_player().is_none()) {
        return Vec::new();
    }
    let (material, chance) = MATERIAIS[(zona - BOSQUE).min(2)];
    if sorte(100) < chance { item(material, 1).into_iter().collect() } else { Vec::new() }
}
fn monstros_em(api: &Api, world: World<'_>, zona: usize, f: impl Fn(Entity<'_>)) -> usize {
    let (z, r) = (&ZONAS[zona], f64::from(ZONAS[zona].raio + 20));
    let c = z.ponto(0, 0, 0);
    api.entities.entities_in(world, [c[0] - r, c[1] - 60.0, c[2] - r], [c[0] + r, c[1] + 70.0, c[2] + r], -1).into_iter()
        .filter(|n| api.entities.with_entity(world, *n, |e| { let m = evento::valor(e.type_id()) > 0 && api.mobs.kind(e).is_none(); if m { f(e); } m }) == Some(true)).count()
}
/// Nasce um monstro com nome, vida e ataque próprios. O ovo leva os dados dele.
fn nascer(world: World<'_>, pos: Pos, m: Monstro, tamanho: f64) -> bool {
    nascer_com(world, pos, m, tamanho, Vec::new())
}
fn nascer_com(world: World<'_>, pos: Pos, (tipo, nome, vida, ataque): Monstro, tamanho: f64, mais: Vec<(&'static str, Value)>) -> bool {
    let texto = |t: &str| Value::String(t.into());
    let mapa = |v: Vec<(&str, Value)>| Value::Compound(v.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
    let forca = |id: &str, base: f64| mapa(vec![("id", texto(id)), ("base", Value::Double(base))]);
    let mut corpo = vec![
        ("id", texto(&format!("minecraft:{tipo}"))), ("Health", Value::Float(f32::from(vida))),
        ("CustomName", mapa(vec![("text", texto(nome)), ("color", texto(if tamanho > 1.0 { "dark_red" } else { "red" }))])),
        ("attributes", Value::List(vec![forca("minecraft:max_health", vida.into()), forca("minecraft:attack_damage", ataque.into()), forca("minecraft:follow_range", 32.0), forca("minecraft:scale", tamanho)])),
    ];
    corpo.extend(mais);
    if tipo == "magma_cube" {
        corpo.push(("Size", Value::Int(1)));
    }
    let ovo = HashMap::from([("id", texto(&format!("minecraft:{tipo}_spawn_egg"))), ("count", Value::Int(1)), ("components", mapa(vec![("minecraft:entity_data", mapa(corpo))]))]);
    EXTRA.get().zip(fastnbt::to_bytes(&ovo).ok()).is_some_and(|(x, o)| x.ovos.spawn(world, pos, &o))
}
fn povoar(api: &Api, world: World<'_>, zona: usize, gente: &[[f64; 3]]) {
    let ha = monstros_em(api, world, zona, |_| ());
    if ha >= (8 + 5 * gente.len()).min(36) {
        return;
    }
    let (z, chegada) = (&ZONAS[zona], ZONAS[zona].entrada());
    for _ in 0..3 {
        let p = gente[usize::try_from(sorte(gente.len() as u64)).unwrap_or(0)];
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let (x, zz) = { let (a, r) = ((sorte(3600) as f64 / 10.0).to_radians(), 11.0 + sorte(12) as f64); ((p[0] + a.cos() * r).floor() as i32, (p[2] + a.sin() * r).floor() as i32) };
        let longe = |c: [f64; 2]| (f64::from(x) - c[0]).hypot(f64::from(zz) - c[1]);
        if longe([z.centro[0].into(), z.centro[1].into()]) > f64::from(z.raio - 15) || longe([chegada[0], chegada[2]]) < 13.0 {
            continue; // o acampamento é seguro e a borda também
        }
        // Só no chão: telhado e copa ficam acima.
        if let Some(y) = world.surface_height(x, zz, heightmap::MOTION_BLOCKING_NO_LEAVES).filter(|y| (CHAO + 1..=CHAO + 11).contains(y)) {
            nascer(world, Pos { x, y, z: zz }, MONSTROS[zona - BOSQUE][usize::try_from(sorte(3)).unwrap_or(0)], 1.0);
        }
    }
}
const ONDAS: usize = 6;
fn comecar_masmorra(world: World<'_>, q: &Quem<'_>, pos: [f64; 3]) -> Res {
    if zonas::em(pos) != Some(MASMORRA) {
        return Err("Vá até a masmorra com /dungeon masmorra e toque a pedra no centro do salão.".into());
    }
    if nivel_de(world, &q.id) < ZONAS[MASMORRA].nivel {
        return Err(format!("A masmorra pede o nível {}.", ZONAS[MASMORRA].nivel));
    }
    let mut onda = tranca(&ONDA);
    if onda.is_some() {
        return Err("A masmorra já começou. Lute!".into());
    }
    let falta = tranca(&DESCANSO).saturating_sub(agora());
    if falta > 0 {
        return Err(format!("A masmorra descansa. Volte em {} minutos.", falta.div_ceil(60)));
    }
    *onda = Some(Onda { numero: 0, quando: tique_agora() + 100, gente: Vec::new() });
    Ok("§cAs portas rangem. A primeira onda chega em 5 segundos.".into())
}
fn conduzir_masmorra(api: &Api, world: World<'_>, tick: u64, gente: &[Id]) {
    let mut trava = tranca(&ONDA);
    let Some(o) = trava.as_mut() else { return };
    let dizer = |t: &str| gente.iter().for_each(|id| avisar(world, id, t));
    if gente.is_empty() {
        monstros_em(api, world, MASMORRA, |e| { e.discard(); });
        *trava = None;
        return;
    }
    if tick < o.quando || (o.numero > 0 && monstros_em(api, world, MASMORRA, |_| ()) > 0) {
        return;
    }
    if o.numero == ONDAS {
        // Só recebe quem estava na onda do chefe e continua de pé no salão.
        let premiados: Vec<Id> = o.gente.iter().filter(|id| gente.contains(id)).cloned().collect();
        *trava = None;
        *tranca(&DESCANSO) = agora() + 300;
        for id in &premiados {
            let pago = por_id(world, id, |e| mudar_dando(world, e, &item(CORACAO, 1)?, |d| { d.creditar(id, 25)?; Ok(()) }));
            avisar(world, id, if matches!(pago, Some(Ok(()))) { "§6O chefe caiu!§r Você recebeu um coração de dragão e 25 coroas." } else { "O chefe caiu, mas não consegui entregar seu prêmio. Fale com um operador." });
        }
        anunciar(world, &format!("§6A Masmorra foi vencida por {} aventureiros!", premiados.len()));
        return;
    }
    o.numero += 1;
    o.quando = tick + 60;
    o.gente = gente.to_vec();
    let chefe = o.numero == ONDAS;
    let quantos = if chefe { 6 } else { 4 + 2 * o.numero + 3 * (gente.len() - 1) }.min(30);
    for i in 0..quantos {
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let (x, z) = { let a = i as f64 * std::f64::consts::TAU / quantos as f64; ((a.cos() * 18.0).round() as i32, (a.sin() * 18.0).round() as i32) };
        let c = ZONAS[MASMORRA].centro;
        nascer(world, Pos { x: c[0] + x, y: CHAO + 1, z: c[1] + z }, MONSTROS[1 + usize::from(o.numero > 2 && i % 2 == 0)][i % 3], 1.0);
    }
    if chefe {
        let vida = u16::try_from(300 + 150 * gente.len().min(5)).unwrap_or(1000);
        let c = ZONAS[MASMORRA].centro;
        nascer(world, Pos { x: c[0], y: CHAO + 1, z: c[1] - 10 }, ("wither_skeleton", "Vharok, o Rei sem Dragão", vida, 14), 2.2);
        dizer("§4§lVharok, o Rei sem Dragão, se levanta do trono!");
    } else {
        dizer(&format!("§cOnda {} de {ONDAS}: {quantos} inimigos!", o.numero));
    }
}

// --- jogos do lobby
fn jogo(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], sub: &str) -> Res {
    let eu = q.id.as_str();
    match sub {
        "luzes" => {
            let mut luz = tranca(&LUZ);
            if luz.is_some() {
                return Err("Alguém já está jogando. Espere acabar.".into());
            }
            if (pos[0] - no_lobby(-55, 0, 0).x as f64).hypot(pos[2] - f64::from(no_lobby(0, 0, -54).z)) > 9.0 {
                return Err("Este jogo fica no lobby, na parede de lâmpadas.".into());
            }
            let alvo = outra_luz(None);
            por(world, [(alvo, "minecraft:redstone_lamp[lit=true]")]);
            *luz = Some(Luz { id: eu.into(), alvo, pontos: 0, fim: tique_agora() + LUZES });
            Ok("Valendo! Clique na lâmpada acesa o mais rápido que puder. São 30 segundos.".into())
        }
        "chao" => {
            let agora = tique_agora();
            let mut c = tranca(&CHAO_SOME);
            let c = c.get_or_insert_with(|| Chao { gente: Vec::new(), inicio: agora + 300, valendo: false, caindo: Vec::new(), total: 0 });
            if c.valendo {
                return Err("A partida já começou. Entre na próxima.".into());
            }
            if c.gente.iter().any(|g| g == eu) {
                return Err("Você já está na fila.".into());
            }
            if c.gente.is_empty() {
                c.inicio = agora + 300;
                anunciar(world, &format!("§b{} abriu uma partida de Chão que Some!§r Começa em 15 segundos. Entre com /jogo chao.", q.player.name()));
            }
            c.gente.push(eu.into());
            Ok(format!("Você entrou na partida ({} na fila). Com duas pessoas ou mais, cada uma aposta {APOSTA} coroas e o último de pé leva tudo.", c.gente.len()))
        }
        "sair" => {
            tranca(&TORRE).remove(eu);
            let mut c = tranca(&CHAO_SOME);
            if let Some(c) = c.as_mut().filter(|c| !c.valendo) {
                c.gente.retain(|g| g != eu);
            }
            Ok("Você saiu da fila dos jogos.".into())
        }
        "torre" => {
            let v = placar(world, "torre", true)?;
            Ok(format!("Suba na plataforma verde para começar e pule até o topo da torre. As douradas são pontos de controle. A primeira subida do dia vale 10 coroas.{v}"))
        }
        _ => {
            let corpo = format!("Chão que Some: o piso cai debaixo dos pés; o último de pé vence.{}\n\nCaça às Luzes: acerte as lâmpadas em 30 segundos.{}\n\nCorrida da Torre: pule até o topo.{}", placar(world, "chao", false)?, placar(world, "luzes", false)?, placar(world, "torre", true)?);
            mostrar(q, "Jogos do lobby", corpo, &[("Ir ao lobby", "lobby"), ("Voltar ao mundo aberto", "mundo"), ("Entrar no Chão que Some", "jogo/chao"), ("Roleta da Sorte", "roleta"), ("Sair da fila", "jogo/sair")].map(|(a, b)| (a.into(), b.into())))
        }
    }
}
fn placar(world: World<'_>, jogo: &str, menor: bool) -> Res {
    ver(world, |d| {
        let mut v: Vec<_> = d.contas.values().filter_map(|c| Some((*c.recordes.get(jogo)?, &c.nome))).collect();
        v.sort();
        if !menor { v.reverse(); }
        v.iter().take(3).map(|(n, nome)| if menor { format!("\n  {nome}: {}", tempo(*n)) } else { format!("\n  {nome}: {n}") }).collect()
    })
}
fn tempo(tiques: u64) -> String {
    format!("{}m{:02},{:02}s", tiques / 1200, tiques / 20 % 60, tiques % 20 * 5)
}
fn outra_luz(antes: Option<Pos>) -> Pos {
    loop {
        let n = i32::try_from(sorte(25)).unwrap_or(0);
        let p = no_lobby(-57 + n % 5, 1 + n / 5, -58);
        if Some(p) != antes {
            return p;
        }
    }
}
/// Clique numa lâmpada do jogo. Verdadeiro consome o clique.
pub(super) fn clicar(c: &PreUseRay<'_>, p: Pos) -> bool {
    if torre::clicar(c, p) {
        return true;
    }
    let canto = no_lobby(-57, 1, -58);
    if p.z != canto.z || !(0..5).contains(&(p.x - canto.x)) || !(0..5).contains(&(p.y - canto.y)) || c.world.dimension_id() != Some(SUPERFICIE) {
        return false;
    }
    let mut luz = tranca(&LUZ);
    if let (Some(l), Some(api)) = (luz.as_mut(), API.get())
        && l.alvo == p
        && api.mobs.uuid(c.player).map(hex).as_deref() == Some(l.id.as_str())
    {
        l.pontos += 1;
        l.alvo = outra_luz(Some(p));
        por(c.world, [(p, "minecraft:redstone_lamp[lit=false]"), (l.alvo, "minecraft:redstone_lamp[lit=true]")]);
        som(c.world, [f64::from(p.x), f64::from(p.y), f64::from(p.z)], "minecraft:block.note_block.pling", 1.0 + 0.02 * f32::from(u8::try_from(l.pontos.min(40)).unwrap_or(40)));
        api.mobs.message(c.player, &format!("§e{} luzes", l.pontos), true);
    }
    true
}
fn conduzir_luzes(world: World<'_>, tick: u64) {
    let Some(l) = ({ let mut t = tranca(&LUZ); if t.as_ref().is_some_and(|l| tick >= l.fim) { t.take() } else { None } }) else { return };
    por(world, [(l.alvo, "minecraft:redstone_lamp[lit=false]")]);
    let texto = mudar(world, |d| {
        let novo = recorde(d.conta(&l.id), "luzes", l.pontos, false);
        let ganho = if l.pontos >= 20 { diario(d, &l.id, "luzes", 10)? } else { 0 };
        Ok(format!("§eFim! Você acertou {} luzes.{}{}", l.pontos, if novo { " É o seu recorde!" } else { "" }, if ganho > 0 { " Ganhou 10 coroas." } else { "" }))
    });
    avisar(world, &l.id, &texto.unwrap_or_else(|e| e));
}
/// Os dois pisos do Chão que Some.
const PISOS: [(i32, &str); 2] = [(12, "minecraft:white_concrete"), (6, "minecraft:light_blue_concrete")];
fn piso(world: World<'_>) {
    let disco = |h: i32, b: &'static str| (-14..=14).flat_map(move |x| (-14..=14_i32).filter(move |z| f64::from(x).hypot(f64::from(*z)) < 14.6).map(move |z| (no_lobby(78 + x, h, z), b)));
    por(world, PISOS.iter().flat_map(|(h, b)| disco(*h, b)));
}
fn conduzir_chao(api: &Api, world: World<'_>, tick: u64) {
    let mut trava = tranca(&CHAO_SOME);
    let Some(c) = trava.as_mut() else { return };
    if !c.valendo {
        c.gente.retain(|id| por_id(world, id, |_| ()).is_some());
        if c.gente.is_empty() {
            *trava = None;
            return;
        }
        if tick < c.inicio {
            if (c.inicio - tick) % 20 == 0 {
                c.gente.iter().for_each(|id| { por_id(world, id, |e| api.mobs.message(e, &format!("§bChão que Some em {}", (c.inicio - tick) / 20), true)); });
            }
            return;
        }
        if c.gente.len() > 1 {
            let pagou = mudar(world, |d| { let fila = c.gente.clone(); Ok(fila.into_iter().filter(|id| d.debitar(id, APOSTA).is_ok()).collect::<Vec<_>>()) }).unwrap_or_default();
            c.gente.iter().filter(|id| !pagou.contains(id)).for_each(|id| avisar(world, id, "Você precisa de 5 coroas guardadas para apostar."));
            c.total = APOSTA * pagou.len() as u64;
            c.gente = pagou;
            if c.gente.is_empty() {
                *trava = None;
                return;
            }
        }
        piso(world);
        let n = c.gente.len();
        for (i, id) in c.gente.iter().enumerate() {
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let (x, z) = { let a = i as f64 * std::f64::consts::TAU / n as f64; ((a.cos() * 9.0).round() as i32, (a.sin() * 9.0).round() as i32) };
            por_id(world, id, |e| levar(e, &local(ZONAS[LOBBY].ponto(78 + x, 13, z), 0.0)));
        }
        (c.valendo, c.inicio) = (true, tick + 60);
        return;
    }
    if tick < c.inicio {
        return;
    }
    let vivos: Vec<Id> = c.gente.iter().filter(|id| por_id(world, id, |e| {
        let Some(p) = e.view().map(|v| v.position) else { return false };
        #[allow(clippy::cast_possible_truncation)]
        let pe = Pos { x: p[0].floor() as i32, y: (p[1] - 0.1).floor() as i32, z: p[2].floor() as i32 };
        if PISOS.iter().any(|(h, _)| CHAO + h == pe.y) && !c.caindo.iter().any(|(q, _)| *q == pe) && nome_do_bloco(world, pe).is_some_and(|b| b.contains("concrete")) {
            por(world, [(pe, "minecraft:red_concrete")]);
            c.caindo.push((pe, tick + 9));
        }
        let c = no_lobby(78, 0, 0);
        p[1] > f64::from(CHAO + 4) && (p[0] - f64::from(c.x)).hypot(p[2] - f64::from(c.z)) < 17.0
    }) == Some(true)).cloned().collect();
    let sumir: Vec<Pos> = c.caindo.iter().filter(|b| b.1 <= tick).map(|b| b.0).collect();
    c.caindo.retain(|b| b.1 > tick);
    por(world, sumir.into_iter().map(|p| (p, "minecraft:air")));
    let sozinho = c.total == 0;
    let caiu: Vec<Id> = c.gente.iter().filter(|id| !vivos.contains(id)).cloned().collect();
    let segundos = (tick - c.inicio) / 20;
    let acabou = vivos.is_empty() || (vivos.len() == 1 && !sozinho) || segundos >= 180;
    // Se os últimos caem no mesmo tique, dividem o prêmio.
    let vencem = if vivos.is_empty() { caiu.clone() } else { vivos.clone() };
    let (total, quantos) = (c.total, vencem.len() as u64);
    c.gente.clone_from(&vivos);
    if acabou {
        *trava = None;
    }
    drop(trava);
    for id in caiu.iter().chain(if acabou { vivos.iter() } else { [].iter() }) {
        por_id(world, id, |e| levar(e, &local(ZONAS[LOBBY].ponto(46, 1, 0), -90.0)));
    }
    if !acabou {
        return;
    }
    piso(world);
    let texto = mudar(world, |d| {
        let nomes = vencem.iter().map(|id| d.nome(id).to_string()).collect::<Vec<_>>().join(" e ");
        for id in &vencem {
            recorde(d.conta(id), "chao", segundos, false);
            d.creditar(id, total / quantos.max(1))?;
        }
        Ok(if sozinho { format!("§bTreino no Chão que Some: {nomes} ficou de pé por {segundos} segundos.") } else { format!("§b{nomes} venceu o Chão que Some e levou {total} coroas!") })
    });
    if let Ok(t) = texto {
        if sozinho { vencem.iter().for_each(|id| avisar(world, id, &t)); } else { anunciar(world, &t); }
    }
}
fn subir_torre(api: &Api, world: World<'_>, e: Entity<'_>, id: &str, p: [f64; 3], tick: u64) -> Option<u64> {
    let sobre = |i: usize| { let [x, h, z] = zonas::salto(i); let c = no_lobby(x, h, z); (p[0] - f64::from(c.x) - 1.0).abs() < 1.4 && (p[2] - f64::from(c.z) - 1.0).abs() < 1.4 && (p[1] - f64::from(c.y) - 1.0).abs() < 0.3 };
    let mut t = tranca(&TORRE);
    if e.vehicle().is_some() {
        t.remove(id);
        return None;
    }
    if sobre(0) {
        if t.insert(id.into(), (0, tick)).is_none() {
            api.mobs.message(e, "§aValendo! Pule até o topo.", true);
            som(world, p, "minecraft:block.note_block.pling", 1.0);
        }
        return None;
    }
    let (feito, inicio) = *t.get(id)?;
    let proximo = feito + 10;
    if tick % 10 == 0 {
        api.mobs.message(e, &format!("§a{}", tempo(tick - inicio)), true);
    }
    if !sobre(proximo) {
        if tick > inicio + 12_000 { t.remove(id); }
        return None;
    }
    som(world, p, "minecraft:block.note_block.pling", 1.5);
    if proximo + 1 == zonas::SALTOS {
        t.remove(id);
        return Some(tick - inicio);
    }
    t.insert(id.into(), (proximo, inicio));
    None
}

// --- o livro do operador
/// Comandos de fora desta lista que um operador também usa.
const OUTROS: [(&str, &str); 9] = [
    ("/dragao fogo x y z", "Cria um dragão. Troque fogo por gelo, raio ou outro."),
    ("/dragao fogo x y z ovo", "Cria um ovo desse dragão."),
    ("/trovaal lista", "Mostra os dragões carregados."),
    ("/registro", "Quem mexeu nos blocos perto de você."),
    ("/guia", "Entrega este livro. Só operadores."),
    ("/function eldravar:erguer_zonas", "Ergue o lobby e as seis zonas. Leva alguns minutos."),
    ("/function eldravar:fundar", "Ergue Pedralva onde você está. Só em mundo novo!"),
    ("/op nome", "Dá poder de operador. /deop tira."),
    ("/whitelist add nome", "Libera a entrada de alguém, se a lista estiver ligada."),
];
fn paginas() -> Vec<String> {
    let mut linhas: Vec<(String, String)> = Vec::new();
    for so_op in [true, false] {
        for (raiz, descricao, formas) in &COMANDOS {
            for f in formas.iter().filter(|f| f.starts_with('!') == so_op) {
                linhas.push((format!("/{raiz} {}", f.trim_start_matches('!').replace('#', "")).trim_end().into(), (*descricao).into()));
            }
        }
    }
    linhas.dedup_by(|b, a| if a.1 == b.1 { b.1.clear(); a.0 += "\n"; let t = std::mem::take(&mut b.0); a.0 += &t; true } else { false });
    let mut v = vec!["§4Guia do Operador§0\n\nTodos os comandos de Eldravar.\n\nPrimeiro os que só operadores usam, depois os de todos.\n\nO que está entre < > é um nome; o resto se escreve igual.".to_string()];
    let mut pagina = String::new();
    // Uma página mostra 14 linhas de uns 19 caracteres.
    let altura = |t: &str| t.lines().map(|l| l.chars().count().div_ceil(19).max(1)).sum::<usize>();
    for (c, d) in OUTROS.iter().map(|(c, d)| ((*c).to_string(), (*d).to_string())).chain(linhas) {
        for parte in c.split('\n').collect::<Vec<_>>().chunks(8) {
            let bloco = format!("§1{}§0\n{d}\n", parte.join("\n"));
            if altura(&pagina) + altura(&bloco) > 14 && !pagina.is_empty() {
                v.push(std::mem::take(&mut pagina));
            }
            pagina += &bloco;
        }
    }
    v.push(pagina);
    v
}
/// Cada trecho leva a sua cor e nenhuma sombra. Com "§r" o jogo esquecia o estilo do livro e desenhava a letra clara e borrada.
fn pagina_pronta(p: &str) -> Value {
    let trechos = p.split('§').filter(|t| !t.is_empty()).map(|t| {
        let cor = match t.as_bytes()[0] { b'1' => "dark_blue", b'4' => "dark_red", _ => "black" };
        Value::Compound(HashMap::from([("text".to_string(), Value::String(t[1..].into())), ("color".to_string(), Value::String(cor.into())), ("shadow_color".to_string(), Value::Int(0))]))
    });
    Value::Compound(HashMap::from([("text".to_string(), Value::String(String::new())), ("extra".to_string(), Value::List(trechos.collect()))]))
}
pub(super) fn guia(world: World<'_>, q: &Quem<'_>) -> Res {
    if q.player.permission_level().is_none_or(|n| n < 2) {
        return Err("Só operadores podem usar isto.".into());
    }
    let cru = |t: Value| Value::Compound(HashMap::from([("raw".to_string(), t)]));
    let conteudo = HashMap::from([("title".to_string(), cru(Value::String("Guia do Operador".into()))), ("author".to_string(), Value::String("Eldravar".into())), ("pages".to_string(), Value::List(paginas().iter().map(|p| cru(pagina_pronta(p))).collect()))]);
    let livro = HashMap::from([("id", Value::String("minecraft:written_book".into())), ("count", Value::Int(1)), ("components", Value::Compound(HashMap::from([("minecraft:written_book_content".to_string(), Value::Compound(conteudo))])))]);
    mudar_dando(world, q.corpo, &fastnbt::to_bytes(&livro).map_err(|e| e.to_string())?, |d| { d.conta(&q.id).guia = true; Ok("Aqui está o Guia do Operador.".into()) })
}

/// O desenho é o mapa 900 do mundo, feito por `ferramentas/mapa.py`; o jogo marca nele onde a pessoa está.
pub(super) fn mapa(world: World<'_>, q: &Quem<'_>) -> Res {
    let nome = Value::Compound(HashMap::from([("text".to_string(), Value::String("Mapa de Eldravar".into())), ("color".to_string(), Value::String("gold".into())), ("italic".to_string(), Value::Byte(0))]));
    let folha = HashMap::from([("id", Value::String("minecraft:filled_map".into())), ("count", Value::Int(1)), ("components", Value::Compound(HashMap::from([("minecraft:map_id".to_string(), Value::Int(900)), ("minecraft:custom_name".to_string(), nome)])))]);
    mudar_dando(world, q.corpo, &fastnbt::to_bytes(&folha).map_err(|e| e.to_string())?, |d| { d.conta(&q.id).mapa = true; Ok("Segure o Mapa de Eldravar: a seta branca é você. Se perder, use /mapa.".into()) })
}

// --- o relógio
pub(super) fn tique(world: World<'_>, tick: u64) {
    let Some(api) = API.get() else { return };
    if world.dimension_id() != Some(SUPERFICIE) {
        return;
    }
    let mut gente: [Vec<(Id, [f64; 3])>; 7] = Default::default();
    let (mut tempos, mut livros, mut viajantes, mut presentes) = (Vec::new(), Vec::new(), Vec::new(), BTreeSet::new());
    for n in api.entities.players(world) {
        api.entities.with_entity(world, n, |e| {
            let (Some(id), Some(v)) = (api.mobs.uuid(e).map(hex), e.view()) else { return };
            if tick % 100 == 0 {
                fortalecer(e, nivel_de(world, &id));
                vestir(world, &id);
                if e.as_player().and_then(|p| p.permission_level()).is_some_and(|n| n >= 2) && ver(world, |d| d.contas.get(&id).is_some_and(|c| !c.guia)) == Ok(true) {
                    livros.push(n);
                }
                viajantes.push(n);
            }
            let acabou = tranca(&PROVAS).get(&id).filter(|p| p.1 <= tick).map(|p| p.0);
            if let Some(a) = acabou {
                tranca(&PROVAS).remove(&id);
                vestir(world, &id);
                if let Some(p) = e.as_player() {
                    p.send_message(&format!("O teste de {} acabou. Para comprar, use /efeitos.", a.nome));
                }
            }
            let uso = tranca(&VESTIDOS).get(&id).copied();
            if let Some(uso) = uso {
                enfeitar(api, world, e, &id, uso, tick);
            }
            modelar(api, world, n, e, &id, &uso.unwrap_or_default(), tick);
            presentes.insert(id.clone());
            let Some(zona) = zonas::em(v.position) else { return };
            // A ilha mais funda acaba 54 blocos abaixo do chão. Caiu da borda: volta para a chegada em vez de despencar no mundo.
            if v.position[1] < f64::from(CHAO - 58) && e.vehicle().is_none() {
                levar(e, &chegada(zona));
                return;
            }
            if zona <= DUELO && tick % 20 == 0 {
                api.efeitos.set_food_exhaustion(e, 0.0);
            }
            if zona == LOBBY && let Some(t) = subir_torre(api, world, e, &id, v.position, tick) {
                tempos.push((id.clone(), t));
            }
            gente[zona].push((id, v.position));
        });
    }
    // Saiu do servidor ou foi para outra dimensão: os modelos não ficam para trás.
    tranca(&MODELOS).retain(|id, m| {
        let fica = presentes.contains(id);
        if !fica {
            m.pecas.drain(..).for_each(|(d, _)| api.apoios.remove(world, d));
        }
        fica
    });
    for n in viajantes {
        api.entities.with_entity(world, n, |e| if let (Some(player), Some(uuid), Some(v)) = (e.as_player(), api.mobs.uuid(e), e.view()) {
            // Inventário cheio não é erro: tenta de novo daqui a pouco, sem avisar.
            let _ = trilha::cuidar(world, &Quem { player, corpo: e, uuid, id: hex(uuid) }, v.position, tick);
        });
    }
    for n in livros {
        api.entities.with_entity(world, n, |e| if let (Some(player), Some(uuid)) = (e.as_player(), api.mobs.uuid(e)) {
            match guia(world, &Quem { player, corpo: e, uuid, id: hex(uuid) }) { Ok(t) | Err(t) => player.send_message(&t) }
        });
    }
    for (id, t) in tempos {
        let texto = mudar(world, |d| {
            let novo = recorde(d.conta(&id), "torre", t, true);
            let ganho = diario(d, &id, "torre", 10)?;
            Ok(format!("§a{} chegou ao topo da torre em {}{}{}", d.nome(&id), tempo(t), if novo { ", novo recorde pessoal" } else { "" }, if ganho > 0 { " e ganhou 10 coroas!" } else { "!" }))
        });
        if let Ok(t) = texto {
            anunciar(world, &t);
        }
    }
    torre::tique(api, world, tick);
    tratar_quedas(world);
    conduzir_duelo(api, world, tick);
    conduzir_chao(api, world, tick);
    conduzir_luzes(world, tick);
    girar(api, world, tick);
    if tick % 40 == 0 {
        for zona in BOSQUE..=FORNALHA {
            if !gente[zona].is_empty() {
                povoar(api, world, zona, &gente[zona].iter().map(|g| g.1).collect::<Vec<_>>());
            }
        }
        for zona in [LOBBY, DUELO] {
            if !gente[zona].is_empty() {
                monstros_em(api, world, zona, |e| { e.discard(); });
            }
        }
    }
    if tick % 20 == 0 {
        conduzir_masmorra(api, world, tick, &gente[MASMORRA].iter().map(|g| g.0.clone()).collect::<Vec<_>>());
    }
}

#[test]
fn livro_do_operador_tem_todos_os_comandos_e_cabe_na_pagina() {
    let v = paginas();
    let tudo = v.join("\n");
    for (raiz, ..) in &COMANDOS {
        assert!(tudo.contains(&format!("/{raiz}")), "{raiz}");
    }
    assert!(v.len() < 100 && v.iter().all(|p| p.chars().count() < 1000 && p.lines().count() <= 14), "{:?}", v.iter().map(|p| p.lines().count()).max());
}
