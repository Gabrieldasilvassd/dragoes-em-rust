//! Eldravar: os itens próprios do servidor. O castelo, os NPCs e a chegada ficam nos dados gerados por `arte/gerar.py`; as regras, em `reino`.
mod disputa;
mod estabulo;
mod evento;
mod historia;
mod reino;
mod formas;
mod habilidades;
mod movimentos;
mod torres;
mod zonas;

use moddedmc_api::{
    Command, InterfaceUnavailable, Mod, Player, RegistrationError, Registry,
    items::{self, Item},
};

/// Também dão o visual das espadas vendidas, que são espadas comuns com `item_model` trocado.
const ITENS: [(&str, &str, &str); 16] = [
    ("eldravar:coroa", "eldravar:item/coroa", "Coroa"),
    ("eldravar:carpa_real", "eldravar:item/carpa_real", "Carpa Real"),
    ("eldravar:enguia_da_bruma", "eldravar:item/enguia_da_bruma", "Enguia da Bruma"),
    ("eldravar:lucio_de_prata", "eldravar:item/lucio_de_prata", "Lúcio de Prata"),
    ("eldravar:peixe_dragao", "eldravar:item/peixe_dragao", "Peixe-Dragão"),
    ("eldravar:espada_norvendal", "eldravar:item/espada_norvendal", "Lâmina de Norvendal"),
    ("eldravar:espada_solmar", "eldravar:item/espada_solmar", "Lâmina de Solmar"),
    ("eldravar:espada_brasmonte", "eldravar:item/espada_brasmonte", "Lâmina de Brasmonte"),
    ("eldravar:casca_ancestral", "eldravar:item/casca_ancestral", "Casca Ancestral"),
    ("eldravar:osso_maldito", "eldravar:item/osso_maldito", "Osso Maldito"),
    ("eldravar:brasa_viva", "eldravar:item/brasa_viva", "Brasa Viva"),
    ("eldravar:coracao_do_dragao", "eldravar:item/coracao_do_dragao", "Coração do Dragão"),
    // Os chefes das torres: o mod do jogo troca cada um pelo modelo animado.
    ("eldravar:chefe_lich", "eldravar:item/chefe_lich", "Rei Congelado"),
    ("eldravar:chefe_obelisco", "eldravar:item/chefe_obelisco", "Monólito"),
    ("eldravar:chefe_manopla", "eldravar:item/chefe_manopla", "Punho da Forja"),
    ("eldravar:chefe_flor", "eldravar:item/chefe_flor", "Flor do Vazio"),
];

/// O pacote de recursos só leva a arte de itens registrados: sem isto, os modelos dos efeitos e os ícones da loja não chegam a quem joga.
fn arte() -> Vec<String> {
    let pecas: std::collections::BTreeSet<&str> = formas::FORMAS.iter().flat_map(|f| f.1).map(|p| p.modelo).collect();
    pecas.into_iter().map(|p| format!("fx/{p}")).chain(zonas::ENFEITES.iter().flat_map(|e| ["", "_seu", "_preso"].map(|s| format!("loja/{}{s}", e.chave)))).chain(torres::CARTAS.iter().map(|c| format!("loja/carta_{}", c.0))).chain(["loja/sem_carta".into()]).collect()
}
#[test]
fn nomes_sem_repetir() {
    let mut nomes: Vec<String> = arte().into_iter().map(|a| format!("eldravar:{a}")).chain(ITENS.iter().map(|i| i.0.into())).collect();
    let total = nomes.len();
    nomes.sort();
    nomes.dedup();
    assert_eq!(total, nomes.len());
}

struct Eldravar;

impl Mod for Eldravar {
    fn start(&self) -> Result<(), InterfaceUnavailable> {
        items::require()?;
        reino::start()
    }

    fn register(&self, reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
        let itens = items::require().map_err(|_| RegistrationError::InvalidDefinition)?;
        for (id, model, display_name) in ITENS {
            itens.add_item(reg, &Item { id, model, display_name, carrier: "minecraft:paper" })?;
        }
        for a in arte() {
            itens.add_item(reg, &Item { id: &format!("eldravar:{a}"), model: &format!("eldravar:item/{a}"), display_name: "Efeito", carrier: "minecraft:paper" })?;
        }
        reino::register(reg)
    }

    fn command(&self, tag: u64, command: Command<'_>) -> i32 {
        reino::command(tag, &command)
    }

    fn menu_click(&self, player: Player<'_>, action: &str) {
        reino::menu_click(player, action);
    }
}

moddedmc_api::export_mod!(Eldravar);
