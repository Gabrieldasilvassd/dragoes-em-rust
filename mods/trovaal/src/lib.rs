//! Trovaal: dragão de tempestade original, com quatro asas. Doma com comida, voa e solta raios.
mod estado;
mod voo;

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError},
};

use estado::Estado;
use fastnbt::Value;
use moddedmc_api::{
    Command, InterfaceUnavailable, Mod, RegistrationError, Registry, abi,
    commands::{self, Argument, Commands, Node},
    content::{self, Content, ContentEvent, World},
    entities::{self, Entities, EntitiesExtension, Entity},
    interaction::{self, Interaction, InteractionExtension, UseMob, UseResult},
    items::{self, Item, Items},
    lightning::{self, Lightning},
    mob_ai::{self, MobAi, MobAiExtension},
    mobs::{self, Mob, Mobs, MobsExtension},
    player_actions::{self, ACTION_HELD, ACTION_PRESSED, ACTION_RELEASED, PlayerActions},
    stacks::{self, Displays, ItemDisplay},
    tick_count,
};

const ID: &str = "trovaal:trovaal";
const MODELO: &str = "trovaal:trovaal_display";
const COMIDA: &str = "minecraft:glow_berries";
const RECARGA_RAIO: u64 = 60;
const ALCANCE: f64 = 40.0;

struct Api {
    content: Content,
    entities: Entities,
    mobs: Mobs,
    ai: MobAi,
    interaction: Interaction,
    items: Items,
    displays: Displays,
    lightning: Lightning,
    actions: PlayerActions,
    commands: Commands,
}
static API: OnceLock<Api> = OnceLock::new();

/// Parte do dragão que não precisa ser salva.
#[derive(Default)]
struct Vivo {
    visto: u64,
    display: i32,
    clipes: (&'static str, bool),
    quadro: Option<ItemDisplay>,
    invisivel_ate: u64,
    velocidade: [f64; 3],
    descer_ate: u64,
    raio_em: Option<u64>,
    comendo_ate: u64,
}
static VIVOS: LazyLock<Mutex<HashMap<i32, Vivo>>> = LazyLock::new(Mutex::default);

fn vivos() -> MutexGuard<'static, HashMap<i32, Vivo>> {
    VIVOS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn estado(api: &Api, mob: Entity<'_>) -> Estado {
    api.mobs.state(mob).map(|b| Estado::ler(&b)).unwrap_or_default()
}

struct Trovaal;

impl Mod for Trovaal {
    fn start(&self) -> Result<(), InterfaceUnavailable> {
        let entities = entities::require()?;
        for e in [EntitiesExtension::Movement, EntitiesExtension::RidingQueries, EntitiesExtension::WorldRandom, EntitiesExtension::CollisionBox] {
            entities.require_extension(e)?;
        }
        let mobs = mobs::require()?;
        mobs.require_extension(MobsExtension::Taming)?;
        let ai = mob_ai::require()?;
        ai.require_extension(MobAiExtension::Combat)?;
        let interaction = interaction::require()?;
        interaction.require_extension(InteractionExtension::MobUse)?;
        let actions = player_actions::require()?;
        actions.require_mounted()?;
        let _ = API.set(Api {
            content: content::require()?,
            entities,
            mobs,
            ai,
            interaction,
            items: items::require()?,
            displays: stacks::require_displays()?,
            lightning: lightning::require()?,
            actions,
            commands: commands::require()?,
        });
        Ok(())
    }

    fn register(&self, reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
        let falha = RegistrationError::InvalidDefinition;
        let api = API.get().ok_or(falha)?;
        api.mobs.add_mob(
            reg,
            &Mob {
                id: ID,
                carrier: "minecraft:ravager",
                attributes: &[
                    ("minecraft:max_health", 60.0),
                    ("minecraft:armor", 4.0),
                    ("minecraft:movement_speed", 0.28),
                    ("minecraft:follow_range", 32.0),
                    ("minecraft:step_height", 1.1),
                    ("minecraft:attack_damage", 0.0),
                    ("minecraft:fall_damage_multiplier", 0.0),
                ],
            },
        )?;
        api.ai.replace_goals(reg, ID)?;
        api.ai.on_hurt(reg, ID, |_, _, tipo, _| tipo != "minecraft:lightning_bolt")?;
        mobs::require_lifecycle().map_err(|_| falha)?.configure(reg, ID, 0, Some(tique), None)?;
        mobs::require_physics().map_err(|_| falha)?.configure(reg, ID, mover)?;
        api.interaction.on_use_mob(reg, ID, usar)?;
        api.items.add_item(
            reg,
            &Item { id: MODELO, model: "trovaal:item/trovaal", display_name: "Trovaal", carrier: "minecraft:paper" },
        )?;
        let todas = ACTION_PRESSED | ACTION_HELD | ACTION_RELEASED;
        api.actions.add(reg, "trovaal:raio", "key.trovaal.raio", "key.keyboard.r", ACTION_PRESSED, tecla)?;
        api.actions.add(reg, "trovaal:descer", "key.trovaal.descer", "key.keyboard.left.alt", todas, tecla)?;
        api.content.on_tick(reg, limpar)?;
        let numero = |parent, name, tag| Node {
            parent: Some(parent),
            name,
            argument: Argument::Integer { min: -30_000_000, max: 30_000_000 },
            tag,
        };
        let texto = |name, tag| Node { parent: None, name, argument: Argument::Literal, tag };
        api.commands.add(
            reg,
            "trovaal",
            "Cria um Trovaal em x y z, ou lista os que estão carregados",
            2,
            &[texto("criar", None), numero(0, "x", None), numero(1, "y", None), numero(2, "z", Some(1)), texto("lista", Some(2)), Node { parent: Some(0), name: "aqui", argument: Argument::Literal, tag: Some(3) }],
        )
    }

    fn command(&self, tag: u64, command: Command<'_>) -> i32 {
        let Some(api) = API.get() else { return 0 };
        let Some(world) = api.content.command_world(&command) else { return 0 };
        if tag == 2 {
            let ids: Vec<i32> = vivos().keys().copied().collect();
            let linhas: Vec<String> = ids
                .into_iter()
                .filter_map(|id| {
                    api.entities.with_entity(world, id, |mob| {
                        let e = estado(api, mob);
                        let p = mob.view().map_or([0.0; 3], |v| v.position);
                        format!("#{id} confianca={} domado={} sela={} sentado={} montado={} pos={:.1},{:.1},{:.1}", e.confianca, e.domado(), e.sela, e.sentado, !api.mobs.passengers(mob).is_empty(), p[0], p[1], p[2])
                    })
                })
                .collect();
            command.reply(&format!("trovaal: {} carregado(s) {}", linhas.len(), linhas.join(" | ")));
            return i32::try_from(linhas.len()).unwrap_or(i32::MAX);
        }
        let n = |nome| api.commands.integer(&command, nome).map(f64::from);
        let onde = if tag == 3 {
            api.commands.origin(&command).map(|o| o.0)
        } else {
            n("x").zip(n("y")).zip(n("z")).map(|((x, y), z)| [x + 0.5, y, z + 0.5])
        };
        let Some(onde) = onde else { return 0 };
        let Some(id) = api.mobs.spawn(world, ID, onde) else {
            command.reply("trovaal: não consegui criar aqui");
            return 0;
        };
        api.entities.with_entity(world, id, |mob| api.mobs.make_persistent(mob));
        command.reply(&format!("trovaal: criado #{id}"));
        1
    }
}

fn item_na_mao(click: &UseMob<'_>) -> String {
    match click.stack.read().and_then(|b| fastnbt::from_bytes::<Value>(&b).ok()) {
        Some(Value::Compound(mut nbt)) => match nbt.remove("id") {
            Some(Value::String(id)) => id,
            _ => String::new(),
        },
        _ => String::new(),
    }
}

fn usar(click: &mut UseMob<'_>) -> UseResult {
    let (Some(api), Some(player), Some(mob)) = (API.get(), click.player, click.mob) else { return UseResult::Pass };
    let Some(uuid) = api.mobs.uuid(player) else { return UseResult::Pass };
    if !click.main_hand || api.mobs.health(mob).is_none_or(|(vida, _)| vida <= 0.0) {
        return UseResult::Pass;
    }
    let item = item_na_mao(click);
    let mut e = estado(api, mob);
    let dono = e.dono_e(&uuid);
    let aviso = |t: &str| {
        api.mobs.message(player, t, true);
        UseResult::Success
    };
    if item == COMIDA {
        if e.domado() {
            if api.mobs.health(mob).is_some_and(|(vida, max)| vida >= max) {
                return aviso("O Trovaal está sem fome");
            }
            api.mobs.heal(mob, 8.0);
        } else {
            e.alimentar(uuid);
            if !api.mobs.set_state(mob, &e.gravar()) {
                return UseResult::Fail;
            }
            api.mobs.make_persistent(mob);
            // Fica parado para a pessoa conseguir dar a próxima.
            vivos().entry(mob.id()).or_default().comendo_ate = tick_count() + 100;
        }
        if !click.creative {
            click.stack.shrink(1);
        }
        mob.broadcast_event(if e.domado() { 7 } else { 6 });
        return aviso(&if e.domado() { "O Trovaal confia em você!".to_owned() } else { format!("Confiança: {}%", e.confianca) });
    }
    if !e.domado() {
        return aviso("Ele ainda não confia em você. Ofereça bagas brilhantes");
    }
    if !dono {
        return aviso("Este Trovaal já tem dono");
    }
    match item.as_str() {
        "minecraft:saddle" if !e.sela => {
            e.sela = true;
            if !api.mobs.set_state(mob, &e.gravar()) {
                return UseResult::Fail;
            }
            if !click.creative {
                click.stack.shrink(1);
            }
            aviso("Sela colocada")
        }
        "minecraft:stick" => {
            e.sentado = !e.sentado;
            api.mobs.set_state(mob, &e.gravar());
            aviso(if e.sentado { "Sentado" } else { "Seguindo você" })
        }
        _ if !e.sela => aviso("Falta a sela"),
        _ => {
            if api.mobs.passengers(mob).is_empty() && player.start_riding(mob.id(), true) {
                e.sentado = false;
                api.mobs.set_state(mob, &e.gravar());
                return aviso("Espaço sobe, Alt esquerdo desce, R solta raio");
            }
            UseResult::Pass
        }
    }
}

/// Movimento completo enquanto o dono está montado; sem ele, vale o andar comum do jogo.
fn mover(world: World<'_>, mob: Entity<'_>, _: [f64; 3]) -> bool {
    let Some(api) = API.get() else { return false };
    let Some(&cavaleiro) = api.mobs.passengers(mob).first() else {
        if let Some(v) = vivos().get_mut(&mob.id()) {
            v.velocidade = [0.0; 3];
        }
        return false;
    };
    let Some((teclas, olhar)) = api.entities.with_entity(world, cavaleiro, |p| Some((api.mobs.player_input(p)?, p.view()?))).flatten() else {
        return false;
    };
    let Some(view) = mob.view() else { return false };
    let agora = tick_count();
    let tem = |bit| teclas & bit != 0;
    let comando = voo::Comando {
        frente: f64::from(tem(abi::PLAYER_INPUT_FORWARD)) - f64::from(tem(abi::PLAYER_INPUT_BACKWARD)),
        lado: f64::from(tem(abi::PLAYER_INPUT_LEFT)) - f64::from(tem(abi::PLAYER_INPUT_RIGHT)),
        sobe: tem(abi::PLAYER_INPUT_JUMP),
        desce: false,
        corre: tem(abi::PLAYER_INPUT_SPRINT),
        guinada: f64::from(olhar.yaw),
        inclinacao: f64::from(olhar.pitch),
        no_chao: view.on_ground,
    };
    let velocidade = {
        let mut todos = vivos();
        let vivo = todos.entry(mob.id()).or_default();
        vivo.velocidade = voo::velocidade(vivo.velocidade, &voo::Comando { desce: agora < vivo.descer_ate, ..comando });
        vivo.velocidade
    };
    mob.move_by(velocidade);
    mob.reset_fall_distance();
    // O que a colisão barrou não pode acumular como velocidade.
    if let Some(depois) = mob.view()
        && let Some(vivo) = vivos().get_mut(&mob.id())
    {
        for i in 0..3 {
            if (depois.position[i] - view.position[i] - velocidade[i]).abs() > 1e-3 {
                vivo.velocidade[i] = depois.position[i] - view.position[i];
            }
        }
    }
    mob.change(&abi::EntityChange {
        mask: abi::SET_MOTION | abi::SET_YAW | abi::SET_HEAD_YAW | abi::SET_BODY_YAW,
        motion: velocidade,
        yaw: olhar.yaw,
        head_yaw: olhar.yaw,
        body_yaw: olhar.yaw,
        ..Default::default()
    });
    true
}

fn tecla(world: World<'_>, player: Entity<'_>, acao: &str, fase: u8) {
    let (Some(api), Some(montaria)) = (API.get(), player.vehicle()) else { return };
    api.entities.with_entity(world, montaria, |mob| {
        if api.mobs.kind(mob) != Some(ID) || api.mobs.passengers(mob).first() != Some(&player.id()) {
            return;
        }
        let agora = tick_count();
        if acao == "trovaal:descer" {
            vivos().entry(mob.id()).or_default().descer_ate = if fase == ACTION_RELEASED { 0 } else { agora + 12 };
            return;
        }
        if vivos().get(&mob.id()).and_then(|v| v.raio_em).is_some_and(|t| agora < t + RECARGA_RAIO) {
            api.mobs.message(player, "O raio ainda está carregando", true);
            return;
        }
        let Some(alvo) = mirar(api, world, player, mob) else {
            api.mobs.message(player, "Nada na mira", true);
            return;
        };
        if api.lightning.spawn(world, alvo, 0) {
            vivos().entry(mob.id()).or_default().raio_em = Some(agora);
        }
    });
}

/// Primeira criatura ou bloco na linha do olhar. Nunca tão perto que atinja o próprio cavaleiro.
fn mirar(api: &Api, world: World<'_>, player: Entity<'_>, mob: Entity<'_>) -> Option<[f64; 3]> {
    let v = player.view()?;
    let olho = [v.position[0], v.position[1] + player.eye_height().unwrap_or(1.62), v.position[2]];
    let dir = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
    let ponto = |d: f64| std::array::from_fn::<f64, 3, _>(|i| olho[i] + dir[i] * d);
    let mut d = 6.0;
    while d <= ALCANCE {
        let p = ponto(d);
        let criatura = api.entities.entities_in(world, p.map(|c| c - 0.8), p.map(|c| c + 0.8), mob.id()).into_iter().find_map(|id| {
            api.entities
                .with_entity(world, id, |e| (id != player.id() && e.view()?.kind & abi::ENTITY_LIVING != 0).then(|| e.view().map(|v| v.position)).flatten())
                .flatten()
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

fn tique(world: World<'_>, mob: Entity<'_>) {
    let Some(api) = API.get() else { return };
    let (Some(view), e, agora) = (mob.view(), estado(api, mob), tick_count()) else { return };
    let montado = !api.mobs.passengers(mob).is_empty();
    if !montado && (agora + mob.id().unsigned_abs() as u64).is_multiple_of(20) {
        passear(api, world, mob, &e, view.position);
    }
    desenhar(api, world, mob, &e, view, montado, agora);
}

fn passear(api: &Api, world: World<'_>, mob: Entity<'_>, e: &Estado, aqui: [f64; 3]) {
    if e.sentado {
        api.ai.stop(mob);
        return;
    }
    if let Some(dono) = e.domado().then_some(e.dono).flatten() {
        let onde = api.mobs.by_uuid(world, &dono).and_then(|id| api.entities.with_entity(world, id, |p| p.view().map(|v| v.position)).flatten());
        if let Some(p) = onde {
            let longe = (p[0] - aqui[0]).hypot(p[2] - aqui[2]);
            if longe > 8.0 {
                api.ai.walk_to(mob, p, 1.3);
            } else if longe < 5.0 {
                api.ai.stop(mob);
            }
            return;
        }
    }
    if vivos().get(&mob.id()).is_some_and(|v| v.comendo_ate > tick_count()) {
        api.ai.stop(mob);
        return;
    }
    let sorteio = |n| mob.world_random_int(n).unwrap_or(0);
    if !api.ai.navigating(mob) && sorteio(6) == 0 {
        let alvo = [aqui[0] + f64::from(sorteio(21) - 10), aqui[1], aqui[2] + f64::from(sorteio(21) - 10)];
        api.ai.walk_to(mob, alvo, 0.8);
    }
}

fn pilha(clipe: &str, raio: bool, montaria: i32) -> Vec<u8> {
    let texto = |s: &str| Value::String(s.to_owned());
    let mut clipes = HashMap::from([("corpo".to_owned(), texto(clipe))]);
    if raio {
        clipes.insert("ataque".to_owned(), texto("raio"));
    }
    let dados = HashMap::from([
        ("moddedmc:rig_clip".to_owned(), texto(clipe)),
        ("moddedmc:rig_clips".to_owned(), Value::Compound(clipes)),
        ("moddedmc:rig_mount".to_owned(), Value::Int(montaria)),
    ]);
    fastnbt::to_bytes(&HashMap::from([
        ("id", texto(MODELO)),
        ("count", Value::Int(1)),
        ("components", Value::Compound(HashMap::from([("minecraft:custom_data".to_owned(), Value::Compound(dados))]))),
    ]))
    .expect("a pilha tem campos fixos")
}

/// O corpo visível é um modelo animado que acompanha o animal invisível que carrega a física.
fn desenhar(api: &Api, world: World<'_>, mob: Entity<'_>, e: &Estado, view: abi::EntityView, montado: bool, agora: u64) {
    let mut todos = vivos();
    let vivo = todos.entry(mob.id()).or_default();
    vivo.visto = agora;
    let plano = view.motion[0].hypot(view.motion[2]);
    let clipe = match (view.on_ground, montado) {
        (true, false) if e.sentado => "sentar",
        (true, _) if plano > 0.03 => "andar",
        (true, _) => "parado",
        (false, _) if plano < 0.15 => "pairar",
        (false, _) if view.motion[1] < -0.05 => "planar",
        _ => "voar",
    };
    let clipes = (clipe, vivo.raio_em.is_some_and(|t| agora < t + 12));
    // O jogo já gira itens expostos em 180 graus, então o modelo (que olha para -Z) fica de frente.
    let (sen, cos) = (f64::from(-view.body_yaw).to_radians() / 2.0).sin_cos();
    let quadro = ItemDisplay { position: view.position, rotation: [0.0, sen as f32, 0.0, cos as f32], scale: 1.0, context: 0, interpolation: 2 };
    let vivo_ainda = vivo.display != 0
        && (vivo.quadro == Some(quadro) || api.displays.update(world, vivo.display, &quadro))
        && (vivo.clipes == clipes || api.displays.set_item(world, vivo.display, &pilha(clipe, clipes.1, mob.id())));
    if !vivo_ainda {
        api.displays.remove(world, vivo.display);
        vivo.display = api.displays.spawn_item(world, &pilha(clipe, clipes.1, mob.id()), &quadro).unwrap_or(0);
    }
    vivo.quadro = Some(quadro);
    vivo.clipes = clipes;
    if agora >= vivo.invisivel_ate {
        vivo.invisivel_ate = agora + 40;
        drop(todos);
        mob.add_effect("minecraft:invisibility", 80, 0, true, false);
    }
}

/// Tira o desenho de quem morreu ou foi descarregado.
fn limpar(world: World<'_>, _: u64, _: &[ContentEvent]) {
    let Some(api) = API.get() else { return };
    let agora = tick_count();
    vivos().retain(|_, v| {
        let sumiu = agora.saturating_sub(v.visto);
        if sumiu > 5 && v.display != 0 {
            api.displays.remove(world, v.display); // roda uma vez por dimensão, até sair do mapa
        }
        sumiu <= 40
    });
}

moddedmc_api::export_mod!(Trovaal);
