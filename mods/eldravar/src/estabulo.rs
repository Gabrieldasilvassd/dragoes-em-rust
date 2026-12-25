//! Planta da casa de dragão: 11 por 11, com a frente aberta para o dragão entrar andando.
pub const LARGO: i32 = 5;
pub const FUNDO: i32 = 10;
pub const ALTO: i32 = 11;

/// Bloco em (lado, fundo, altura); a altura 0 é o piso. `{dentro}` é o lado do mundo para onde o telhado sobe.
pub fn planta(u: i32, v: i32, h: i32) -> &'static str {
    let (lado, borda) = (u.abs(), v == 0 || v == FUNDO);
    let telhado = h - 6;
    match (lado, v, h) {
        (0, 6, 0) => "trovaal:ninho",
        (..=1, 5..=7, 0) => "minecraft:hay_block",
        (_, _, 0) if lado == LARGO || borda => "minecraft:stone_bricks",
        (_, _, 0) => "minecraft:spruce_planks",
        _ if telhado >= 0 && lado == LARGO - telhado => {
            if lado == 0 { "minecraft:dark_oak_slab[type=bottom]" } else { "minecraft:dark_oak_stairs[facing={dentro},half=bottom]" }
        }
        _ if telhado > 0 && borda && lado < LARGO - telhado => "minecraft:spruce_planks",
        (_, 0 | 5 | 10, 6) => "minecraft:stripped_spruce_log[axis={lado}]",
        (2, 5, 5) => "minecraft:lantern[hanging=true]",
        (3, 9, 1) => "minecraft:barrel[facing=up]",
        (4, 9, 1) => "minecraft:lantern",
        (4, 8, 1) => "minecraft:water_cauldron[level=3]",
        (LARGO, 0 | 5 | 10, 1..=5) => "minecraft:stripped_dark_oak_log[axis=y]",
        (LARGO, _, 1) | (_, FUNDO, 1) => "minecraft:stone_bricks",
        (LARGO, 2 | 3 | 7 | 8, 3) | (2 | 3, FUNDO, 3) => "minecraft:glass",
        (LARGO, _, 1..=5) | (_, FUNDO, 1..=5) => "minecraft:spruce_planks",
        _ => "minecraft:air",
    }
}

/// Mato e flores que a obra pode cobrir. O resto é de alguém: a obra não começa.
pub fn livre(bloco: &str) -> bool {
    let nome = bloco.split('[').next().unwrap_or(bloco).trim_start_matches("minecraft:");
    nome.ends_with("_tulip")
        || matches!(
            nome,
            "air" | "cave_air" | "snow" | "short_grass" | "tall_grass" | "fern" | "large_fern" | "bush" | "firefly_bush" | "leaf_litter" | "wildflowers" | "pink_petals" | "dandelion" | "poppy" | "azure_bluet" | "oxeye_daisy" | "cornflower" | "allium" | "blue_orchid" | "lily_of_the_valley"
        )
}

#[test]
fn casa_tem_entrada_ninho_e_teto() {
    let ar = |u, v, h| planta(u, v, h) == "minecraft:air";
    assert!((-4..=4).all(|u| (1..=5).all(|h| ar(u, 0, h))), "a frente fica aberta");
    assert!((-1..=1).all(|u| (0..=8).all(|v| (1..=4).all(|h| ar(u, v, h)))), "caminho livre até o ninho");
    assert_eq!(planta(0, 6, 0), "trovaal:ninho");
    for u in -LARGO..=LARGO {
        for v in 0..=FUNDO {
            assert!((6..=ALTO).any(|h| !ar(u, v, h)), "goteira em {u} {v}");
        }
    }
    assert!(livre("minecraft:short_grass") && livre("minecraft:tall_grass[half=upper]") && !livre("minecraft:grass_block[snowy=false]") && !livre("minecraft:chest"));
}
