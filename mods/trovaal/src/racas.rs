//! As raças: visual, comida, vida, velocidade e ataque de cada dragão.
//! Modelos: Trovaal é original; fogo, gelo e raio são do Ice and Fire (LGPL-3.0); os demais são do Isle of Berk (uso autorizado, sem fins comerciais).

pub enum Poder {
    /// Raio do céu no ponto mirado.
    Raio,
    /// Jato contínuo por cerca de um segundo.
    Jato { particula: &'static str, som: &'static str, queima: u32, efeito: &'static str },
    /// Disparo único que estoura no ponto mirado, sem quebrar blocos.
    Estouro { particula: &'static str, som: &'static str, dano: f32, raio: f64, efeito: &'static str },
}

pub struct Raca {
    pub nome: &'static str,
    pub id: &'static str,
    pub modelo: &'static str,
    pub icone: &'static str,
    pub titulo: &'static str,
    pub cores: &'static [&'static str],
    pub comida: &'static str,
    pub comida_nome: &'static str,
    pub vida: f64,
    pub ritmo: f64,
    pub poder: Poder,
    pub biomas: &'static str,
    /// Sangue que rende na forja: fogo, gelo ou raio.
    pub sangue: &'static str,
    pub ovo: &'static str,
}

const FRIO: &str = "#minecraft:is_mountain|minecraft:snowy_plains|minecraft:snowy_taiga|minecraft:ice_spikes|minecraft:frozen_river";
const QUENTE: &str = "#minecraft:is_badlands|#minecraft:is_savanna|minecraft:desert";
const FLORESTA: &str = "#minecraft:is_forest|#minecraft:is_taiga|minecraft:plains|minecraft:meadow";
const COSTA: &str = "#minecraft:is_beach|minecraft:stony_shore|#minecraft:is_mountain";

macro_rules! raca {
    ($nome:literal, $titulo:literal, $cores:expr, $comida:literal, $comida_nome:literal, $vida:literal, $ritmo:literal, $biomas:expr, $poder:expr, $sangue:literal) => {
        Raca {
            nome: $nome,
            id: concat!("trovaal:", $nome),
            modelo: concat!("trovaal:rig_", $nome),
            icone: concat!("trovaal:item/rig_", $nome),
            titulo: $titulo,
            cores: $cores,
            comida: concat!("minecraft:", $comida),
            comida_nome: $comida_nome,
            vida: $vida,
            ritmo: $ritmo,
            poder: $poder,
            biomas: $biomas,
            sangue: concat!("trovaal:sangue_", $sangue),
            ovo: concat!("trovaal:ovo_", $nome),
        }
    };
}

const FOGO: Poder = Poder::Jato { particula: "minecraft:flame", som: "minecraft:entity.blaze.shoot", queima: 100, efeito: "" };
const PLASMA: Poder = Poder::Estouro { particula: "minecraft:soul_fire_flame", som: "minecraft:entity.generic.explode", dano: 14.0, raio: 3.0, efeito: "" };

pub static RACAS: [Raca; 10] = [
    Raca { modelo: "trovaal:trovaal_display", icone: "trovaal:item/trovaal", ..raca!("trovaal", "Trovaal", &[], "glow_berries", "bagas brilhantes", 60.0, 1.0, "", Poder::Raio, "raio") },
    raca!("fogo", "Dragão de Fogo", &["vermelho", "verde", "bronze", "cinza"], "cooked_beef", "bife assado", 80.0, 0.9, QUENTE, FOGO, "fogo"),
    raca!("gelo", "Dragão de Gelo", &["azul", "branco", "safira", "prata"], "salmon", "salmão cru", 80.0, 0.9, FRIO, Poder::Jato { particula: "minecraft:snowflake", som: "minecraft:entity.player.hurt_freeze", queima: 0, efeito: "minecraft:slowness" }, "gelo"),
    raca!("raio", "Dragão de Raio", &["eletrico", "ametista", "cobre", "negro"], "cooked_chicken", "frango assado", 80.0, 0.9, FLORESTA, Poder::Raio, "raio"),
    raca!("furia_da_noite", "Fúria da Noite", &["banguela", "noite", "albino", "svartr"], "cod", "bacalhau cru", 70.0, 1.3, FRIO, PLASMA, "raio"),
    raca!("furia_da_luz", "Fúria da Luz", &["luz", "sveinn", "drottinn", "grogaldr"], "salmon", "salmão cru", 60.0, 1.3, COSTA, PLASMA, "gelo"),
    raca!("nadder", "Nadder Mortal", &["tempestade", "nadder", "flystorm", "hjarta"], "cooked_chicken", "frango assado", 60.0, 1.05, FLORESTA, Poder::Estouro { particula: "minecraft:crit", som: "minecraft:entity.arrow.shoot", dano: 9.0, raio: 2.0, efeito: "minecraft:poison" }, "fogo"),
    raca!("pesadelo", "Pesadelo Monstruoso", &["dente_de_anzol", "fogo", "montanha", "exilado"], "cooked_mutton", "carneiro assado", 100.0, 0.85, QUENTE, FOGO, "fogo"),
    raca!("skrill", "Skrill", &["skrill", "relampago", "carmesim", "albino"], "cod", "bacalhau cru", 70.0, 1.15, COSTA, Poder::Raio, "raio"),
    raca!("ziper", "Zíper Arrepiante", &["bafo_e_arroto", "exilado", "hjarta", "sandr"], "cooked_salmon", "salmão assado", 90.0, 0.85, FLORESTA, Poder::Estouro { particula: "minecraft:large_smoke", som: "minecraft:entity.generic.explode", dano: 8.0, raio: 4.0, efeito: "minecraft:poison" }, "fogo"),
];

pub fn por_id(id: &str) -> Option<&'static Raca> {
    RACAS.iter().find(|r| r.id == id)
}

#[test]
fn cada_raca_tem_seus_arquivos() {
    let pasta = concat!(env!("CARGO_MANIFEST_DIR"), "/resources/assets/trovaal/");
    for r in &RACAS {
        let modelo = r.modelo.strip_prefix("trovaal:").unwrap();
        let rig = std::fs::read_to_string(format!("{pasta}moddedmc/rigs/{modelo}.json")).unwrap();
        assert!(r.cores.iter().all(|c| rig.contains(&format!("\"{c}\":"))), "{}", r.nome);
        assert!(rig.contains("\"yaw_offset\":180"), "{} voaria de costas", r.nome);
        assert!(std::path::Path::new(&format!("{pasta}models/{}.json", r.icone.strip_prefix("trovaal:").unwrap())).exists());
        assert!(std::path::Path::new(&format!("{pasta}models/item/ovo_{}.json", r.nome)).exists());
        assert!(std::ptr::eq(por_id(r.id).unwrap(), r));
    }
}
