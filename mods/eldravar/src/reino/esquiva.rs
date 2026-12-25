//! Esquiva: uma tecla faz rolar no chão, e por meio segundo nenhum golpe acerta. O mod do jogo desenha o rolamento e dá o impulso; aqui fica a regra.
use super::*;
use moddedmc_api::player_actions::{self, ACTION_PRESSED};

/// Tiques sem levar golpe e tiques até poder rolar de novo.
const LIVRE: u64 = 10;
const ESPERA: u64 = 24;
static ROLOU: Mutex<BTreeMap<Id, u64>> = Mutex::new(BTreeMap::new());

pub(super) fn register(reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
    let teclas = player_actions::require().map_err(|_| RegistrationError::InvalidDefinition)?;
    teclas.add(reg, "eldravar:esquiva", "key.eldravar.esquiva", "key.keyboard.v", ACTION_PRESSED, rolar)
}
fn rolar(world: World<'_>, e: Entity<'_>, _: &str, _: u8) {
    let (Some(api), agora) = (API.get(), aventura::tique_agora()) else { return };
    let (Some(id), Some(v), Some((vida, _))) = (api.mobs.uuid(e).map(hex), e.view(), api.mobs.health(e)) else { return };
    if vida <= 0.0 || e.vehicle().is_some() || api.mobs.game_mode(e) == Some(3) || tranca(&ROLOU).get(&id).is_some_and(|t| agora < t + ESPERA) {
        return;
    }
    tranca(&ROLOU).insert(id, agora);
    let p = v.position;
    api.efeitos.play_sound(world, p, "minecraft:entity.player.attack.sweep", moddedmc_api::abi::SOUND_NEUTRAL, 0.5, 0.7);
    api.efeitos.particles(world, "minecraft:poof", [p[0], p[1] + 0.2, p[2]], [0.3, 0.05, 0.3], 0.02, 8);
    // Quem está perto também vê o rolamento.
    let aviso = serde_json::json!({"translate": "eldravar.esquiva", "fallback": "", "with": [e.id().to_string()]}).to_string();
    for n in api.entities.players(world) {
        api.entities.with_entity(world, n, |o| {
            if o.view().is_some_and(|o| (o.position[0] - p[0]).hypot(o.position[2] - p[2]) < 64.0) && let Some(o) = o.as_player() {
                api.vida.send_component(o, &aviso, true);
            }
        });
    }
}
/// Cair, afogar ou passar fome não se esquiva rolando.
pub(super) fn escapa(id: &str, tipo: &str) -> bool {
    !matches!(tipo.trim_start_matches("minecraft:"), "fall" | "out_of_world" | "generic_kill" | "drown" | "starve" | "in_wall" | "lava")
        && tranca(&ROLOU).get(id).is_some_and(|t| aventura::tique_agora() < t + LIVRE)
}
