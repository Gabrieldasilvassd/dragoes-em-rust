//! Eldravar: os itens próprios do servidor. As regras do jogo ficam nos dados gerados por `arte/gerar.py`.
use moddedmc_api::{
    InterfaceUnavailable, Mod, RegistrationError, Registry,
    items::{self, Item},
};

/// Também dão o visual das espadas vendidas, que são espadas comuns com `item_model` trocado.
const ITENS: [(&str, &str, &str); 8] = [
    ("eldravar:coroa", "eldravar:item/coroa", "Coroa"),
    ("eldravar:carpa_real", "eldravar:item/carpa_real", "Carpa Real"),
    ("eldravar:enguia_da_bruma", "eldravar:item/enguia_da_bruma", "Enguia da Bruma"),
    ("eldravar:lucio_de_prata", "eldravar:item/lucio_de_prata", "Lúcio de Prata"),
    ("eldravar:peixe_dragao", "eldravar:item/peixe_dragao", "Peixe-Dragão"),
    ("eldravar:espada_norvendal", "eldravar:item/espada_norvendal", "Lâmina de Norvendal"),
    ("eldravar:espada_solmar", "eldravar:item/espada_solmar", "Lâmina de Solmar"),
    ("eldravar:espada_brasmonte", "eldravar:item/espada_brasmonte", "Lâmina de Brasmonte"),
];

struct Eldravar;

impl Mod for Eldravar {
    fn start(&self) -> Result<(), InterfaceUnavailable> {
        items::require().map(drop)
    }

    fn register(&self, reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
        let itens = items::require().map_err(|_| RegistrationError::InvalidDefinition)?;
        for (id, model, display_name) in ITENS {
            itens.add_item(reg, &Item { id, model, display_name, carrier: "minecraft:paper" })?;
        }
        Ok(())
    }
}

moddedmc_api::export_mod!(Eldravar);
