//! Armas, armaduras e materiais de dragão. Desenhos do Ice and Fire (LGPL-3.0), com valores próprios.
use std::collections::HashMap;

use fastnbt::Value;
use moddedmc_api::{
    RegistrationError, Registry,
    items::{Item, ItemDefaults, Items},
};

const MATERIAIS: [(&str, &str); 7] = [
    ("osso", "Osso de Dragão"),
    ("sangue_fogo", "Sangue de Dragão de Fogo"),
    ("sangue_gelo", "Sangue de Dragão de Gelo"),
    ("sangue_raio", "Sangue de Dragão de Raio"),
    ("aco_fogo", "Aço de Dragão de Fogo"),
    ("aco_gelo", "Aço de Dragão de Gelo"),
    ("aco_raio", "Aço de Dragão de Raio"),
];

/// Identificador, nome, dano total, golpes por segundo, durabilidade, encantamento de fábrica e material do conserto.
type Arma = (&'static str, &'static str, f64, f64, i32, Option<(&'static str, i32)>, &'static str);
const ARMAS: [Arma; 10] = [
    ("espada_osso", "Espada de Osso de Dragão", 8.0, 1.6, 1660, None, "osso"),
    ("espada_osso_fogo", "Espada Flamejante", 8.5, 1.6, 2000, Some(("minecraft:fire_aspect", 2)), "osso"),
    ("espada_osso_gelo", "Espada Congelante", 8.5, 1.6, 2000, Some(("minecraft:knockback", 2)), "osso"),
    ("espada_osso_raio", "Espada Trovejante", 8.5, 2.0, 2000, None, "osso"),
    ("espada_aco_fogo", "Espada de Aço de Fogo", 10.0, 1.6, 4000, Some(("minecraft:fire_aspect", 2)), "aco_fogo"),
    ("espada_aco_gelo", "Espada de Aço de Gelo", 10.0, 1.6, 4000, Some(("minecraft:knockback", 2)), "aco_gelo"),
    ("espada_aco_raio", "Espada de Aço de Raio", 10.0, 2.0, 4000, None, "aco_raio"),
    ("machado_aco_fogo", "Machado de Aço de Fogo", 12.0, 1.0, 4000, Some(("minecraft:fire_aspect", 1)), "aco_fogo"),
    ("machado_aco_gelo", "Machado de Aço de Gelo", 12.0, 1.0, 4000, Some(("minecraft:knockback", 1)), "aco_gelo"),
    ("machado_aco_raio", "Machado de Aço de Raio", 12.0, 1.2, 4000, None, "aco_raio"),
];

const PECAS: [(&str, &str, &str, f64, i32); 4] = [("elmo", "Elmo", "head", 4.0, 11), ("peitoral", "Peitoral", "chest", 9.0, 16), ("calca", "Calça", "legs", 7.0, 15), ("bota", "Botas", "feet", 4.0, 13)];

/// O que cada peça dá além da defesa: fogo, vida; gelo, firmeza; raio, velocidade.
const CONJUNTOS: [(&str, &str, &str, f64, &str); 3] = [
    ("fogo", "Fogo", "minecraft:max_health", 2.0, "add_value"),
    ("gelo", "Gelo", "minecraft:knockback_resistance", 0.2, "add_value"),
    ("raio", "Raio", "minecraft:movement_speed", 0.05, "add_multiplied_base"),
];

fn texto(s: &str) -> Value {
    Value::String(s.to_owned())
}

fn mapa<const N: usize>(campos: [(&str, Value); N]) -> Value {
    Value::Compound(campos.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn atributo(id: &str, tipo: &str, valor: f64, conta: &str, lugar: &str) -> Value {
    mapa([("type", texto(tipo)), ("id", texto(id)), ("amount", Value::Double(valor)), ("operation", texto(conta)), ("slot", texto(lugar))])
}

pub fn registrar(reg: &mut Registry<'_>, itens: Items, defaults: ItemDefaults) -> Result<(), RegistrationError> {
    for (nome, titulo) in MATERIAIS {
        itens.add_item(reg, &Item { id: &format!("trovaal:{nome}"), model: &format!("trovaal:item/{nome}"), display_name: titulo, carrier: "minecraft:paper" })?;
    }
    let mut por = |nome: &str, titulo: &str, material: &str, duracao: i32, mais: Vec<(&str, Value)>| {
        let mut c: HashMap<String, Value> = mais.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
        c.insert("minecraft:max_damage".to_owned(), Value::Int(duracao));
        c.insert("minecraft:max_stack_size".to_owned(), Value::Int(1));
        c.insert("minecraft:enchantable".to_owned(), mapa([("value", Value::Int(20))]));
        c.insert("minecraft:rarity".to_owned(), texto("rare"));
        // Por grupo: o material é deste mesmo mod e ainda não existe quando o servidor lê isto.
        c.insert("minecraft:repairable".to_owned(), mapa([("items", texto(&format!("#trovaal:conserto_{material}")))]));
        let base = fastnbt::to_bytes(&mapa([("id", texto("minecraft:paper")), ("count", Value::Int(1)), ("components", Value::Compound(c))])).map_err(|_| RegistrationError::InvalidDefinition)?;
        defaults.add_item(reg, &Item { id: &format!("trovaal:{nome}"), model: &format!("trovaal:item/{nome}"), display_name: titulo, carrier: "minecraft:paper" }, &base)
    };
    for (nome, titulo, dano, ritmo, duracao, encanto, material) in ARMAS {
        // A mão do jogador já vale 1 de dano e 4 golpes por segundo.
        let mut c = vec![
            (
                "minecraft:attribute_modifiers",
                Value::List(vec![
                    atributo("minecraft:base_attack_damage", "minecraft:attack_damage", dano - 1.0, "add_value", "mainhand"),
                    atributo("minecraft:base_attack_speed", "minecraft:attack_speed", ritmo - 4.0, "add_value", "mainhand"),
                ]),
            ),
            ("minecraft:weapon", mapa([("item_damage_per_attack", Value::Int(1))])),
        ];
        if let Some((qual, nivel)) = encanto {
            c.push(("minecraft:enchantments", mapa([(qual, Value::Int(nivel))])));
        }
        por(nome, titulo, material, duracao, c)?;
    }
    for (tipo, titulo, bonus, valor, conta) in CONJUNTOS {
        for (peca, nome, lugar, defesa, fator) in PECAS {
            let id = |x: &str| format!("trovaal:{x}_{peca}");
            por(
                &format!("{peca}_{tipo}"),
                &format!("{nome} de Aço de {titulo}"),
                &format!("aco_{tipo}"),
                fator * 50,
                vec![
                    (
                        "minecraft:attribute_modifiers",
                        Value::List(vec![
                            atributo(&id("defesa"), "minecraft:armor", defesa, "add_value", lugar),
                            atributo(&id("dureza"), "minecraft:armor_toughness", 3.5, "add_value", lugar),
                            atributo(&id("dom"), bonus, valor, conta, lugar),
                        ]),
                    ),
                    ("minecraft:equippable", mapa([("slot", texto(lugar)), ("equip_sound", texto("minecraft:item.armor.equip_netherite")), ("asset_id", texto(&format!("iceandfire:aco_{tipo}")))])),
                ],
            )?;
        }
    }
    Ok(())
}
