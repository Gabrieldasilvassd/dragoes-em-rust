//! Kit de chegada e próximos passos. Só sugere: nada aqui tranca nada, a ordem é livre e /dicas parar silencia.
use super::*;

/// Os primeiros nove vão para a barra de itens.
const CHEGADA: [(&str, i32); 22] = [
    ("stone_sword", 1), ("stone_pickaxe", 1), ("stone_axe", 1), ("stone_shovel", 1), ("bow", 1), ("bread", 64), ("torch", 32), ("oak_log", 64), ("crafting_table", 1),
    ("arrow", 32), ("shield", 1), ("leather_helmet", 1), ("leather_chestplate", 1), ("leather_leggings", 1), ("leather_boots", 1), ("red_bed", 1), ("chest", 2), ("furnace", 1), ("iron_ingot", 8),
    // As três comidas que mais agradam dragões selvagens.
    ("cooked_beef", 16), ("salmon", 16), ("cooked_chicken", 16),
];

struct Passo {
    titulo: &'static str,
    dica: &'static str,
    premio: u64,
    feito: fn(&Conta, &Cena) -> bool,
}
/// O que se vê da pessoa agora, e não está guardado na conta.
struct Cena {
    em_pedralva: bool,
    voando: bool,
    ovo: bool,
}
const PASSOS: [Passo; 9] = [
    Passo { titulo: "Conhecer Pedralva", dica: "A capital tem mercado, missões e a história dos dragões. Siga a marca dourada no seu mapa ou use /spawn.", premio: 5, feito: |_, c| c.em_pedralva },
    Passo { titulo: "Fazer amizade com um dragão", dica: "Dragões selvagens vivem em campo aberto. Chegue perto com calma e ofereça comida até ele confiar: bife assado no calor, salmão no frio, frango assado nas florestas. Um pouco de cada já está no seu kit.", premio: 20, feito: |_, c| c.voando },
    Passo { titulo: "Ter um ovo de dragão", dica: "Um casal da mesma raça, bem alimentado e perto de um ninho, põe ovos. O ninho se faz com fardos de feno, couro e uma fogueira.", premio: 20, feito: |_, c| c.ovo },
    Passo { titulo: "Subir de nível", dica: "As áreas de caça de /pve dão o material, e /evoluir usa ele para deixar você mais forte.", premio: 10, feito: |c, _| c.evolucao > 0 },
    Passo { titulo: "Escolher uma habilidade", dica: "Cura, magia, espada, escudo, arco ou força: gaste seus pontos em /habilidades.", premio: 10, feito: |c, _| c.habilidades.iter().any(|n| *n > 0) },
    Passo { titulo: "Vencer um andar de torre", dica: "Há torres antigas espalhadas pelo mundo, marcadas no mapa. Quebre os selos e enfrente o guardião. Tecla V para rolar e escapar dos golpes.", premio: 20, feito: |c, _| c.andares() > 0 },
    Passo { titulo: "Jurar por um reino", dica: "Norvendal, Solmar e Brasmonte disputam a semana. Visite os três antes de escolher: o juramento é para sempre. Veja em /disputa.", premio: 10, feito: |c, _| c.reino.is_some() },
    Passo { titulo: "Chegar ao quinto andar", dica: "No quinto andar de cada torre mora um rei. Suba com armadura boa, comida e, se puder, um amigo.", premio: 40, feito: |c, _| c.dungeons.iter().any(|n| *n >= 5) },
    Passo { titulo: "Conquistar o topo de uma torre", dica: "Vinte andares, vinte guardiões. O que está lá em cima não se acha em outro lugar.", premio: 150, feito: |c, _| c.dungeons.iter().any(|n| *n >= 20) },
];
fn marco(i: usize) -> String {
    format!("trilha-{i}")
}
fn atual(c: &Conta) -> Option<usize> {
    (0..PASSOS.len()).find(|i| !c.marcos.contains(&marco(*i)))
}
fn dica(i: usize) -> String {
    format!("§e✦ {}§7: {} §8(/dicas)", PASSOS[i].titulo, PASSOS[i].dica)
}

pub(super) fn comando(world: World<'_>, q: &Quem<'_>, sub: &str) -> Res {
    if sub == "parar" {
        return mudar(world, |d| {
            let c = d.conta(&q.id);
            c.sem_dicas = !c.sem_dicas;
            Ok(if c.sem_dicas { "As dicas não aparecem mais sozinhas. Para voltar, use /dicas parar de novo." } else { "As dicas voltaram." }.into())
        });
    }
    let (marcos, calado) = ver(world, |d| d.contas.get(&q.id).map(|c| (c.marcos.clone(), c.sem_dicas)).unwrap_or_default())?;
    let feito = |i: usize| marcos.contains(&marco(i));
    let proximo = (0..PASSOS.len()).find(|i| !feito(*i));
    let lista: Vec<String> = PASSOS.iter().enumerate().map(|(i, p)| format!("{} {}", if feito(i) { "§2✔" } else { "§7○" }, p.titulo)).collect();
    let agora = proximo.map_or("Você já fez tudo desta lista. O mundo é seu!".into(), |i| format!("{}\n\nPrêmio: {} coroas", PASSOS[i].dica, PASSOS[i].premio));
    mostrar(q, "Ideias para a sua jornada", format!("{agora}\n\n{}\n\n§rFaça na ordem que quiser.", lista.join("\n")), &[("Mapa do mundo", "mapa"), ("A história", "historia"), (if calado { "Voltar a mostrar dicas" } else { "Não mostrar sozinho" }, "dicas/parar")].map(|(a, b)| (a.into(), b.into())))
}

/// Nos testes o inventário precisa começar vazio.
pub(super) fn de_maos_vazias() -> bool {
    static VAZIAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *VAZIAS.get_or_init(|| std::env::var_os("ELDRAVAR_SEM_KIT").is_some())
}
/// Quem já recebeu a dica nesta visita, e quando foi visto.
static VISTOS: Mutex<BTreeMap<Id, (u64, usize)>> = Mutex::new(BTreeMap::new());

/// A cada cinco segundos, para cada pessoa no mundo aberto.
pub(super) fn cuidar(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], tick: u64) -> Result<(), String> {
    let api = API.get().ok_or("Ainda carregando.")?;
    let Some(conta) = ver(world, |d| d.contas.get(&q.id).cloned())? else { return Ok(()) };
    if !de_maos_vazias() {
        // Um item por vez, anotando até onde foi: inventário cheio espera, e nada se perde nem se repete.
        for (i, (id, n)) in CHEGADA.iter().enumerate().skip(conta.chegada) {
            mudar_dando(world, q.corpo, &item(&format!("minecraft:{id}"), *n)?, |d| { d.conta(&q.id).chegada = i + 1; Ok(()) })?;
            if i + 1 == CHEGADA.len() {
                q.player.send_message("§6Bem-vindo a Eldravar! Seu kit de viagem está no inventário.");
            }
        }
        if !conta.mapa {
            q.player.send_message(&aventura::mapa(world, q)?);
        }
    }
    let montaria = q.corpo.vehicle().and_then(|n| api.entities.with_entity(world, n, |m| api.mobs.kind(m).is_some_and(|k| k.starts_with("trovaal:")))) == Some(true);
    let cena = Cena {
        em_pedralva: ver(world, |d| d.warps.get("spawn").is_some_and(|w| (w.pos[0] - pos[0]).hypot(w.pos[2] - pos[2]) < 120.0))?,
        voando: montaria,
        ovo: api.trocas.snapshot(q.corpo).is_some_and(|f| f.slots.iter().any(|s| ler_item(s).is_some_and(|i| i.1.starts_with("trovaal:ovo_")))),
    };
    let novos: Vec<usize> = (0..PASSOS.len()).filter(|i| !conta.marcos.contains(&marco(*i)) && (PASSOS[*i].feito)(&conta, &cena)).collect();
    if !novos.is_empty() {
        mudar(world, |d| {
            for i in &novos {
                d.conta(&q.id).marcos.insert(marco(*i));
                d.creditar(&q.id, PASSOS[*i].premio)?;
            }
            Ok(())
        })?;
        for i in &novos {
            q.player.send_message(&format!("§a✔ {}!§r Você ganhou {} coroas.", PASSOS[*i].titulo, PASSOS[*i].premio));
        }
    }
    let Some(i) = ver(world, |d| d.contas.get(&q.id).filter(|c| !c.sem_dicas).and_then(atual))? else { return Ok(()) };
    // Uma vez ao entrar e outra quando o passo muda. Ficou um minuto fora: é outra visita.
    let antes = tranca(&VISTOS).insert(q.id.clone(), (tick, i));
    if antes.is_none_or(|(t, p)| tick.saturating_sub(t) > 1200 || p != i) {
        q.player.send_message(&dica(i));
    }
    Ok(())
}
