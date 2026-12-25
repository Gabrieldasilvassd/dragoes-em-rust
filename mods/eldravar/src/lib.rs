//! Eldravar: os itens próprios do servidor. O castelo, os NPCs e a chegada ficam nos dados gerados por `arte/gerar.py`; as regras, em `reino`.
mod estabulo;
mod evento;
mod historia;
mod reino;
mod formas;
mod movimentos;
mod zonas;

use moddedmc_api::{
    Command, InterfaceUnavailable, Mod, Player, RegistrationError, Registry,
    items::{self, Item},
};

/// Também dão o visual das espadas vendidas, que são espadas comuns com `item_model` trocado.
const ITENS: [(&str, &str, &str); 12] = [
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
];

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
        // O pacote de recursos só leva a arte de itens registrados: sem isto, os modelos dos efeitos e os ícones da loja não chegam a quem joga.
        let pecas: std::collections::BTreeSet<&str> = formas::FORMAS.iter().flat_map(|f| f.1).map(|p| p.modelo).collect();
        let arte = pecas.into_iter().map(|p| format!("fx/{p}")).chain(zonas::ENFEITES.iter().flat_map(|e| ["", "_seu", "_preso"].map(|s| format!("loja/{}{s}", e.chave))));
        for a in arte {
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
