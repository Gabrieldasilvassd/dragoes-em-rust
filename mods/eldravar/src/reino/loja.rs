//! A loja de efeitos: uma tela de baú com abas, em que cada ícone é um efeito. Quem decide e cobra é o comando `/efeitos`.
use super::*;
use crate::zonas::{self, ENFEITES, Enfeite, TIPOS};
use moddedmc_api::inventory_menu::{self, Access, Action, Control, Managed, ManagedSlots, MenuKind, Validity};
use std::sync::atomic::{AtomicU64, Ordering};

static TELA: OnceLock<(Managed, MenuKind)> = OnceLock::new();
/// A tela que vale para cada pessoa; as outras o servidor fecha sozinho.
static ABERTA: Mutex<BTreeMap<Id, u64>> = Mutex::new(BTreeMap::new());
static CONTA: AtomicU64 = AtomicU64::new(1);

const TIRAR: u64 = 10;
const TIRAR_TUDO: u64 = 11;
const ESCONDER: u64 = 12;
const FECHAR: u64 = 13;
/// Daqui para cima: mil por ação, mais o número do efeito.
const VER: u64 = 1000;
const COMPRAR: u64 = 2000;
const PROVAR: u64 = 3000;
/// O efeito que serve de ícone para cada aba.
const ABAS: [&str; 5] = ["cobre", "brasas", "asas_dragao", "runa", "acao_fogo"];

pub(super) fn register(reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
    let telas = inventory_menu::require_managed().map_err(|_| RegistrationError::InvalidDefinition)?;
    let tipo = telas.register(reg, |_| {}, clicou, vale, |_, _, _| false, |_, _| 0)?;
    TELA.set((telas, tipo)).map_err(|_| RegistrationError::DuplicateId)
}
fn vale(v: Validity<'_>) -> bool {
    std::str::from_utf8(v.context).is_ok_and(|id| tranca(&ABERTA).get(id) == Some(&v.inventory))
}

fn texto(t: &str, cor: &str) -> Value {
    Value::Compound(HashMap::from([("text".into(), Value::String(t.into())), ("color".into(), Value::String(cor.into())), ("italic".into(), Value::Byte(0))]))
}
/// `visual` é um item do jogo ou, sem os dois-pontos, um ícone da loja.
pub(super) fn item(visual: &str, nome: &str, cor: &str, linhas: &[(String, &str)], brilha: bool) -> Option<Vec<u8>> {
    item_quadro(visual, nome, cor, linhas, brilha, None)
}
/// `quadro` escolhe o desenho dentro de um visual animado.
pub(super) fn item_quadro(visual: &str, nome: &str, cor: &str, linhas: &[(String, &str)], brilha: bool, quadro: Option<f32>) -> Option<Vec<u8>> {
    let mut c = HashMap::from([
        ("minecraft:custom_name".to_string(), texto(nome, cor)),
        ("minecraft:lore".into(), Value::List(linhas.iter().map(|(t, cor)| texto(t, cor)).collect())),
        ("minecraft:enchantment_glint_override".into(), Value::Byte(brilha.into())),
    ]);
    if let Some(q) = quadro {
        c.insert("minecraft:custom_model_data".into(), Value::Compound(HashMap::from([("floats".into(), Value::List(vec![Value::Float(q)]))])));
    }
    let id = if visual.contains(':') { visual } else {
        c.insert("minecraft:item_model".into(), Value::String(format!("eldravar:loja/{visual}")));
        "minecraft:paper"
    };
    fastnbt::to_bytes(&HashMap::from([("id", Value::String(id.into())), ("count", Value::Int(1)), ("components", Value::Compound(c))])).ok()
}

/// Abre uma aba ou, com `detalhe`, a tela de compra de um efeito.
pub(super) fn abrir(world: World<'_>, player: &Player<'_>, id: &str, aba: usize, detalhe: Option<usize>) -> Res {
    let (meus, uso, nivel, discreto, saldo) = ver(world, |d| d.contas.get(id).map(|c| (c.enfeites.clone(), [&c.uso[0], &c.uso[1], &c.uso[2], &c.especial, &c.acao].map(Clone::clone), c.evolucao, c.discreto, c.coroas)).unwrap_or_default())?;
    let falta = |e: &Enfeite| if e.preco == 0 { Some("Só sai na Roleta da Sorte".to_string()) } else { (nivel < e.nivel).then(|| format!("Precisa do nível {} (você é {nivel})", e.nivel)) };
    let icone = |n: usize, e: &Enfeite, final_: Option<&str>| {
        let (dono, usando, falta) = (meus.contains(e.chave), uso[e.tipo] == e.chave, falta(e));
        let mut l = vec![(TIPOS[e.tipo].1.to_string(), "dark_gray")];
        if !dono && e.preco > 0 { l.push((format!("Preço: {} coroas", e.preco), if saldo >= e.preco { "gold" } else { "red" })); }
        l.push(if usando { ("Em uso".into(), "green") } else if dono { ("Já é seu".into(), "green") } else { falta.clone().map_or(("Disponível".into(), "aqua"), |f| (f, "red")) });
        if let Some(f) = final_ { l.push((f.into(), "yellow")); }
        let selo = if dono { "_seu" } else if falta.is_some() { "_preso" } else { "" };
        (VER + n as u64, item(&format!("{}{selo}", e.chave), e.nome, if usando { "green" } else { "white" }, &l, usando))
    };
    let mut casas: BTreeMap<usize, (Option<u64>, Option<Vec<u8>>)> = BTreeMap::new();
    let total = if detalhe.is_some() { 27 } else { 54 };
    let vidro = item("minecraft:black_stained_glass_pane", " ", "white", &[], false);
    let moedas = item("minecraft:gold_ingot", &format!("Você tem {saldo} coroas guardadas"), "gold", &[("Use /depositar para guardar mais.".into(), "gray"), (format!("{} de {} efeitos são seus.", meus.len(), ENFEITES.len()), "gray")], false);
    let titulo = if let Some(n) = detalhe {
        let e = ENFEITES.get(n).ok_or("Esse enfeite não existe.")?;
        for i in 0..27 { casas.insert(i, (None, vidro.clone())); }
        casas.insert(0, (None, moedas));
        casas.insert(4, (None, icone(n, e, None).1));
        casas.insert(11, (Some(PROVAR + n as u64), item("minecraft:ender_eye", "Experimentar", "aqua", &[("Veja no seu corpo por 15 segundos, de graça.".into(), "gray")], false)));
        casas.insert(13, match falta(e) {
            Some(f) => (None, item("minecraft:barrier", "Ainda não dá para comprar", "red", &[(f, "gray")], false)),
            None if saldo < e.preco => (None, item("minecraft:barrier", "Faltam coroas", "red", &[(format!("Custa {} e você tem {saldo}.", e.preco), "gray")], false)),
            None => (Some(COMPRAR + n as u64), item("minecraft:emerald", &format!("Comprar por {} coroas", e.preco), "green", &[("Fica seu para sempre e já entra em uso.".into(), "gray")], false)),
        });
        casas.insert(15, (Some(e.tipo as u64), item("minecraft:arrow", "Voltar", "white", &[], false)));
        format!("Loja: {}", e.nome)
    } else {
        for i in [1, 7].into_iter().chain(45..54) { casas.insert(i, (None, vidro.clone())); }
        casas.insert(0, (None, moedas));
        casas.insert(8, (None, item("minecraft:book", "Como funciona", "yellow", &["Clique em um efeito para experimentar ou comprar.", "Clique em um que já é seu para usar ou tirar.", "Dá para usar um de cada aba ao mesmo tempo."].map(|t| (t.into(), "gray")), false)));
        for (t, chave) in ABAS.iter().enumerate() {
            let atual = zonas::enfeite(&uso[t]).map_or("nenhum", |e| e.nome);
            casas.insert(2 + t, (Some(t as u64), item(chave, TIPOS[t].1, if t == aba { "green" } else { "white" }, &[(format!("Em uso: {atual}"), "gray")], t == aba)));
        }
        for (casa, (n, e)) in ENFEITES.iter().enumerate().filter(|(_, e)| e.tipo == aba).enumerate() {
            let (tag, i) = icone(n, e, Some(if uso[aba] == e.chave { "Clique para tirar" } else if meus.contains(e.chave) { "Clique para usar" } else { "Clique para ver" }));
            casas.insert(10 + casa / 7 * 9 + casa % 7, (Some(tag), i));
        }
        casas.insert(47, (Some(TIRAR + 100 * aba as u64), item("minecraft:bucket", "Tirar o desta aba", "white", &[], false)));
        casas.insert(49, (Some(FECHAR), item("minecraft:barrier", "Fechar", "red", &[], false)));
        casas.insert(51, (Some(TIRAR_TUDO), item("minecraft:lava_bucket", "Tirar todos", "white", &[("Continuam seus, só saem do corpo.".into(), "gray")], false)));
        casas.insert(53, (Some(ESCONDER + 100 * aba as u64), item(if discreto { "minecraft:ender_pearl" } else { "minecraft:ender_eye" }, if discreto { "Voltar a ver meu rastro e aura" } else { "Não ver meu rastro e aura" }, "white", &[("Os outros continuam vendo.".into(), "gray")], false)));
        format!("Loja de Efeitos: {}", TIPOS[aba].1)
    };
    tela(world, player, id, &titulo, total, casas)
}

pub(super) type Casas = BTreeMap<usize, (Option<u64>, Option<Vec<u8>>)>;
/// Mostra uma tela de baú em que nada sai nem entra: cada casa com número é um botão.
pub(super) fn tela(world: World<'_>, player: &Player<'_>, id: &str, titulo: &str, total: usize, mut casas: Casas) -> Res {
    let &(telas, tipo) = TELA.get().ok_or("A tela está fechada.")?;
    let controles: Vec<Control> = casas.iter().filter_map(|(i, (tag, _))| Some(Control { slot: u8::try_from(*i).ok()?, tag: (*tag)? })).collect();
    let acesso = vec![Access { take: false, insert: false }; total];
    let numero = CONTA.fetch_add(1, Ordering::Relaxed);
    tranca(&ABERTA).insert(id.into(), numero);
    let slots = ManagedSlots { world, access: &acesso, controls: &controles, context: id.as_bytes() };
    if telas.open(player, tipo, numero, titulo, slots, || Some((0..total).map(|i| casas.remove(&i).and_then(|c| c.1)).collect())) {
        Ok(String::new())
    } else {
        Err("Não deu para abrir a tela agora. Tente de novo.".into())
    }
}

/// Troca o que aparece na tela aberta, sem fechá-la. Falso quando a pessoa já saiu dela.
pub(super) fn trocar(world: World<'_>, id: &str, total: usize, mut casas: Casas) -> bool {
    let (Some(&(telas, tipo)), Some(numero)) = (TELA.get(), tranca(&ABERTA).get(id).copied()) else { return false };
    let pilhas: Vec<_> = (0..total).map(|i| casas.remove(&i).and_then(|c| c.1)).collect();
    telas.mutate(world, tipo, numero, &vec![Access { take: false, insert: false }; total], &pilhas, || true)
}
pub(super) fn fechar(id: &str) {
    tranca(&ABERTA).remove(id);
}
/// O clique vem do cliente: o número só escolhe o pedido, e o comando confere dono, nível e saldo.
fn clicou(a: Action<'_>) {
    let (grupo, resto) = (a.tag / 1000, usize::try_from(a.tag % 1000).unwrap_or(0));
    let efeito = if grupo > 0 { ENFEITES.get(resto) } else { None };
    a.player.with_entity_context(|world, corpo| {
        let Some(api) = API.get() else { return };
        let Some(id) = api.mobs.uuid(corpo).map(hex) else { return };
        let ir = |aba, detalhe| { let _ = abrir(world, &a.player, &id, aba, detalhe); };
        let pede = |args: &[&str]| {
            let r = como_jogador(a.player, args, None);
            let ok = r.is_ok();
            if let Ok(t) | Err(t) = r && !t.is_empty() { a.player.send_message(&t); }
            if let Some(v) = corpo.view() {
                api.efeitos.play_sound(world, v.position, if ok { "minecraft:entity.experience_orb.pickup" } else { "minecraft:block.note_block.bass" }, moddedmc_api::abi::SOUND_NEUTRAL, 0.5, 1.0);
            }
        };
        let (meu, em_uso) = efeito.map_or((false, false), |e| ver(world, |d| d.contas.get(&id).map(|c| (c.enfeites.contains(e.chave), [&c.uso[0], &c.uso[1], &c.uso[2], &c.especial, &c.acao][e.tipo] == e.chave))).ok().flatten().unwrap_or_default());
        if let Some(carta) = a.tag.checked_sub(aventura::torre::BOTAO) {
            pede(&["dungeon", "carta", &(carta + 1).to_string()]);
            return;
        }
        if let Some(ramo) = a.tag.checked_sub(arvore::BOTAO) {
            if let Some(r) = usize::try_from(ramo / 10).ok().and_then(|n| crate::habilidades::RAMOS.get(n)) { pede(&["habilidades", "melhorar", r.chave]); }
            let _ = arvore::abrir(world, &a.player, &id);
            return;
        }
        match (a.tag, efeito) {
            (FECHAR, _) => fechar(&id),
            (TIRAR_TUDO, _) => { pede(&["efeitos", "tirar"]); ir(0, None); }
            (_, Some(e)) if grupo == VER / 1000 => {
                if em_uso { pede(&["efeitos", "tirar", TIPOS[e.tipo].0]); } else if meu { pede(&["efeitos", "usar", e.chave]); }
                ir(e.tipo, (!meu).then_some(resto));
            }
            (_, Some(e)) if grupo == COMPRAR / 1000 => { pede(&["efeitos", "comprar", e.chave]); ir(e.tipo, None); }
            (_, Some(e)) if grupo == PROVAR / 1000 => { tranca(&ABERTA).remove(&id); pede(&["efeitos", "provar", e.chave]); }
            (t, None) if t < 5 => ir(resto, None),
            (t, None) if t < 1000 && resto / 100 < 5 => match t % 100 {
                TIRAR => { pede(&["efeitos", "tirar", TIPOS[resto / 100].0]); ir(resto / 100, None); }
                ESCONDER => { pede(&["efeitos", "esconder"]); ir(resto / 100, None); }
                _ => {}
            },
            _ => {}
        }
    });
}
