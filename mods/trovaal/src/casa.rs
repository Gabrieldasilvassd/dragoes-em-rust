//! O ninho faz de qualquer canto a casa do dragão: ovo choca mais rápido, o dragão descansa e come sozinho dos barris em volta.
use super::*;
use moddedmc_api::{
    containers::{self, NO_FACE},
    content::{Block, BlockMaterial, ShapeBox, State},
    interaction::{BlockUseResult, UseBlock},
};

pub const NINHO: &str = "trovaal:ninho";
const LADO: i32 = 8;
const ALTURA: i32 = 4;
/// Com menos que isto de comida, o dragão procura o cocho.
const VAI_COMER: u8 = 75;

#[derive(Clone, PartialEq)]
pub struct Casa {
    pub ninho: Pos,
    cochos: Vec<Pos>,
}

pub fn registrar(reg: &mut Registry<'_>, api: &Api) -> Result<(), RegistrationError> {
    let cubo = [ShapeBox { min: [0, 0, 0], max: [16, 16, 16] }];
    let estado = State { properties: "", physical: "minecraft:hay_block", model: "trovaal:block/ninho", rotating_model: "", x: 0, y: 0, orientation: [0.0, 0.0, 0.0, 1.0], shape: &cubo };
    api.content.add_block(reg, &Block { id: NINHO, display_name: "Ninho de Dragão", entity: "", item_model: "trovaal:block/ninho", states: &[estado] }, None)?;
    api.content.set_block_material(reg, NINHO, &BlockMaterial { template: "minecraft:hay_block", hardness: None, map_color: None })?;
    api.interaction.on_use_block(reg, olhar)
}

/// Os números que o jogo dá ao ninho e às doze posições do barril.
fn estados(api: &Api) -> Option<&'static (u32, Vec<u32>)> {
    static ESTADOS: OnceLock<(u32, Vec<u32>)> = OnceLock::new();
    if ESTADOS.get().is_none() {
        let barris = ["down", "up", "north", "south", "west", "east"].iter().flat_map(|f| [true, false].map(|a| format!("minecraft:barrel[facing={f},open={a}]"))).filter_map(|s| api.content.state(&s)).collect();
        let _ = ESTADOS.set((api.content.state(NINHO)?, barris));
    }
    ESTADOS.get()
}

fn perto(c: Pos) -> impl Iterator<Item = Pos> {
    (-ALTURA..=ALTURA).flat_map(move |y| (-LADO..=LADO).flat_map(move |x| (-LADO..=LADO).map(move |z| Pos { x: c.x + x, y: c.y + y, z: c.z + z })))
}

fn ler(world: World<'_>, c: Pos) -> Vec<(Pos, u32)> {
    let onde: Vec<Pos> = perto(c).collect();
    let mut achados = vec![0; onde.len()];
    // Na beira do mapa carregado a leitura falha: o dragão só não está em casa agora.
    if world.read(&onde, &mut achados) { onde.into_iter().zip(achados).collect() } else { Vec::new() }
}

/// O ninho mais próximo e os barris em volta do dragão.
pub fn achar(api: &Api, world: World<'_>, p: [f64; 3]) -> Option<Casa> {
    let (ninho, barris) = estados(api)?;
    let [x, y, z] = p.map(|c| c.floor() as i32);
    let tudo = ler(world, Pos { x, y, z });
    let ninho = tudo.iter().filter(|(_, s)| s == ninho).map(|(o, _)| *o).min_by_key(|o| (o.x - x).pow(2) + (o.y - y).pow(2) + (o.z - z).pow(2))?;
    Some(Casa { ninho, cochos: tudo.iter().filter(|(_, s)| barris.contains(s)).map(|(o, _)| *o).collect() })
}

/// Come do cocho.
/// ponytail: barril e dragão são salvos separados; uma queda bem nessa hora custa um bife.
pub fn comer(api: &Api, world: World<'_>, mob: Entity<'_>, r: &Raca, casa: &Casa) {
    let Ok(baus) = containers::require() else { return };
    let mut e = estado(api, mob);
    let Some(dono) = e.dono.filter(|_| e.domado() && e.choco == 0 && e.fome <= VAI_COMER) else { return };
    let comeu = casa.cochos.iter().any(|&onde| {
        let Some(bau) = baus.at(world, onde, NO_FACE) else { return false };
        (0..bau.slots().unwrap_or(0)).any(|i| {
            let Some(pilha) = bau.stack(i) else { return false };
            matches!(ler_pilha(Some(pilha)).get("id"), Some(Value::String(id)) if id == r.comida) && bau.extract(i, 1, false).is_some()
        })
    });
    if comeu && let Some(v) = mob.view() {
        e.alimentar(dono);
        api.mobs.set_state(mob, &e.gravar());
        api.mobs.heal(mob, 8.0);
        api.effects.play_sound(world, v.position, "minecraft:entity.generic.eat", abi::SOUND_NEUTRAL, 1.0, 0.7);
    }
}

/// Clique no ninho com a mão vazia: como está cada dragão e cada ovo da casa.
fn olhar(c: &mut UseBlock<'_>) -> BlockUseResult {
    let (Some(api), Some(player)) = (API.get(), c.player) else { return BlockUseResult::Pass };
    if ler_pilha(c.stack.read()).contains_key("id") {
        return BlockUseResult::Pass; // é um ovo ou um bloco para pôr em cima
    }
    if !c.main_hand {
        return BlockUseResult::Pass;
    }
    let ids: Vec<i32> = vivos().iter().filter(|(_, v)| v.casa.as_ref().is_some_and(|k| k.ninho == c.position)).map(|(id, _)| *id).collect();
    let mut linhas: Vec<String> = ids
        .into_iter()
        .filter_map(|id| {
            api.entities.with_entity(c.world, id, |mob| {
                let (e, r) = (estado(api, mob), raca(api, mob)?);
                if e.choco > 0 {
                    return Some(format!("§eOvo de {}: abre em {} min", r.titulo, u32::from(e.choco).div_ceil(60 * CALOR_NINHO)));
                }
                let (vida, max) = api.mobs.health(mob)?;
                e.domado().then(|| format!("§f{} nível {}: vida {vida:.0}/{max:.0}, comida {}%, humor {}%", r.titulo, e.nivel(), e.fome, e.humor))
            })?
        })
        .collect();
    if linhas.is_empty() {
        linhas.push("§7Ninho vazio. Ponha um ovo em cima ou traga seu dragão. Barris por perto com a comida dele viram cocho.".into());
    }
    api.mobs.message(player, &format!("§6Casa do dragão\n{}", linhas.join("\n")), false);
    BlockUseResult::Success
}
