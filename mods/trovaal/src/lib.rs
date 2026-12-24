//! Dragões de Eldravar: domam com comida, voam com o dono e atacam. As raças ficam em `racas.rs`.
mod estado;
mod forja;
mod racas;
mod voo;

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError},
};

use estado::{CHOCO, DESCANSO, Estado, Fase, herdar};
use racas::{Poder, RACAS, Raca};
use fastnbt::Value;
use moddedmc_api::{
    Command, InterfaceUnavailable, Mod, Pos, RegistrationError, Registry, abi,
    commands::{self, Argument, Commands, Node},
    content::{self, Content, ContentEvent, World},
    effects::{self, Effects},
    entities::{self, Entities, EntitiesExtension, Entity},
    interaction::{self, Interaction, InteractionExtension, UseMob, UseOnBlock, UseResult},
    items::{self, Item, Items},
    lightning::{self, Lightning},
    mob_ai::{self, MobAi, MobAiExtension},
    mobs::{self, Mob, MobHealth, Mobs, MobsExtension, Spawn, SpawnCategory, SpawnCheck, SpawnLocation},
    player_actions::{self, ACTION_HELD, ACTION_PRESSED, ACTION_RELEASED, PlayerActions},
    stacks::{self, Displays, ItemDisplay},
    tick_count,
};

const RIG_OVO: &str = "trovaal:rig_ovo";
const RECARGA: u64 = 60;
const ALCANCE: f64 = 40.0;
const ALCANCE_JATO: f64 = 18.0;
const DURACAO_JATO: u64 = 24;
/// Um dragão selvagem só aparece longe de outro, para não lotar o mundo.
const DISTANCIA_ENTRE_SELVAGENS: f64 = 160.0;

struct Api {
    content: Content,
    entities: Entities,
    mobs: Mobs,
    saude: MobHealth,
    ai: MobAi,
    interaction: Interaction,
    items: Items,
    displays: Displays,
    effects: Effects,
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
    clipes: (&'static str, bool, bool, u8),
    quadro: Option<ItemDisplay>,
    invisivel_ate: u64,
    velocidade: [f64; 3],
    descer_ate: u64,
    ataque_em: Option<u64>,
    comendo_ate: u64,
    /// Procurando par até este instante.
    amor_ate: u64,
    escova_em: u64,
    nivel: u16,
}
static VIVOS: LazyLock<Mutex<HashMap<i32, Vivo>>> = LazyLock::new(Mutex::default);

fn vivos() -> MutexGuard<'static, HashMap<i32, Vivo>> {
    VIVOS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn estado(api: &Api, mob: Entity<'_>) -> Estado {
    api.mobs.state(mob).map(|b| Estado::ler(&b)).unwrap_or_default()
}

fn raca(api: &Api, mob: Entity<'_>) -> Option<&'static Raca> {
    api.mobs.kind(mob).and_then(racas::por_id)
}

/// Cor herdada dos pais ou, no selvagem, tirada do identificador, que nunca muda.
fn indice_cor(api: &Api, mob: Entity<'_>, e: &Estado) -> u8 {
    e.cor.unwrap_or_else(|| api.mobs.uuid(mob).map_or(0, |u| u[15]))
}

fn cor(api: &Api, mob: Entity<'_>, r: &Raca, e: &Estado) -> &'static str {
    r.cores.get(usize::from(indice_cor(api, mob, e)) % r.cores.len().max(1)).copied().unwrap_or("")
}

fn femea(api: &Api, mob: Entity<'_>) -> bool {
    api.mobs.uuid(mob).is_some_and(|u| u[14] & 1 == 0)
}

fn avisar_dono(api: &Api, world: World<'_>, e: &Estado, texto: &str) {
    if let Some(id) = e.dono.and_then(|d| api.mobs.by_uuid(world, &d)) {
        api.entities.with_entity(world, id, |p| api.mobs.message(p, texto, false));
    }
}

/// Uma pilha com dados próprios do ovo quando houver.
fn item_simples(id: &str, ovo: Option<(u8, u16)>) -> Vec<u8> {
    let mut campos = HashMap::from([("id", Value::String(id.to_owned())), ("count", Value::Int(1))]);
    if let Some((cor, choco)) = ovo {
        let dados = HashMap::from([("cor".to_owned(), Value::Int(cor.into())), ("choco".to_owned(), Value::Int(choco.into()))]);
        campos.insert("components", Value::Compound(HashMap::from([("minecraft:custom_data".to_owned(), Value::Compound(dados))])));
    }
    fastnbt::to_bytes(&campos).expect("a pilha tem campos fixos")
}

struct Trovaal;

impl Mod for Trovaal {
    fn start(&self) -> Result<(), InterfaceUnavailable> {
        let entities = entities::require()?;
        for e in [EntitiesExtension::Movement, EntitiesExtension::RidingQueries, EntitiesExtension::WorldRandom, EntitiesExtension::CollisionBox, EntitiesExtension::Carriers] {
            entities.require_extension(e)?;
        }
        let mobs = mobs::require()?;
        mobs.require_extension(MobsExtension::Taming)?;
        mobs.require_extension(MobsExtension::NaturalSpawns)?;
        let saude = mobs::require_health()?;
        saude.require_attributes()?;
        items::require_defaults()?;
        let effects = effects::require()?;
        effects.require_mob_sounds()?;
        let ai = mob_ai::require()?;
        ai.require_extension(MobAiExtension::Combat)?;
        let interaction = interaction::require()?;
        interaction.require_extension(InteractionExtension::MobUse)?;
        interaction.require_extension(InteractionExtension::BlockUse)?;
        let actions = player_actions::require()?;
        actions.require_mounted()?;
        let _ = API.set(Api {
            content: content::require()?,
            entities,
            mobs,
            saude,
            ai,
            interaction,
            items: items::require()?,
            displays: stacks::require_displays()?,
            effects,
            lightning: lightning::require()?,
            actions,
            commands: commands::require()?,
        });
        Ok(())
    }

    fn register(&self, reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
        let falha = RegistrationError::InvalidDefinition;
        let api = API.get().ok_or(falha)?;
        for r in &RACAS {
            api.mobs.add_mob(
                reg,
                &Mob {
                    id: r.id,
                    carrier: "minecraft:ravager",
                    attributes: &[
                        ("minecraft:max_health", r.vida),
                        ("minecraft:armor", 4.0),
                        ("minecraft:movement_speed", 0.28),
                        ("minecraft:follow_range", 32.0),
                        ("minecraft:step_height", 1.1),
                        ("minecraft:attack_damage", 0.0),
                        ("minecraft:fall_damage_multiplier", 0.0),
                        ("minecraft:scale", 1.0),
                    ],
                },
            )?;
            api.ai.replace_goals(reg, r.id)?;
            api.ai.on_hurt(reg, r.id, |_, mob, tipo, _| tipo != "minecraft:lightning_bolt" && API.get().is_none_or(|api| estado(api, mob).choco == 0 || tipo.contains("kill")))?;
            mobs::require_lifecycle().map_err(|_| falha)?.configure(reg, r.id, 0, Some(tique), None)?;
            mobs::require_physics().map_err(|_| falha)?.configure(reg, r.id, mover)?;
            api.effects.mob_sounds(reg, r.id, "minecraft:entity.ender_dragon.ambient", "minecraft:entity.ender_dragon.hurt", "minecraft:entity.ender_dragon.growl", "")?;
            api.interaction.on_use_mob(reg, r.id, usar)?;
            api.items.add_item(reg, &Item { id: r.modelo, model: r.icone, display_name: r.titulo, carrier: "minecraft:paper" })?;
            api.items.add_item(reg, &Item { id: r.ovo, model: &r.ovo.replace(':', ":item/"), display_name: &format!("Ovo de {}", r.titulo), carrier: "minecraft:paper" })?;
            if !r.biomas.is_empty() {
                let lugar = Spawn { kind: r.id, biomes: r.biomas, category: SpawnCategory::Creature, weight: 3, min_count: 1, max_count: 1, location: SpawnLocation::OnGround, carrier_rules: false };
                api.mobs.add_spawn(reg, &lugar, pode_nascer)?;
            }
        }
        api.items.add_item(reg, &Item { id: RIG_OVO, model: "trovaal:item/ovo_trovaal", display_name: "Ovo", carrier: "minecraft:paper" })?;
        forja::registrar(reg, api.items, items::require_defaults().map_err(|_| falha)?)?;
        api.interaction.on_use_on_block(reg, por_ovo)?;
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
            &[texto("criar", None), numero(0, "x", None), numero(1, "y", None), numero(2, "z", Some(1)), texto("lista", Some(2)), Node { parent: Some(0), name: "aqui", argument: Argument::Literal, tag: Some(3) }, texto("tempo", None), Node { parent: Some(6), name: "segundos", argument: Argument::Integer { min: 1, max: 36_000 }, tag: Some(4) }],
        )?;
        let nos: Vec<Node<'_>> = RACAS
            .iter()
            .zip(0u64..)
            .flat_map(|(r, i)| {
                let nome = u32::try_from(i * 6).expect("são poucas raças");
                [texto(r.nome, Some(100 + i)), numero(nome, "x", None), numero(nome + 1, "y", None), numero(nome + 2, "z", Some(200 + i)), Node { parent: Some(nome), name: "ovo", argument: Argument::Literal, tag: Some(300 + i) }, Node { parent: Some(nome), name: "casal", argument: Argument::Literal, tag: Some(400 + i) }]
            })
            .collect();
        api.commands.add(reg, "dragao", "Cria um dragão da raça escolhida onde você está, ou em x y z", 2, &nos)
    }

    fn command(&self, tag: u64, command: Command<'_>) -> i32 {
        let Some(api) = API.get() else { return 0 };
        let Some(world) = api.content.command_world(&command) else { return 0 };
        let n = |nome| api.commands.integer(&command, nome).map(f64::from);
        if tag == 4 {
            let segundos = api.commands.integer(&command, "segundos").and_then(|s| u32::try_from(s).ok()).unwrap_or(0);
            let ids: Vec<i32> = vivos().keys().copied().collect();
            for id in &ids {
                api.entities.with_entity(world, *id, |mob| envelhecer(api, world, mob, segundos));
            }
            command.reply(&format!("trovaal: {segundos}s passaram para {} dragão(ões)", ids.len()));
            return 1;
        }
        if tag == 2 {
            let ids: Vec<i32> = vivos().keys().copied().collect();
            let linhas: Vec<String> = ids
                .into_iter()
                .filter_map(|id| {
                    api.entities.with_entity(world, id, |mob| {
                        let (e, r) = (estado(api, mob), raca(api, mob));
                        let p = mob.view().map_or([0.0; 3], |v| v.position);
                        format!("#{id} {} cor={} confianca={} domado={} sela={} sentado={} montado={} fase={} nivel={} fome={} humor={} sexo={} choco={} pos={:.1},{:.1},{:.1}", r.map_or("?", |r| r.nome), r.map_or("", |r| cor(api, mob, r, &e)), e.confianca, e.domado(), e.sela, e.sentado, !api.mobs.passengers(mob).is_empty(), e.fase().nome(), e.nivel(), e.fome, e.humor, if femea(api, mob) { 'F' } else { 'M' }, e.choco, p[0], p[1], p[2])
                    })
                })
                .collect();
            command.reply(&format!("trovaal: {} carregado(s) {}", linhas.len(), linhas.join(" | ")));
            return i32::try_from(linhas.len()).unwrap_or(i32::MAX);
        }
        let r = RACAS.get(usize::try_from(tag % 100).unwrap_or(0)).filter(|_| tag >= 100).unwrap_or(&RACAS[0]);
        let onde = if tag == 3 || (100..200).contains(&tag) || tag >= 300 {
            // Uma fração abaixo do piso e o dragão nasceria dentro do bloco, atravessando o chão.
            api.commands.origin(&command).map(|([x, y, z], _)| [x, y.ceil(), z])
        } else {
            n("x").zip(n("y")).zip(n("z")).map(|((x, y), z)| [x + 0.5, y, z + 0.5])
        };
        let Some(onde) = onde else { return 0 };
        if tag >= 400 {
            return casal(api, world, &command, r, onde);
        }
        let Some(id) = api.mobs.spawn(world, r.id, onde) else {
            command.reply("trovaal: não consegui criar aqui");
            return 0;
        };
        api.entities.with_entity(world, id, |mob| {
            api.mobs.make_persistent(mob);
            if tag >= 300 {
                api.mobs.set_state(mob, &Estado::ovo(None, None, CHOCO).gravar());
            }
        });
        command.reply(&format!("{}: criado #{id}", r.nome));
        1
    }
}

/// Um macho e uma fêmea adultos, já mansos e selados para quem usou o comando.
fn casal(api: &Api, world: World<'_>, command: &Command<'_>, r: &Raca, onde: [f64; 3]) -> i32 {
    let Some(dono) = command.player.and_then(|p| p.with_entity_context(|_, corpo| api.mobs.uuid(corpo)).flatten()) else {
        command.reply("Este comando é para jogadores");
        return 0;
    };
    let e = Estado { dono: Some(dono), confianca: 100, sela: true, sentado: true, fome: 100, humor: 100, ..Estado::default() };
    let mut feitos = 0;
    for (quer_femea, lado) in [(true, -3.0), (false, 3.0)] {
        // O sexo vem do identificador sorteado pelo jogo: tenta até sair o que falta.
        for _ in 0..40 {
            let Some(id) = api.mobs.spawn(world, r.id, [onde[0] + lado, onde[1], onde[2]]) else { break };
            let serve = api.entities.with_entity(world, id, |mob| {
                if femea(api, mob) != quer_femea {
                    mob.discard();
                    return false;
                }
                api.mobs.make_persistent(mob);
                api.mobs.set_state(mob, &e.gravar())
            });
            if serve == Some(true) {
                feitos += 1;
                break;
            }
        }
    }
    command.reply(&format!("{}: casal com {feitos} dragões", r.nome));
    feitos
}

fn ler_pilha(pilha: Option<Vec<u8>>) -> HashMap<String, Value> {
    match pilha.and_then(|b| fastnbt::from_bytes::<Value>(&b).ok()) {
        Some(Value::Compound(nbt)) => nbt,
        _ => HashMap::new(),
    }
}

/// Põe o ovo no chão. Quem pôs vira dono do filhote.
fn por_ovo(uso: &mut UseOnBlock<'_>) -> UseResult {
    let (Some(api), Some(player)) = (API.get(), uso.player) else { return UseResult::Pass };
    let Some(r) = RACAS.iter().find(|r| r.ovo == uso.item) else { return UseResult::Pass };
    if uso.face != 1 {
        api.mobs.message(player, "Coloque o ovo no chão", true);
        return UseResult::Fail;
    }
    let nbt = ler_pilha(uso.stack.read());
    let dado = |nome: &str| {
        let Some(Value::Compound(c)) = nbt.get("components") else { return None };
        let Some(Value::Compound(d)) = c.get("minecraft:custom_data") else { return None };
        d.get(nome).and_then(Value::as_i64)
    };
    let cor = dado("cor").and_then(|n| u8::try_from(n).ok());
    let choco = dado("choco").and_then(|n| u16::try_from(n).ok()).unwrap_or(CHOCO);
    let onde = [f64::from(uso.position.x) + 0.5, f64::from(uso.position.y) + 1.0, f64::from(uso.position.z) + 0.5];
    if !botar(api, uso.world, r, onde, &Estado::ovo(api.mobs.uuid(player), cor, choco)) {
        return UseResult::Fail;
    }
    if !uso.creative {
        uso.stack.shrink(1);
    }
    api.mobs.message(player, "Fique por perto. Fogo, lava ou lanternas ao lado chocam três vezes mais rápido", true);
    UseResult::Success
}

fn botar(api: &Api, world: World<'_>, r: &Raca, onde: [f64; 3], e: &Estado) -> bool {
    let Some(id) = api.mobs.spawn(world, r.id, onde) else { return false };
    api.entities
        .with_entity(world, id, |ovo| {
            api.mobs.make_persistent(ovo);
            api.mobs.set_state(ovo, &e.gravar())
        })
        .unwrap_or(false)
}

fn usar(click: &mut UseMob<'_>) -> UseResult {
    let (Some(api), Some(player), Some(mob)) = (API.get(), click.player, click.mob) else { return UseResult::Pass };
    let (Some(uuid), Some(r)) = (api.mobs.uuid(player), raca(api, mob)) else { return UseResult::Pass };
    if !click.main_hand || api.mobs.health(mob).is_none_or(|(vida, _)| vida <= 0.0) {
        return UseResult::Pass;
    }
    let item = match ler_pilha(click.stack.read()).remove("id") {
        Some(Value::String(id)) => id,
        _ => String::new(),
    };
    let mut e = estado(api, mob);
    let agora = tick_count();
    let dono = e.dono_e(&uuid);
    let aviso = |t: &str| {
        api.mobs.message(player, t, true);
        UseResult::Success
    };
    if e.fase() == Fase::Ovo {
        if !click.sneaking {
            return aviso(&format!("Ovo de {}: faltam {} min. Agache e clique para pegar", r.titulo, e.choco.div_ceil(60)));
        }
        if (e.dono.is_some() && !dono) || !api.interaction.give(player, &item_simples(r.ovo, Some((indice_cor(api, mob, &e), e.choco)))) {
            return aviso("Este ovo é de outra pessoa");
        }
        mob.discard();
        return UseResult::Success;
    }
    if item == r.comida {
        let ja_era = e.domado();
        if ja_era && e.fome > 90 && api.mobs.health(mob).is_some_and(|(vida, max)| vida >= max) {
            return aviso(&format!("{}: sem fome agora", r.titulo));
        }
        e.alimentar(uuid);
        if !api.mobs.set_state(mob, &e.gravar()) {
            return UseResult::Fail;
        }
        api.mobs.heal(mob, 8.0);
        api.mobs.make_persistent(mob);
        // Fica parado para a pessoa conseguir dar a próxima.
        vivos().entry(mob.id()).or_default().comendo_ate = agora + 100;
        if !click.creative {
            click.stack.shrink(1);
        }
        mob.broadcast_event(if e.domado() { 7 } else { 6 });
        return aviso(&match (ja_era, e.domado()) {
            (true, _) => format!("Fome matada: {}%", e.fome),
            (_, true) => format!("{}: agora confia em você!", r.titulo),
            _ => format!("Confiança: {}%", e.confianca),
        });
    }
    if !e.domado() {
        return aviso(&format!("{}: ainda não confia em você. Ofereça {}", r.titulo, r.comida_nome));
    }
    if !dono {
        return aviso("Este dragão já tem dono");
    }
    let coracoes = || api.effects.particles(click.world, "minecraft:heart", mob.view().map_or([0.0; 3], |v| [v.position[0], v.position[1] + 1.8, v.position[2]]), [0.8, 0.4, 0.8], 0.02, 8);
    match item.as_str() {
        "" if click.sneaking => {
            let vida = api.mobs.health(mob).unwrap_or_default();
            let sexo = if femea(api, mob) { "fêmea" } else { "macho" };
            aviso(&format!("{} {sexo}, {} nível {} | vida {:.0}/{:.0} | comida {}% | humor {}%", r.titulo, e.fase().nome(), e.nivel(), vida.0, vida.1, e.fome, e.humor))
        }
        "minecraft:stick" => {
            e.sentado = !e.sentado;
            api.mobs.set_state(mob, &e.gravar());
            aviso(if e.sentado { "Sentado" } else { "Seguindo você" })
        }
        "minecraft:brush" => {
            if vivos().get(&mob.id()).is_some_and(|v| agora < v.escova_em) {
                return aviso("Já está limpinho. Volte daqui a pouco");
            }
            e.escovar();
            api.mobs.set_state(mob, &e.gravar());
            vivos().entry(mob.id()).or_default().escova_em = agora + 600;
            coracoes();
            aviso(&format!("Ele adorou! Humor {}%", e.humor))
        }
        "minecraft:golden_carrot" => {
            if !e.pode_criar() {
                return aviso("Para ter filhotes: adulto, bem alimentado, feliz e descansado da última ninhada");
            }
            vivos().entry(mob.id()).or_default().amor_ate = agora + 1200;
            if !click.creative {
                click.stack.shrink(1);
            }
            coracoes();
            aviso("Procurando par. Dê cenoura dourada a outro da mesma raça, do sexo oposto")
        }
        "minecraft:glass_bottle" => {
            if !e.crescido() || e.idade < e.sangue_em || api.mobs.health(mob).is_none_or(|(vida, _)| vida < 30.0) {
                return aviso("Só de um adulto saudável, uma vez a cada 20 minutos");
            }
            (e.sangue_em, e.humor) = (e.idade + DESCANSO, e.humor.saturating_sub(20));
            if !api.mobs.set_state(mob, &e.gravar()) {
                return UseResult::Fail;
            }
            if !click.creative {
                click.stack.shrink(1);
            }
            api.saude.set(mob, api.mobs.health(mob).map_or(1.0, |(vida, _)| vida - 15.0));
            api.interaction.give(player, &item_simples(r.sangue, None));
            aviso("Você colheu um frasco de sangue de dragão")
        }
        _ if !e.crescido() => aviso(&format!("{}: ainda não cresceu o bastante para montar", e.fase().nome())),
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
        _ if !e.sela => aviso("Falta a sela"),
        _ => {
            if api.mobs.passengers(mob).is_empty() && player.start_riding(mob.id(), true) {
                e.sentado = false;
                api.mobs.set_state(mob, &e.gravar());
                return aviso("Espaço sobe, Alt esquerdo desce, R ataca");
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
        ritmo: raca(api, mob).map_or(1.0, |r| r.ritmo) * if estado(api, mob).faminto() { 0.6 } else { 1.0 },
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
        let Some(r) = raca(api, mob).filter(|_| api.mobs.passengers(mob).first() == Some(&player.id())) else { return };
        let agora = tick_count();
        if acao == "trovaal:descer" {
            vivos().entry(mob.id()).or_default().descer_ate = if fase == ACTION_RELEASED { 0 } else { agora + 12 };
            return;
        }
        if vivos().get(&mob.id()).and_then(|v| v.ataque_em).is_some_and(|t| agora < t + RECARGA) {
            api.mobs.message(player, "O ataque ainda está carregando", true);
            return;
        }
        let mut e = estado(api, mob);
        if e.faminto() {
            api.mobs.message(player, "Seu dragão está fraco de fome", true);
            return;
        }
        let som = |nome| api.effects.play_sound(world, player.view().map_or([0.0; 3], |v| v.position), nome, abi::SOUND_NEUTRAL, 2.0, 1.0);
        let feito = match &r.poder {
            Poder::Jato { som: nome, .. } => som(nome), // o tique solta o jato enquanto ele durar
            poder => {
                let Some(alvo) = mirar(api, world, player, mob, ALCANCE) else {
                    api.mobs.message(player, "Nada na mira", true);
                    return;
                };
                match poder {
                    Poder::Estouro { particula, som: nome, dano, raio, efeito } => {
                        rastro(api, world, player, alvo, particula, 0.1, 3);
                        api.effects.particles(world, particula, alvo, [raio * 0.4; 3], 0.08, 60);
                        api.effects.particles(world, "minecraft:explosion", alvo, [0.5; 3], 0.0, 3);
                        if atingir(api, world, player, mob, alvo, *raio, *dano * e.forca(), 0, efeito) {
                            e.ganhar(5);
                            api.mobs.set_state(mob, &e.gravar());
                        }
                        som(nome)
                    }
                    _ => api.lightning.spawn(world, alvo, 0),
                }
            }
        };
        if feito {
            vivos().entry(mob.id()).or_default().ataque_em = Some(agora);
        }
    });
}

/// Partículas da boca do dragão até o alvo.
fn rastro(api: &Api, world: World<'_>, player: Entity<'_>, alvo: [f64; 3], particula: &str, abre: f64, quantas: u32) {
    let Some(v) = player.view() else { return };
    let frente = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
    let boca: [f64; 3] = std::array::from_fn(|i| v.position[i] + frente[i] * 3.0 + if i == 1 { 0.6 } else { 0.0 });
    let longe = (0..3).map(|i| (alvo[i] - boca[i]).powi(2)).sum::<f64>().sqrt();
    let passos = (longe / 0.8).ceil().clamp(1.0, 50.0);
    let mut k = 0.0;
    while k <= passos {
        let p = std::array::from_fn(|i| boca[i] + (alvo[i] - boca[i]) * k / passos);
        api.effects.particles(world, particula, p, [abre * (0.3 + k / passos); 3], 0.02, quantas);
        k += 1.0;
    }
}

/// Machuca quem está perto do ponto. O golpe conta como sendo do jogador, então valem as regras de combate do reino.
#[allow(clippy::too_many_arguments)]
fn atingir(api: &Api, world: World<'_>, player: Entity<'_>, mob: Entity<'_>, ponto: [f64; 3], raio: f64, dano: f32, queima: u32, efeito: &str) -> bool {
    let mut acertou = false;
    for id in api.entities.entities_in(world, ponto.map(|c| c - raio), ponto.map(|c| c + raio), mob.id()) {
        if id == player.id() {
            continue;
        }
        api.entities.with_entity(world, id, |alvo| {
            if alvo.view().is_some_and(|v| v.kind & abi::ENTITY_LIVING != 0) && alvo.hurt_by(player.id(), "minecraft:player_attack", dano) == Some(true) {
                acertou = true;
                if queima > 0 {
                    api.mobs.set_on_fire(alvo, queima);
                }
                if !efeito.is_empty() {
                    alvo.add_effect(efeito, 100, 1, false, true);
                }
            }
        });
    }
    acertou
}

fn jato(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, passou: u64) {
    let (Poder::Jato { particula, queima, efeito, .. }, Some(&cavaleiro)) = (&r.poder, api.mobs.passengers(mob).first()) else { return };
    api.entities.with_entity(world, cavaleiro, |player| {
        let Some(v) = player.view() else { return };
        let dir = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
        let fim = mirar(api, world, player, mob, ALCANCE_JATO).unwrap_or_else(|| std::array::from_fn(|i| v.position[i] + dir[i] * ALCANCE_JATO));
        rastro(api, world, player, fim, particula, 0.7, 4);
        if passou.is_multiple_of(6) {
            let mut e = estado(api, mob);
            if atingir(api, world, player, mob, fim, 2.0, 5.0 * e.forca(), *queima, efeito) {
                e.ganhar(2);
                api.mobs.set_state(mob, &e.gravar());
            }
        }
    });
}

/// Selvagem nasce em lugar aberto, um por vez e longe dos outros dragões.
fn pode_nascer(world: World<'_>, onde: &SpawnCheck<'_>) -> bool {
    let Some(api) = API.get() else { return false };
    let p = [f64::from(onde.position.x) + 0.5, f64::from(onde.position.y), f64::from(onde.position.z) + 0.5];
    !onde.chunk_generation
        && vivos().values().filter_map(|v| v.quadro).all(|q| (q.position[0] - p[0]).hypot(q.position[2] - p[2]) > DISTANCIA_ENTRE_SELVAGENS)
        && api.entities.mob_spawn_clear(world, onde.kind, p)
}

/// Primeira criatura ou bloco na linha do olhar. Nunca tão perto que atinja o próprio cavaleiro.
fn mirar(api: &Api, world: World<'_>, player: Entity<'_>, mob: Entity<'_>, alcance: f64) -> Option<[f64; 3]> {
    let v = player.view()?;
    let olho = [v.position[0], v.position[1] + player.eye_height().unwrap_or(1.62), v.position[2]];
    let dir = voo::direcao(f64::from(v.yaw), f64::from(v.pitch));
    let ponto = |d: f64| std::array::from_fn::<f64, 3, _>(|i| olho[i] + dir[i] * d);
    let mut d = 6.0;
    while d <= alcance {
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
    let (Some(view), Some(r), e, agora) = (mob.view(), raca(api, mob), estado(api, mob), tick_count()) else { return };
    let montado = !api.mobs.passengers(mob).is_empty();
    let vez = agora + u64::from(mob.id().unsigned_abs());
    if vez.is_multiple_of(100) {
        envelhecer(api, world, mob, 5);
    }
    crescer(api, world, mob, r, &e);
    if vez.is_multiple_of(20) {
        namorar(api, world, mob, r, &e, view.position);
    }
    if !montado && vez.is_multiple_of(20) {
        passear(api, world, mob, &e, view.position);
    }
    let ataque = vivos().get(&mob.id()).and_then(|v| v.ataque_em).map(|t| agora.saturating_sub(t)).filter(|t| *t < DURACAO_JATO);
    if let Some(passou) = ataque {
        jato(api, world, mob, r, passou);
    }
    desenhar(api, world, mob, r, &e, view, montado, agora);
}

/// Tem algo quente ou bem iluminado encostado: fogueira, tocha, lanterna, lava.
fn aquecido(api: &Api, world: World<'_>, p: [f64; 3]) -> bool {
    let [x, y, z] = p.map(|c| c.floor() as i32);
    let perto = |i: i32| Pos { x: x + i % 3 - 1, y: y + i / 9 - 1, z: z + i / 3 % 3 - 1 };
    (0..27).any(|i| world.block_state(perto(i)).and_then(|s| api.content.state_light_emission(s)).is_some_and(|luz| luz >= 10))
}

fn envelhecer(api: &Api, world: World<'_>, mob: Entity<'_>, segundos: u32) {
    let mut e = estado(api, mob);
    let antes = e.clone();
    let Some(v) = mob.view() else { return };
    let com_dono = e.dono.is_some_and(|d| api.mobs.by_uuid(world, &d).is_some());
    let calor = e.choco > 0 && aquecido(api, world, v.position);
    if e.viver(segundos, com_dono, calor) {
        if e.dono.is_none() {
            e = Estado { xp: 0, ..Estado::default() }; // ovo sem dono vira filhote selvagem
        }
        api.effects.play_sound(world, v.position, "minecraft:entity.sniffer.egg_hatch", abi::SOUND_NEUTRAL, 1.5, 0.8);
        api.effects.particles(world, "minecraft:poof", v.position, [0.4; 3], 0.05, 20);
        avisar_dono(api, world, &e, "§6O ovo abriu! Seu filhote de dragão nasceu. Cuide bem: comida, escova e carinho.");
    }
    if e.fome >= 60 && e.choco == 0 && e.domado() {
        api.mobs.heal(mob, 1.0);
    }
    if e != antes {
        api.mobs.set_state(mob, &e.gravar());
    }
}

/// Ajusta corpo, vida e força quando o nível muda.
fn crescer(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, e: &Estado) {
    let nivel = if e.choco > 0 { 1000 } else { e.nivel() }; // o ovo tem medidas próprias
    let antes = {
        let mut todos = vivos();
        std::mem::replace(&mut todos.entry(mob.id()).or_default().nivel, nivel)
    };
    if antes == nivel {
        return;
    }
    api.saude.set_attribute(mob, "minecraft:scale", if e.choco > 0 { 0.3 } else { e.escala().into() });
    api.saude.set_attribute(mob, "minecraft:max_health", r.vida * f64::from(e.forca()));
    if let Some((vida, max)) = api.mobs.health(mob)
        && vida > max
    {
        api.saude.set(mob, max);
    }
    if antes == 0 || antes == 1000 || nivel <= antes || !e.domado() {
        return;
    }
    api.mobs.heal(mob, 10.0);
    if let Some(v) = mob.view() {
        api.effects.particles(world, "minecraft:happy_villager", [v.position[0], v.position[1] + 1.0, v.position[2]], [1.0; 3], 0.1, 24);
        api.effects.play_sound(world, v.position, "minecraft:entity.player.levelup", abi::SOUND_NEUTRAL, 1.0, 0.7);
    }
    let evoluiu = match (antes, nivel) {
        (..5, 5..) => " Agora é jovem.",
        (..10, 10..) => " Virou adulto: já pode usar sela, voar com você e ter filhotes!",
        (..25, 25..) => " Virou ancião, a forma mais forte.",
        _ => "",
    };
    avisar_dono(api, world, e, &format!("§6{} chegou ao nível {nivel}.{evoluiu}", r.titulo));
}

/// A fêmea procura um macho da mesma raça que também esteja procurando, e bota um ovo.
fn namorar(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, e: &Estado, aqui: [f64; 3]) {
    let agora = tick_count();
    let procurando = |id: i32| vivos().get(&id).is_some_and(|v| v.amor_ate > agora);
    if !procurando(mob.id()) || !femea(api, mob) || !e.pode_criar() {
        return;
    }
    let pai = api.entities.entities_in(world, aqui.map(|c| c - 12.0), aqui.map(|c| c + 12.0), mob.id()).into_iter().filter(|id| procurando(*id)).find_map(|id| {
        api.entities
            .with_entity(world, id, |par| {
                let mut dele = estado(api, par);
                if api.mobs.kind(par) != Some(r.id) || femea(api, par) || !dele.pode_criar() {
                    return None;
                }
                let cor = indice_cor(api, par, &dele);
                dele.cria_em = dele.idade + DESCANSO;
                api.mobs.set_state(par, &dele.gravar()).then_some((id, cor))
            })
            .flatten()
    });
    let Some((pai, cor_pai)) = pai else { return };
    let mut mae = e.clone();
    mae.cria_em = mae.idade + DESCANSO;
    api.mobs.set_state(mob, &mae.gravar());
    let cores = u8::try_from(r.cores.len()).unwrap_or(1).max(1);
    let sorteio = mob.world_random_int(100).and_then(|n| u8::try_from(n).ok()).unwrap_or(0);
    let cor = herdar(indice_cor(api, mob, e) % cores, cor_pai % cores, cores, sorteio);
    for id in [mob.id(), pai] {
        vivos().entry(id).or_default().amor_ate = 0;
    }
    if botar(api, world, r, aqui, &Estado::ovo(e.dono, Some(cor), CHOCO)) {
        api.effects.particles(world, "minecraft:heart", [aqui[0], aqui[1] + 1.5, aqui[2]], [1.0; 3], 0.02, 14);
        api.effects.play_sound(world, aqui, "minecraft:entity.turtle.lay_egg", abi::SOUND_NEUTRAL, 1.5, 0.7);
        avisar_dono(api, world, e, "§6Sua dragoa botou um ovo! Mantenha perto do fogo para chocar mais rápido.");
    }
}

fn passear(api: &Api, world: World<'_>, mob: Entity<'_>, e: &Estado, aqui: [f64; 3]) {
    if e.sentado || e.choco > 0 {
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

fn pilha(r: &Raca, modelo: &str, cor: &str, sela: bool, clipe: &str, ataque: bool, montaria: i32) -> Vec<u8> {
    let texto = |s: &str| Value::String(s.to_owned());
    let mut clipes = HashMap::from([("corpo".to_owned(), texto(clipe))]);
    if ataque {
        clipes.insert("ataque".to_owned(), texto(if r.cores.is_empty() { "raio" } else { "ataque" }));
    }
    let mut dados = HashMap::from([
        ("moddedmc:rig_clip".to_owned(), texto(clipe)),
        ("moddedmc:rig_clips".to_owned(), Value::Compound(clipes)),
        ("moddedmc:rig_mount".to_owned(), Value::Int(montaria)),
        ("moddedmc:rig_texture".to_owned(), texto(cor)),
    ]);
    if sela {
        dados.insert("moddedmc:rig_overlay".to_owned(), texto("sela")); // quem não tem sela desenhada ignora
    }
    fastnbt::to_bytes(&HashMap::from([
        ("id", texto(modelo)),
        ("count", Value::Int(1)),
        ("components", Value::Compound(HashMap::from([("minecraft:custom_data".to_owned(), Value::Compound(dados))]))),
    ]))
    .expect("a pilha tem campos fixos")
}

/// O corpo visível é um modelo animado que acompanha o animal invisível que carrega a física.
#[allow(clippy::too_many_arguments)]
fn desenhar(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, e: &Estado, view: abi::EntityView, montado: bool, agora: u64) {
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
    let ovo = e.choco > 0;
    let clipe = match (ovo, e.choco) {
        (true, ..=60) => "mexer", // está quase nascendo
        (true, _) => "parado",
        _ => clipe,
    };
    let clipes = (clipe, vivo.ataque_em.is_some_and(|t| agora < t + if matches!(r.poder, Poder::Jato { .. }) { DURACAO_JATO } else { 12 }), e.sela, u8::from(ovo));
    let item = || {
        let cor = cor(api, mob, r, e);
        if ovo { pilha(r, RIG_OVO, &format!("{}_{cor}", r.nome), false, clipe, false, -1) } else { pilha(r, r.modelo, cor, e.sela, clipe, clipes.1, mob.id()) }
    };
    // O modelo olha para -Z. O jogo gira itens expostos em 180 graus, mas o companion desenha antes desse giro: por isso o `yaw_offset` 180 em cada rig.
    let (sen, cos) = (f64::from(-view.body_yaw).to_radians() / 2.0).sin_cos();
    let quadro = ItemDisplay { position: view.position, rotation: [0.0, sen as f32, 0.0, cos as f32], scale: if ovo { 1.0 } else { e.escala() }, context: 0, interpolation: 2 };
    let vivo_ainda = vivo.display != 0
        && (vivo.quadro == Some(quadro) || api.displays.update(world, vivo.display, &quadro))
        && (vivo.clipes == clipes || api.displays.set_item(world, vivo.display, &item()));
    if !vivo_ainda {
        api.displays.remove(world, vivo.display);
        vivo.display = api.displays.spawn_item(world, &item(), &quadro).unwrap_or(0);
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
