//! Regras do servidor: saldo, casas, warps, kits, VIP, clãs, terrenos, mercado e registro de blocos.
//! Tudo mora num único registro salvo com o mundo. Trocas entre inventário e saldo são uma só
//! transação do servidor, então uma queda no meio não cria nem some com moedas.
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs::OpenOptions,
    io::{BufRead, BufReader, Write},
    sync::{LazyLock, Mutex, MutexGuard, OnceLock, PoisonError, mpsc},
    time::{SystemTime, UNIX_EPOCH},
};

use fastnbt::Value;
use moddedmc_api::{
    Command, InterfaceUnavailable, Menu, MenuButton, Player, Pos, RegistrationError, Registry,
    commands::{self, Argument, Branch, Commands, Node},
    containers::{self, Containers, NO_FACE},
    content::{self, BlockUpdate, Content, ContentEvent, UPDATE_CLIENTS, UPDATE_KNOWN_SHAPE, World, WorldExtension},
    effects::{self, Effects},
    entities::{self, DimensionTravel, Entities, Entity},
    interaction::{
        self, ExplosionBlocks, Interaction, InteractionExtension, PlayerBlockAction, PlayerBlockPermission,
        PreUseRay, UseMob, UseResult,
    },
    lifecycle::{self, Lifecycle},
    living_death,
    mobs::{self, Mobs},
    player_damage::{self, DamageSource},
    player_transactions::{self, ArchiveEdit, ArchiveTransfers, DurableOverflowGive, SlotEdit},
    saved_data::{self, Key, SavedData},
    stacks::{self, Displays, ItemDisplay},
};
use serde::{Deserialize, Serialize};

use crate::{
    disputa::{self, Disputa},
    evento::{self, Evento},
    historia::{CAPITULOS, Passo},
};

mod arvore;
mod aventura;
mod esquiva;
mod loja;
mod trilha;

type Id = String;
type Res = Result<String, String>;

const MOEDA: &str = "eldravar:coroa";
const PRECO_TERRENO: u64 = 25;
const PRECO_ESTABULO: u64 = 60;
const ESPERA_VIAGEM: u64 = 60;
const DIA: u64 = 86_400;
const NIVEL_MAXIMO: u64 = 10;
/// Terrenos a mais por membro a cada nível do clã.
const TERRENOS_POR_NIVEL: usize = 2;
const REGISTRO: &str = "eldravar-blocos.tsv";

struct Rank {
    nome: &'static str,
    casas: usize,
    terrenos: usize,
}
/// A posição na lista é o nível gravado na conta.
const RANKS: [Rank; 4] = [
    Rank { nome: "aldeao", casas: 2, terrenos: 4 },
    Rank { nome: "escudeiro", casas: 4, terrenos: 9 },
    Rank { nome: "cavaleiro", casas: 8, terrenos: 16 },
    Rank { nome: "lorde", casas: 12, terrenos: 25 },
];

struct Kit {
    nome: &'static str,
    nivel: usize,
    espera: u64,
    itens: &'static [(&'static str, i32)],
}
const KITS: [Kit; 4] = [
    Kit { nome: "inicial", nivel: 0, espera: DIA, itens: &[("minecraft:stone_sword", 1), ("minecraft:stone_pickaxe", 1), ("minecraft:bread", 16), ("minecraft:torch", 16)] },
    Kit { nome: "escudeiro", nivel: 1, espera: DIA, itens: &[("minecraft:cooked_beef", 16), ("minecraft:arrow", 32)] },
    Kit { nome: "cavaleiro", nivel: 2, espera: DIA, itens: &[("minecraft:cooked_beef", 32), ("minecraft:glow_berries", 10)] },
    Kit { nome: "lorde", nivel: 3, espera: DIA, itens: &[("minecraft:cooked_beef", 64), ("minecraft:glow_berries", 20), ("minecraft:saddle", 1)] },
];

/// Item, quantidade e prêmio. Três por dia, iguais para todos.
const MISSOES: [(&str, i32, u64); 12] = [
    ("minecraft:wheat", 32, 8), ("minecraft:cod", 8, 7), ("minecraft:iron_ingot", 12, 14), ("minecraft:oak_log", 48, 7),
    ("minecraft:bone", 16, 6), ("minecraft:gold_ingot", 6, 14), ("minecraft:coal", 32, 9), ("minecraft:leather", 10, 10),
    ("minecraft:rotten_flesh", 24, 6), ("minecraft:diamond", 2, 35), ("minecraft:string", 16, 6), ("minecraft:salmon", 8, 8),
];
const RELIQUIAS: usize = 8;
const LIVROS: [(&str, &str); 6] = [
    ("A Fundação", "Quando a tempestade partiu o continente, três casas dividiram a última ilha firme. Pedralva foi erguida no alto para que nenhuma delas governasse sozinha."),
    ("Os Trovaal", "Azuis como o temporal, de quatro asas e chifres longos. Não obedecem a correntes: aceitam bagas luminosas de quem sobe a montanha sem medo."),
    ("As Oito Relíquias", "Oito vasos guardam as cinzas dos fundadores: um no ninho, um na torre roxa, um no navio, um ao pé do farol, um na arena, um no moinho e dois no castelo. Quem tocar todos será honrado."),
    ("Crônicas de Norvendal", "No norte gelado, o primeiro rei dormiu sete invernos ao lado de um dragão de gelo. Quando acordou, o castelo já estava de pé e o dragão guardava a porta."),
    ("Crônicas de Solmar", "Solmar nasceu de um poço no deserto. A rainha ofereceu a primeira água a um dragão ferido, e ele acendeu os fornos que ergueram as cúpulas."),
    ("Crônicas de Brasmonte", "A rocha negra de Brasmonte ainda é morna. Dizem que um dragão antigo dorme sob o trono e que as forjas usam o fôlego dele."),
];
/// Papel do morador e o que ele diz; a frase muda com o tempo.
const FALAS: &[(&str, &[&str])] = &[
    ("rei", &["Bem-vindo à minha corte. Sente-se, coma e conte de onde vem.", "Um reino se mede pelos dragões que confiam nele.", "O tesoureiro separa coroas todo dia para quem nos visita. Procure na masmorra, atrás das celas."]),
    ("conselheiro", &["Fale baixo, o conselho está reunido.", "Quem quer fundar um clã deve usar a mesa do conselho, no primeiro andar."]),
    ("guarda", &["Circulando, viajante. Armas na bainha dentro dos muros.", "As escadas do pátio levam ao alto da muralha. A vista vale a subida.", "Tudo calmo no meu turno."]),
    ("sabio", &["Dragão com fome não obedece. Alimente antes de montar.", "Encoste no púlpito e leia as crônicas do reino.", "Uma dragoa e um dragão bem cuidados botam um ovo. Deixe perto do fogo."]),
    ("sacerdote", &["Toque o altar e receba a bênção deste reino.", "Cada reino guarda uma bênção diferente. Visite os três."]),
    ("tratador", &["Escova e carinho valem tanto quanto comida.", "Um dragão feliz cresce mais depressa.", "Cuidado com a cauda!"]),
    ("treinador", &["Mire no centro do alvo e solte devagar.", "Aço de dragão corta melhor que diamante. Precisa de sangue do dragão certo."]),
    ("criado", &["A cama está arrumada, pode descansar.", "O rei ronca mais alto que um dragão."]),
    ("guardiao", &["Esses ovos são relíquias. Olhe com os olhos.", "Quer um ovo de verdade? A chocadeira fica perto do portão oeste."]),
    ("carcereiro", &["As celas estão vazias. Por enquanto.", "O tesouro fica no fim do corredor. Uma parte por dia, sem empurrar."]),
    ("jardineiro", &["Pise só no caminho, por favor.", "O coreto é o melhor lugar para ver o pôr do sol."]),
    ("bardo", &["Toque os blocos musicais e me acompanhe!", "Conheço uma canção sobre um dragão que tinha medo de galinha."]),
    ("fregues", &["O ensopado daqui levanta defunto.", "Sente aí, a próxima rodada é sua."]),
    ("aprendiz", &["O mestre diz que só erro o dedo, nunca o ferro.", "Osso de dragão não derrete em forja comum."]),
    ("fiel", &["Os dragões ouvem quem pede com calma."]),
    ("mestre", &["Há três missões novas por dia no quadro.", "Aventureiro bom é o que volta."]),
    ("aventureiro", &["Achei um tesouro no meio do labirinto. Duvido você achar.", "Já visitou Pedralva? A arena de lá não perdoa."]),
    ("criadora", &["Ovo gosta de calor. Uma fogueira por perto ajuda.", "Filhote come pouco, mas come sempre."]),
    ("banhista", &["A água está uma maravilha. Toque o vaso e relaxe."]),
    ("professora", &["Silêncio, turma! Quem sabe quantas asas tem um Trovaal?", "Leia a lição do dia no púlpito."]),
    ("aluno", &["Quatro! São quatro asas!"]),
    ("aluna", &["Quando eu crescer, vou voar num dragão de gelo."]),
    ("crianca", &["Aposto que chego antes de você no centro do labirinto!", "Meu ovo de dragão vai chocar amanhã. Eu acho.", "Joga xadrez gigante comigo?"]),
    ("morador", &["Bom dia, viajante!", "A feira da praça compra quase tudo.", "Jogue uma coroa na fonte. Às vezes ela devolve.", "Pode sentar, a casa é de todos.", "Dizem que a guilda paga bem.", "Hoje vi um dragão passar por cima do castelo."]),
];
fn missoes_de(dia: u64) -> [usize; 3] {
    let n = MISSOES.len();
    let i = usize::try_from(dia).unwrap_or(0) * 5;
    [i % n, (i + 4) % n, (i + 9) % n]
}
fn nome_item(id: &str) -> String {
    crate::ITENS.iter().find(|i| i.0 == id).map_or_else(|| id.split(':').next_back().unwrap_or(id).replace('_', " "), |i| i.2.into())
}

#[derive(Clone, Serialize, Deserialize)]
struct Local {
    dim: String,
    pos: [f64; 3],
    olhar: [f32; 2],
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Conta {
    nome: String,
    coroas: u64,
    casas: BTreeMap<String, Local>,
    kits: BTreeMap<String, u64>,
    vip: usize,
    vip_ate: u64,
    convite: Option<String>,
    /// Dia e números das missões já entregues nele.
    missoes: (u64, BTreeSet<usize>),
    reliquias: BTreeSet<u8>,
    /// Lugares da história já visitados, em qualquer ordem.
    marcos: BTreeSet<String>,
    /// Capítulos concluídos.
    capitulo: usize,
    /// Nível de evolução, pago com material das áreas de caça.
    evolucao: usize,
    /// Degraus de cada ramo, na ordem de `habilidades::RAMOS`.
    habilidades: crate::habilidades::Ramos,
    /// Maior andar vencido em cada dungeon.
    dungeons: [u8; 4],
    /// Até que andar pode entrar em cada torre. Volta ao primeiro quando desiste.
    torre_nivel: [u8; 4],
    /// Caiu nesta torre, neste andar, e ainda não decidiu o que fazer.
    caido: Option<(aventura::torre::Torre, usize)>,
    /// Torres já descobertas e baús abertos no dia, por tema e andar.
    torres: BTreeSet<String>,
    baus: BTreeMap<String, (u64, u32)>,
    /// Rastros, auras e asas liberados e os que estão em uso, um de cada tipo.
    enfeites: BTreeSet<String>,
    uso: [String; 3],
    /// Efeito especial em uso. Fica separado para o registro antigo continuar valendo.
    especial: String,
    /// Efeito dos golpes, flechas, blocos, abates e teleportes.
    acao: String,
    /// Não vê os próprios efeitos, para não atrapalhar a mira.
    discreto: bool,
    /// Dia do último giro grátis da roleta.
    giro: u64,
    recordes: BTreeMap<String, u64>,
    duelos: u64,
    abates: u64,
    /// De onde saiu do mundo aberto para as ilhas do céu; /mundo volta para cá.
    saida: Option<Local>,
    /// Reino jurado, na ordem de `disputa::REINOS`. É para sempre.
    reino: Option<usize>,
    /// Já recebeu o livro do operador.
    guia: bool,
    /// Já recebeu o mapa do mundo.
    mapa: bool,
    /// Quantos itens do kit de chegada já recebeu.
    chegada: usize,
    /// Pediu para as dicas não aparecerem sozinhas.
    sem_dicas: bool,
}
impl Conta {
    fn andares(&self) -> u64 {
        self.dungeons.iter().map(|n| u64::from(*n)).sum()
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Cla {
    dono: Id,
    membros: Vec<Id>,
    cofre: u64,
    /// Metas semanais cumpridas até hoje.
    metas: u64,
    /// Semana, pontos feitos nela e se a meta já foi paga.
    semana: (u64, u64, bool),
}
impl Cla {
    fn nivel(&self) -> u64 {
        1 + self.metas.min(NIVEL_MAXIMO - 1)
    }
    fn meta(&self) -> u64 {
        10 + 5 * self.nivel()
    }
    fn pontos(&self, semana: u64) -> u64 {
        if self.semana.0 == semana { self.semana.1 } else { 0 }
    }
}
/// `dono` vazio é área do servidor.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Terreno {
    dono: Option<Id>,
    confiados: Vec<Id>,
    cla: bool,
    pvp: bool,
}
#[derive(Clone, Serialize, Deserialize)]
struct Oferta {
    id: u64,
    dono: Id,
    preco: u64,
    item: Vec<u8>,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Dados {
    contas: BTreeMap<Id, Conta>,
    clas: BTreeMap<String, Cla>,
    terrenos: BTreeMap<String, Terreno>,
    warps: BTreeMap<String, Local>,
    /// Blocos clicáveis do reino: "dimensão|x|y|z" para a ação.
    pontos: BTreeMap<String, String>,
    mercado: Vec<Oferta>,
    proxima: u64,
    evento: Evento,
    disputa: Disputa,
    torres: Vec<aventura::torre::Torre>,
    /// Sobe a cada gravação: o servidor recusa uma troca cujos bytes não mudaram.
    passo: u64,
}

impl Dados {
    fn conta(&mut self, id: &str) -> &mut Conta {
        self.contas.entry(id.into()).or_default()
    }
    fn por_nome(&self, nome: &str) -> Result<Id, String> {
        self.contas
            .iter()
            .find(|(_, c)| c.nome.eq_ignore_ascii_case(nome))
            .map(|(id, _)| id.clone())
            .ok_or_else(|| format!("Não conheço ninguém chamado {nome}."))
    }
    fn nome(&self, id: &str) -> &str {
        self.contas.get(id).map_or("desconhecido", |c| &c.nome)
    }
    fn nivel(&self, id: &str) -> usize {
        self.contas.get(id).filter(|c| c.vip_ate > agora()).map_or(0, |c| c.vip.min(RANKS.len() - 1))
    }
    fn cla_de(&self, id: &str) -> Option<&str> {
        self.clas.iter().find(|(_, c)| c.membros.iter().any(|m| m == id)).map(|(n, _)| n.as_str())
    }
    fn mesmo_cla(&self, a: &str, b: &str) -> bool {
        self.cla_de(a).is_some_and(|c| self.cla_de(b) == Some(c))
    }
    fn pode(&self, chave: &str, id: &str, mexer: bool) -> bool {
        self.terrenos.get(chave).is_none_or(|t| match &t.dono {
            None => !mexer,
            Some(dono) => dono == id || t.confiados.iter().any(|c| c == id) || (t.cla && self.mesmo_cla(dono, id)),
        })
    }
    fn limite_terrenos(&self, id: &str) -> usize {
        let bonus = self.cla_de(id).and_then(|n| self.clas.get(n)).map_or(0, |c| usize::try_from(c.nivel() - 1).unwrap_or(0));
        RANKS[self.nivel(id)].terrenos + bonus * TERRENOS_POR_NIVEL
    }
    /// Fecha a disputa se a semana virou e paga quem ajudou o reino vencedor, na mesma gravação.
    fn fechar_disputa(&mut self, semana: u64) -> Option<(String, Vec<Id>)> {
        let (texto, mut premiados) = self.disputa.fechar(semana)?;
        // Saldo no limite não pode impedir o prêmio dos outros.
        premiados.retain(|id| self.creditar(id, disputa::PREMIO).is_ok());
        Some((texto, premiados))
    }
    /// Soma pontos para o reino jurado e para o clã.
    fn pontuar(&mut self, id: &str, pontos: u64, semana: u64) -> String {
        let mut texto = String::new();
        if let Some(r) = self.contas.get(id).and_then(|c| c.reino).filter(|r| *r < disputa::REINOS.len()) {
            if self.disputa.semana != semana {
                self.fechar_disputa(semana);
            }
            *self.disputa.pontos[r].entry(id.into()).or_default() += pontos;
            texto = format!(" {}{}§r: {} na disputa.", disputa::REINOS[r].2, disputa::REINOS[r].1, self.disputa.total(r));
        }
        texto + &self.pontuar_cla(id, pontos, semana)
    }
    /// Meta semanal do clã. Ao bater a meta, paga o cofre uma vez e sobe o nível.
    fn pontuar_cla(&mut self, id: &str, pontos: u64, semana: u64) -> String {
        let Some(nome) = self.cla_de(id).map(String::from) else { return String::new() };
        let Some(c) = self.clas.get_mut(&nome) else { return String::new() };
        let (antes, paga) = if c.semana.0 == semana { (c.semana.1, c.semana.2) } else { (0, false) };
        let (meta, premio) = (c.meta(), 40 + 20 * c.nivel());
        c.semana = (semana, antes + pontos, paga);
        if paga || antes + pontos < meta {
            return if paga { String::new() } else { format!(" Clã {nome}: {} de {meta} pontos na semana.", antes + pontos) };
        }
        c.semana.2 = true;
        c.metas += 1;
        c.cofre = c.cofre.saturating_add(premio);
        format!(" §6Clã {nome} bateu a meta da semana! O cofre ganhou {premio} coroas e o clã está no nível {}.§r", c.nivel())
    }
    fn debitar(&mut self, id: &str, valor: u64) -> Result<(), String> {
        let c = self.conta(id);
        c.coroas = c.coroas.checked_sub(valor).ok_or_else(|| format!("Saldo insuficiente: você tem {} coroas e precisa de {valor}.", c.coroas))?;
        Ok(())
    }
    fn creditar(&mut self, id: &str, valor: u64) -> Result<(), String> {
        let c = self.conta(id);
        c.coroas = c.coroas.checked_add(valor).ok_or("Saldo no limite.")?;
        Ok(())
    }
}

struct Api {
    content: Content,
    entities: Entities,
    efeitos: Effects,
    travel: DimensionTravel,
    mobs: Mobs,
    interaction: Interaction,
    commands: Commands,
    vida: Lifecycle,
    containers: Containers,
    saved: SavedData,
    trocas: ArchiveTransfers,
    dar: DurableOverflowGive,
    apoios: Displays,
}
static API: OnceLock<Api> = OnceLock::new();
static CHAVE: OnceLock<Key> = OnceLock::new();
/// Último valor lido ou gravado, com os bytes exatos para as transações.
static CACHE: Mutex<Option<(Vec<u8>, Dados)>> = Mutex::new(None);

struct Viagem {
    id: [u8; 16],
    quando: u64,
    de: [f64; 3],
    para: Local,
}
static VIAGENS: Mutex<Vec<Viagem>> = Mutex::new(Vec::new());
static TIQUE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn tranca<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}
fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
fn hex(id: [u8; 16]) -> Id {
    id.iter().map(|b| format!("{b:02x}")).collect()
}
fn chunk(dim: &str, x: i32, z: i32) -> String {
    format!("{dim}|{}|{}", x >> 4, z >> 4)
}
fn nome_valido(n: &str) -> Result<String, String> {
    let n = n.to_lowercase();
    if (2..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { Ok(n) } else { Err("Use de 2 a 16 letras sem acento, números ou _.".into()) }
}

/// Abre os dados. Um registro ilegível é erro: nunca é trocado por um vazio.
fn abrir(world: World<'_>) -> Result<MutexGuard<'static, Option<(Vec<u8>, Dados)>>, String> {
    let (api, chave) = API.get().zip(CHAVE.get()).ok_or("Sistema ainda carregando.")?;
    let mut cache = tranca(&CACHE);
    if cache.is_none() {
        let lido = match api.saved.read(&world, *chave) {
            Some(b) => {
                let d = serde_json::from_slice(&b).map_err(|e| format!("Dados do reino ilegíveis: {e}"))?;
                (b, d)
            }
            None => {
                let d = Dados::default();
                let b = serde_json::to_vec(&d).map_err(|e| e.to_string())?;
                if api.saved.commit(&world, *chave, &b) != Some(true) {
                    return Err("Não consegui gravar os dados do reino.".into());
                }
                (b, d)
            }
        };
        *cache = Some(lido);
    }
    Ok(cache)
}

fn ver<T>(world: World<'_>, f: impl FnOnce(&Dados) -> T) -> Result<T, String> {
    abrir(world)?.as_ref().map(|(_, d)| f(d)).ok_or_else(|| "Sem dados.".into())
}

/// Muda os dados e grava com `salvar(antes, depois)`. Se algo falhar, nada muda.
fn mudar_com<T>(world: World<'_>, f: impl FnOnce(&mut Dados) -> Result<T, String>, salvar: impl FnOnce(&Api, Key, &[u8], &[u8]) -> bool) -> Result<T, String> {
    let mut cache = abrir(world)?;
    let (antes, dados) = cache.as_ref().ok_or("Sem dados.")?;
    let mut novo = dados.clone();
    let saida = f(&mut novo)?;
    novo.passo = novo.passo.wrapping_add(1);
    let depois = serde_json::to_vec(&novo).map_err(|e| e.to_string())?;
    let (api, chave) = API.get().zip(CHAVE.get()).ok_or("Sistema ainda carregando.")?;
    if !salvar(api, *chave, antes, &depois) {
        return Err("O servidor recusou a operação e nada mudou. Tente de novo.".into());
    }
    *cache = Some((depois, novo));
    Ok(saida)
}
fn mudar<T>(world: World<'_>, f: impl FnOnce(&mut Dados) -> Result<T, String>) -> Result<T, String> {
    mudar_com(world, f, |api, k, _, depois| api.saved.commit(&world, k, depois) == Some(true))
}
/// Entrega um item junto com a mudança dos dados. O que não couber cai no chão.
fn mudar_dando<T>(world: World<'_>, quem: Entity<'_>, item: &[u8], f: impl FnOnce(&mut Dados) -> Result<T, String>) -> Result<T, String> {
    mudar_com(world, f, |api, k, antes, depois| api.dar.give_archive(world, quem, item, k, antes, depois))
}
/// Tira itens do inventário junto com a mudança dos dados.
fn mudar_tirando<T>(world: World<'_>, quem: Entity<'_>, slots: &[SlotEdit<'_>], f: impl FnOnce(&mut Dados) -> Result<T, String>) -> Result<T, String> {
    mudar_com(world, f, |api, k, antes, depois| {
        api.trocas.compare(world, quem, ArchiveEdit { key: k, expected: Some(antes), replacement: depois, slots, selected: None, selected_after: None, cursor: None, item: None })
    })
}

fn ler_item(raw: &[u8]) -> Option<(HashMap<String, Value>, String, i32)> {
    let nbt: HashMap<String, Value> = fastnbt::from_bytes(raw).ok()?;
    let Some(Value::String(id)) = nbt.get("id") else { return None };
    let Some(Value::Int(n)) = nbt.get("count") else { return None };
    let (id, n) = (id.clone(), *n);
    Some((nbt, id, n))
}
fn item(id: &str, n: i32) -> Result<Vec<u8>, String> {
    fastnbt::to_bytes(&HashMap::from([("id", Value::String(id.into())), ("count", Value::Int(n))])).map_err(|e| e.to_string())
}
/// Slots a alterar para tirar até `quero` unidades do item, e quantas saem.
fn tirar(slots: &[Vec<u8>], item: &str, quero: u64) -> Result<(Vec<(u32, Vec<u8>)>, u64), String> {
    let (mut edicoes, mut total) = (Vec::new(), 0);
    for (i, raw) in (0u32..).zip(slots.iter().take(36)) {
        let Some((mut nbt, id, n)) = ler_item(raw) else { continue };
        let falta = quero - total;
        if id != item || falta == 0 {
            continue;
        }
        let tira = u64::try_from(n).unwrap_or(0).min(falta);
        let sobra = n - i32::try_from(tira).map_err(|e| e.to_string())?;
        nbt.insert("count".into(), Value::Int(sobra));
        edicoes.push((i, if sobra > 0 { fastnbt::to_bytes(&nbt).map_err(|e| e.to_string())? } else { Vec::new() }));
        total += tira;
    }
    Ok((edicoes, total))
}

pub fn start() -> Result<(), InterfaceUnavailable> {
    let interaction = interaction::require()?;
    for e in [InteractionExtension::GlobalBlockPermission, InteractionExtension::PreUseRay, InteractionExtension::ExplosionBlocks, InteractionExtension::PreLivingUse] {
        interaction.require_extension(e)?;
    }
    let content = content::require()?;
    content.require_extension(WorldExtension::DescribeState)?;
    let commands = commands::require()?;
    commands.require_tree()?;
    arvore::start()?;
    aventura::start()?;
    let _ = API.set(Api {
        content,
        entities: entities::require()?,
        efeitos: effects::require()?,
        travel: entities::require_dimension_travel()?,
        mobs: mobs::require()?,
        interaction,
        commands,
        vida: lifecycle::require()?.require_player_join()?,
        containers: containers::require()?,
        saved: saved_data::require()?,
        trocas: player_transactions::require_archive_transfers()?,
        dar: player_transactions::require_durable_overflow_give()?,
        apoios: stacks::require_displays()?,
    });
    Ok(())
}

/// Raiz, descrição e formas de uso. `<x>` é texto, `#x` é número, `!` no início pede operador.
const COMANDOS: [(&str, &str, &[&str]); 38] = [
    ("menu", "Abre o menu de Eldravar", &[""]),
    ("saldo", "Mostra suas coroas guardadas", &[""]),
    ("ricos", "As maiores fortunas", &[""]),
    ("pagar", "Envia coroas do seu saldo", &["<jogador> #valor"]),
    ("depositar", "Guarda as moedas do inventário", &["", "#valor"]),
    ("sacar", "Transforma saldo em moedas", &["#valor"]),
    ("casa", "Viaja para uma casa sua", &["", "<nome>"]),
    ("casas", "Lista suas casas", &[""]),
    ("marcarcasa", "Marca uma casa onde você está", &["", "<nome>"]),
    ("apagarcasa", "Apaga uma casa", &["<nome>"]),
    ("lobby", "Viaja para o lobby, sem luta e sem fome", &[""]),
    ("dicas", "Ideias do que fazer, até o primeiro dragão e além", &["", "parar"]),
    ("mapa", "Entrega o mapa de Eldravar, com você marcado nele", &[""]),
    ("mundo", "Volta das ilhas para onde você estava no mundo aberto", &[""]),
    ("pve", "Áreas de caça, com material para evoluir", &["", "bosque", "cripta", "fornalha"]),
    ("pvp", "Viaja para o Campo de Batalha", &[""]),
    ("duelo", "Desafia alguém na arena", &["", "aceitar", "assistir", "<jogador>"]),
    ("dungeon", "Torres de vinte andares, cartas e a Masmorra", &["", "masmorra", "comecar", "ir #numero", "andar #numero", "carta", "carta #numero", "oferta <item>", "renascer <item> #andar", "sair", "desistir"]),
    ("torre", "Registra a torre deste lugar", &["!", "!fundar <tema>", "!remover", "!nivel #numero"]),
    ("evoluir", "Sobe de nível com material e coroas", &["", "subir"]),
    ("habilidades", "Árvore de cura, magia, espada, escudo, arco e força", &["", "melhorar <ramo>"]),
    ("efeitos", "Rastros, asas e auras", &["", "rastro", "aura", "asas", "especial", "acao", "esconder", "usar <nome>", "comprar <nome>", "provar <nome>", "tirar"]),
    ("roleta", "Roleta da Sorte, paga com coroas do jogo", &["", "girar"]),
    ("jogo", "Jogos do lobby e recordes", &["", "chao", "luzes", "torre", "sair"]),
    ("spawn", "Viaja para Pedralva", &[""]),
    ("warp", "Viaja para um lugar público", &["", "<nome>"]),
    ("marcarwarp", "Cria um lugar público", &["!<nome>"]),
    ("kit", "Recebe um kit", &["", "<nome>"]),
    ("vip", "Mostra ou concede VIP", &["", "!dar <jogador> <rank> #dias"]),
    ("cla", "Clãs", &["", "criar <nome>", "convidar <jogador>", "entrar", "sair", "expulsar <jogador>", "depositar #valor", "sacar #valor"]),
    ("terreno", "Proteção de terreno", &["", "comprar", "liberar", "confiar <jogador>", "cla", "!proteger #raio", "!arena #raio"]),
    ("casadragao", "Constrói uma casa de dragão no seu terreno", &["", "construir"]),
    ("missao", "Missões do dia", &["", "entregar #numero"]),
    ("evento", "Eventos da semana, com hora marcada e prêmios", &["", "participar", "sair", "!iniciar <tipo> #minutos", "!encerrar", "!esconder"]),
    ("disputa", "Disputa entre os três reinos", &["", "!encerrar"]),
    ("historia", "A Coroa Partida, a história de Eldravar", &["", "concluir", "diario", "ler #numero"]),
    ("ponto", "Marca um bloco clicável do reino", &["!<acao>"]),
    ("mercado", "Mercado dos jogadores", &["", "vender #preco", "comprar #numero", "retirar #numero"]),
];

pub fn register(reg: &mut Registry<'_>) -> Result<(), RegistrationError> {
    let api = API.get().ok_or(RegistrationError::InvalidDefinition)?;
    let _ = CHAVE.set(api.saved.register(reg, "reino")?);
    for (tag, (raiz, descricao, formas)) in (0u64..).zip(COMANDOS.iter()) {
        let mut nos: Vec<Branch<'_>> = Vec::new();
        for forma in formas.iter() {
            let (op_level, forma) = forma.strip_prefix('!').map_or((0, *forma), |f| (2, f));
            let mut pai = None;
            for (i, parte) in forma.split_whitespace().enumerate() {
                let (name, argument) = if let Some(n) = parte.strip_prefix('#') {
                    (n, Argument::Integer { min: 1, max: 1_000_000_000 })
                } else if let Some(n) = parte.strip_prefix('<') {
                    (n.trim_end_matches('>'), Argument::Word)
                } else {
                    (parte, Argument::Literal)
                };
                let ultimo = i + 1 == forma.split_whitespace().count();
                // "carta" e "carta #numero" dividem o mesmo começo: o nome não pode entrar duas vezes.
                let lugar = nos.iter().position(|n| n.node.parent == pai && n.node.name == name).unwrap_or_else(|| {
                    nos.push(Branch { node: Node { parent: pai, name, argument, tag: None }, op_level });
                    nos.len() - 1
                });
                if ultimo {
                    nos[lugar].node.tag = Some(tag);
                }
                pai = u32::try_from(lugar).ok();
            }
        }
        api.commands.add_tree(reg, raiz, descricao, 0, formas.contains(&"").then_some(tag), &nos)?;
    }
    api.commands.add_tree(reg, "registro", "Últimas mudanças de blocos por perto", 2, Some(REGISTRO_TAG), &[])?;
    api.commands.add_tree(reg, "guia", "Entrega o Guia do Operador", 2, Some(GUIA_TAG), &[])?;
    api.interaction.on_global_block_permission(reg, bloco)?;
    api.interaction.on_pre_use_ray(reg, usar)?;
    api.interaction.on_pre_use_living(reg, conversar)?;
    api.interaction.on_explosion_blocks(reg, explosao)?;
    player_damage::require().map_err(|_| RegistrationError::InvalidDefinition)?.on_pre_damage_with_source(reg, poupar)?;
    living_death::require().map_err(|_| RegistrationError::InvalidDefinition)?.subscribe(reg, abate)?;
    entities::require().map_err(|_| RegistrationError::InvalidDefinition)?.on_any_damage_accepted(reg, aventura::acertou)?;
    moddedmc_api::block_output::require().map_err(|_| RegistrationError::InvalidDefinition)?.on_player_break(reg, aventura::quebrou)?;
    loja::register(reg)?;
    esquiva::register(reg)?;
    api.vida.on_player_join(reg, |world, player, uuid| {
        let id = hex(uuid);
        if let Err(e) = conhecer(world, player, &id) {
            moddedmc_api::warn(&e);
        }
        if ver(world, |d| d.contas.get(&id).is_none_or(|c| c.capitulo == 0)) == Ok(true) {
            player.send_message("§6Eldravar é livre: explore, voe e construa como quiser. Se quiser saber por que os dragões se calaram, use /historia. Para ir à capital, /spawn.");
        }
        if let Ok(Some(nome)) = ver(world, |d| (d.evento.fim > agora()).then(|| d.evento.tipo().nome)) {
            player.send_message(&format!("§6{nome} está acontecendo agora! Use /evento para participar."));
        }
    })?;
    api.content.on_tick(reg, tique)
}
const REGISTRO_TAG: u64 = 1000;
const GUIA_TAG: u64 = 1001;

struct Quem<'a> {
    player: Player<'a>,
    corpo: Entity<'a>,
    uuid: [u8; 16],
    id: Id,
}

pub fn command(tag: u64, cmd: &Command<'_>) -> i32 {
    let Some(api) = API.get() else { return 0 };
    let Some(world) = api.content.command_world(cmd) else { return 0 };
    let raiz = usize::try_from(tag).ok().and_then(|t| COMANDOS.get(t)).map_or(if tag == GUIA_TAG { "guia" } else { "registro" }, |c| c.0);
    let palavras: Vec<&str> = cmd.input.trim_start_matches('/').split_whitespace().collect();
    // Dentro de `execute`, a linha inteira chega aqui: o comando começa depois do último `run`.
    let inicio = if palavras.first() == Some(&raiz) { 0 } else { palavras.windows(2).rposition(|p| p[0] == "run" && p[1] == raiz).map_or(0, |i| i + 1) };
    let so_raiz = [raiz];
    let args = palavras.get(inicio..).filter(|a| a.first() == Some(&raiz)).unwrap_or(&so_raiz);
    // O servidor informa (inclinação, giro); aqui tudo é (giro, inclinação).
    let origem = api.commands.origin(cmd).map(|(p, [inclinacao, giro])| (p, [giro, inclinacao]));
    let r = match cmd.player {
        Some(p) => como_jogador(p, args, origem),
        None => executar(world, None, origem, args),
    };
    let (texto, ok) = r.map_or_else(|e| (e, 0), |t| (t, 1));
    if !texto.is_empty() {
        cmd.reply(&texto);
    }
    ok
}

/// Os cliques vêm do cliente e podem ser forjados: passam pelas mesmas checagens dos comandos.
pub fn menu_click(player: Player<'_>, acao: &str) {
    let Some(acao) = acao.strip_prefix("eldravar:") else { return };
    let args: Vec<&str> = acao.split('/').collect();
    if !COMANDOS.iter().any(|c| Some(&c.0) == args.first()) {
        return;
    }
    match como_jogador(player, &args, None) {
        Ok(t) | Err(t) if !t.is_empty() => player.send_message(&t),
        _ => {}
    }
}

fn como_jogador(player: Player<'_>, args: &[&str], origem: Option<([f64; 3], [f32; 2])>) -> Res {
    player.with_entity_context(|world, corpo| agir(world, player, corpo, args, origem)).unwrap_or_else(|| Err("Jogador indisponível.".into()))
}

fn agir(world: World<'_>, player: Player<'_>, corpo: Entity<'_>, args: &[&str], origem: Option<([f64; 3], [f32; 2])>) -> Res {
    let uuid = API.get().and_then(|a| a.mobs.uuid(corpo)).ok_or("Jogador sem identidade.")?;
    let quem = Quem { player, corpo, uuid, id: hex(uuid) };
    conhecer(world, player, &quem.id)?;
    // O juramento é um time do jogo. O primeiro vale para sempre; todo ponto passa por aqui antes.
    if ver(world, |d| d.contas.get(&quem.id).is_some_and(|c| c.reino.is_none()))?
        && let Some(time) = API.get().and_then(|a| a.mobs.team(corpo))
        && let Some(r) = disputa::REINOS.iter().position(|x| x.0 == time)
    {
        mudar(world, |d| {
            d.conta(&quem.id).reino = Some(r);
            Ok(())
        })?;
    }
    let p = player.position();
    let r = executar(world, Some(&quem), origem.or(Some(([p.x, p.y, p.z], [p.yaw, p.pitch]))), args);
    if r.is_ok() && matches!(args, ["livro" | "bencao", _, ..] | ["fala", "rei", ..] | ["missao", "entregar", ..]) {
        marcar(world, &quem.id, &format!("{}-{}", args[0], args[1]))?;
    }
    r
}

/// Guarda um passo da história, uma vez só, mesmo que o capítulo dele ainda não tenha chegado.
fn marcar(world: World<'_>, id: &str, marco: &str) -> Result<(), String> {
    if ver(world, |d| d.contas.get(id).is_some_and(|c| c.marcos.contains(marco)))? {
        return Ok(());
    }
    mudar(world, |d| {
        d.conta(id).marcos.insert(marco.into());
        Ok(())
    })
}

fn historia(world: World<'_>, q: &Quem<'_>, altura: f64, sub: &str, args: &[&str]) -> Res {
    let eu = q.id.as_str();
    let (feitos, marcos, reliquias) = ver(world, |d| d.contas.get(eu).map(|c| (c.capitulo, c.marcos.clone(), c.reliquias.len())).unwrap_or_default())?;
    let voando = || {
        let api = API.get()?;
        api.entities.with_entity(world, q.corpo.vehicle()?, |m| api.mobs.kind(m).is_some_and(|k| k.starts_with("trovaal:")))
    };
    let pronto = CAPITULOS.get(feitos).is_some_and(|c| match c.passo {
        Passo::Marco(m) => marcos.contains(m),
        Passo::Voando(y) => altura >= y && voando() == Some(true),
        Passo::Reliquias(n) => reliquias >= n,
    });
    let botao = |a: &str, b: &str| (a.to_string(), b.to_string());
    match sub {
        "concluir" => {
            let c = CAPITULOS.get(feitos).ok_or("Você já viu tudo o que foi escrito até aqui. Mais capítulos virão.")?;
            if !pronto {
                return Err(format!("Ainda não. {}", c.objetivo));
            }
            let mais = mudar(world, |d| {
                if d.conta(eu).capitulo != feitos {
                    return Err("Esse capítulo já foi concluído.".into());
                }
                d.conta(eu).capitulo += 1;
                d.creditar(eu, c.premio)?;
                Ok(d.pontuar(eu, 3, agora() / (7 * DIA)))
            })?;
            q.player.send_message(&format!("§6{}: concluído.§r Você recebeu {} coroas.{mais}", c.titulo, c.premio));
            mostrar(q, c.titulo, c.fim.into(), &[botao(if feitos + 1 < CAPITULOS.len() { "Próximo capítulo" } else { "Meu diário" }, if feitos + 1 < CAPITULOS.len() { "historia" } else { "historia/diario" })])
        }
        "diario" => {
            let v: Vec<_> = CAPITULOS.iter().take(feitos).enumerate().map(|(i, c)| (format!("{}. {}", i + 1, c.titulo), format!("historia/ler/{}", i + 1))).collect();
            mostrar(q, "Diário", format!("Capítulos vividos: {feitos} de {}.", CAPITULOS.len()), &v)
        }
        "ler" => {
            let n = usize::try_from(numero(args, 2)?).unwrap_or(usize::MAX);
            let c = CAPITULOS.get(n.wrapping_sub(1)).filter(|_| n <= feitos).ok_or("Esse capítulo ainda não foi vivido.")?;
            mostrar(q, c.titulo, format!("{}\n\n{}", c.texto, c.fim), &[botao("Meu diário", "historia/diario")])
        }
        _ => {
            let Some(c) = CAPITULOS.get(feitos) else { return historia(world, q, altura, "diario", args) };
            let mut v = Vec::new();
            if pronto {
                v.push(botao("Concluir capítulo", "historia/concluir"));
            }
            if !c.onde.is_empty() {
                v.push(botao("Viajar até lá", &format!("warp/{}", c.onde)));
            }
            v.push(botao("Meu diário", "historia/diario"));
            mostrar(q, &format!("Capítulo {}: {}", feitos + 1, c.titulo), format!("{}\n\nObjetivo: {}\nPrêmio: {} coroas. Sem pressa: a história espera por você.", c.texto, c.objetivo, c.premio), &v)
        }
    }
}

fn conhecer(world: World<'_>, player: Player<'_>, id: &str) -> Result<(), String> {
    let nome = player.name();
    if ver(world, |d| d.contas.get(id).is_some_and(|c| c.nome == nome))? {
        return Ok(());
    }
    mudar(world, |d| {
        d.conta(id).nome = nome.into();
        Ok(())
    })
}

fn numero(args: &[&str], i: usize) -> Result<u64, String> {
    args.get(i).and_then(|a| a.parse().ok()).filter(|n| (1..=1_000_000_000).contains(n)).ok_or_else(|| "Informe um número maior que zero.".into())
}
fn palavra<'a>(args: &[&'a str], i: usize) -> Result<&'a str, String> {
    args.get(i).copied().ok_or_else(|| "Falta um nome.".into())
}

#[allow(clippy::too_many_lines)]
fn executar(world: World<'_>, quem: Option<&Quem<'_>>, origem: Option<([f64; 3], [f32; 2])>, args: &[&str]) -> Res {
    let dim = world.dimension_id().ok_or("Dimensão desconhecida.")?;
    let raiz = palavra(args, 0)?;
    let sub = args.get(1).copied().unwrap_or("");
    let operador = quem.is_none_or(|q| q.player.permission_level().is_some_and(|n| n >= 2));
    let (pos, olhar) = origem.ok_or("Sem posição.")?;
    #[allow(clippy::cast_possible_truncation)]
    let (bx, bz) = (pos[0].floor() as i32, pos[2].floor() as i32);
    let aqui = chunk(dim, bx, bz);
    let local = Local { dim: dim.into(), pos, olhar };

    match (raiz, sub) {
        ("vip", "dar") | ("terreno", "proteger" | "arena") | ("evento", "iniciar" | "encerrar" | "esconder") | ("disputa", "encerrar") | ("marcarwarp" | "registro" | "ponto" | "torre", _) if !operador => return Err("Só operadores podem usar isto.".into()),
        ("vip", "dar") => {
            let (nome, rank, dias) = (palavra(args, 2)?, palavra(args, 3)?, numero(args, 4)?.min(3650));
            let nivel = RANKS.iter().position(|r| r.nome == rank).ok_or("Ranks: aldeao, escudeiro, cavaleiro, lorde.")?;
            return mudar(world, |d| {
                let id = d.por_nome(nome)?;
                let c = d.conta(&id);
                (c.vip, c.vip_ate) = (nivel, agora() + dias * DIA);
                Ok(format!("{} agora é {rank} por {dias} dias.", c.nome))
            });
        }
        ("evento", "iniciar") => {
            let nome = palavra(args, 2)?;
            let tipo = evento::TIPOS.iter().position(|t| t.chave == nome).ok_or("Tipos: tesouro, caca, corrida.")?;
            comecar_evento(world, tipo, agora() + numero(args, 3)?.min(1440) * 60, None)?;
            return Ok("Evento iniciado.".into());
        }
        ("evento", "encerrar") => return encerrar_evento(world),
        ("disputa", "encerrar") => return virar_disputa(world),
        ("evento", "esconder") => {
            return mudar(world, |d| {
                if d.evento.fim == 0 || d.evento.tipo != evento::TESOURO {
                    return Err("Comece antes um evento de tesouro.".into());
                }
                d.evento.tesouro = [bx, bz];
                Ok("O tesouro agora está aqui.".into())
            });
        }
        ("terreno", "proteger" | "arena") => {
            let raio = i32::try_from(numero(args, 2)?.min(16)).unwrap_or(1) - 1;
            return mudar(world, |d| {
                for dx in -raio..=raio {
                    for dz in -raio..=raio {
                        let k = chunk(dim, bx + dx * 16, bz + dz * 16);
                        if d.terrenos.get(&k).is_some_and(|t| t.dono.is_some()) {
                            return Err("Há terreno de jogador nessa área.".into());
                        }
                        d.terrenos.insert(k, Terreno { pvp: sub == "arena", ..Terreno::default() });
                    }
                }
                Ok(format!("Área do servidor protegida: {} terrenos.", (raio * 2 + 1).pow(2)))
            });
        }
        ("marcarwarp", n) => {
            let n = nome_valido(n)?;
            return mudar(world, |d| {
                d.warps.insert(n.clone(), local);
                Ok(format!("Lugar público {n} marcado."))
            });
        }
        ("ponto", "limpar") => {
            // Só os do reino em volta: os outros reinos têm os seus.
            return mudar(world, |d| {
                d.pontos.retain(|k, _| !ponto_perto(k, dim, bx, bz));
                Ok("Pontos apagados.".into())
            });
        }
        ("ponto", acao) => {
            #[allow(clippy::cast_possible_truncation)]
            let k = format!("{dim}|{bx}|{}|{bz}", pos[1].floor() as i32);
            return mudar(world, |d| {
                d.pontos.insert(k, acao.into());
                Ok(format!("Ponto {acao} marcado."))
            });
        }
        ("torre", s) if s != "nivel" => return aventura::torre::registrar(world, pos, sub, args),
        ("registro", _) => return ler_registro(dim, bx, bz),
        _ => {}
    }

    let q = quem.ok_or("Este comando é só para jogadores.")?;
    let api = API.get().ok_or("Sistema ainda carregando.")?;
    let eu = q.id.as_str();
    match (raiz, sub) {
        ("menu", _) => {
            let (coroas, rank, cla) = ver(world, |d| (d.contas.get(eu).map_or(0, |c| c.coroas), RANKS[d.nivel(eu)].nome, d.cla_de(eu).unwrap_or("nenhum").to_string()))?;
            mostrar(q, "Eldravar", format!("Saldo: {coroas} coroas\nRank: {rank}\nClã: {cla}"), &[("O que fazer agora", "dicas"), ("Ir para o lobby", "lobby"), ("Voltar ao mundo aberto", "mundo"), ("Ir para Pedralva", "spawn"), ("Minha casa", "casa"), ("Marcar casa aqui", "marcarcasa"), ("Lugares públicos", "warp"), ("Mapa do mundo", "mapa"), ("A história", "historia"), ("Habilidades", "habilidades"), ("Missões do dia", "missao"), ("Eventos da semana", "evento"), ("Disputa entre reinos", "disputa"), ("Mercado", "mercado"), ("Kits", "kit"), ("Meu clã", "cla"), ("Este terreno", "terreno"), ("Casa do dragão", "casadragao"), ("Guardar moedas", "depositar"), ("Mais ricos", "ricos")].map(|(a, b)| (a.into(), b.into())))
        }
        ("saldo", _) => ver(world, |d| format!("Você tem {} coroas guardadas.", d.contas.get(eu).map_or(0, |c| c.coroas))),
        ("ricos", _) => ver(world, |d| {
            let mut v: Vec<_> = d.contas.values().map(|c| (c.coroas, &c.nome)).collect();
            v.sort_by(|a, b| b.cmp(a));
            v.iter().take(10).enumerate().map(|(i, (n, nome))| format!("{}. {nome}: {n}", i + 1)).collect::<Vec<_>>().join("\n")
        }),
        ("pagar", nome) => {
            let valor = numero(args, 2)?;
            let (para, texto) = mudar(world, |d| {
                let para = d.por_nome(nome)?;
                if para == eu {
                    return Err("Você não pode pagar a si.".into());
                }
                d.debitar(eu, valor)?;
                d.creditar(&para, valor)?;
                let texto = format!("Você pagou {valor} coroas a {}.", d.nome(&para));
                Ok((para, texto))
            })?;
            avisar(world, &para, &format!("{} enviou {valor} coroas para você.", q.player.name()));
            Ok(texto)
        }
        ("depositar", _) => {
            let quero = if sub.is_empty() { u64::MAX } else { numero(args, 1)? };
            let foto = api.trocas.snapshot(q.corpo).ok_or("Inventário ocupado. Tente de novo.")?;
            let (edicoes, total) = tirar(&foto.slots, MOEDA, quero)?;
            if total == 0 || (quero != u64::MAX && total < quero) {
                return Err(format!("Você só tem {total} moedas no inventário."));
            }
            let slots: Vec<_> = edicoes.iter().map(|(i, novo)| SlotEdit { slot: *i, expected: &foto.slots[*i as usize], replacement: novo }).collect();
            mudar_tirando(world, q.corpo, &slots, |d| {
                d.creditar(eu, total)?;
                Ok(format!("Você guardou {total} coroas. Saldo: {}.", d.conta(eu).coroas))
            })
        }
        ("sacar", _) => {
            let valor = numero(args, 1)?;
            if valor > 64 {
                return Err("Saque até 64 coroas por vez.".into());
            }
            let pilha = item(MOEDA, i32::try_from(valor).map_err(|e| e.to_string())?)?;
            mudar_dando(world, q.corpo, &pilha, |d| {
                d.debitar(eu, valor)?;
                Ok(format!("Você sacou {valor} coroas. Saldo: {}.", d.conta(eu).coroas))
            })
        }
        ("casas", _) => ver(world, |d| {
            let nomes: Vec<_> = d.contas.get(eu).map(|c| c.casas.keys().cloned().collect()).unwrap_or_default();
            format!("Casas ({} de {}): {}", nomes.len(), RANKS[d.nivel(eu)].casas, nomes.join(", "))
        }),
        ("marcarcasa", n) => {
            let n = nome_valido(if n.is_empty() { "casa" } else { n })?;
            mudar(world, |d| {
                let limite = RANKS[d.nivel(eu)].casas;
                let c = d.conta(eu);
                if c.casas.len() >= limite && !c.casas.contains_key(&n) {
                    return Err(format!("Você já tem {limite} casas, o limite do seu rank."));
                }
                c.casas.insert(n.clone(), local);
                Ok(format!("Casa {n} marcada."))
            })
        }
        ("apagarcasa", n) => mudar(world, |d| d.conta(eu).casas.remove(&n.to_lowercase()).map(|_| format!("Casa {n} apagada.")).ok_or_else(|| "Você não tem essa casa.".into())),
        ("casa", n) => {
            let n = if n.is_empty() { "casa".into() } else { n.to_lowercase() };
            let l = ver(world, |d| d.contas.get(eu).and_then(|c| c.casas.get(&n).cloned()))?.ok_or("Você não tem essa casa. Use /marcarcasa.")?;
            viajar(q, pos, l)
        }
        ("warp", "") => {
            let v = ver(world, |d| d.warps.keys().map(|w| (w.clone(), format!("warp/{w}"))).collect::<Vec<_>>())?;
            mostrar(q, "Lugares públicos", "Escolha para onde ir.".into(), &v)
        }
        ("spawn" | "warp", n) => {
            let n = if raiz == "spawn" { "spawn".into() } else { n.to_lowercase() };
            let l = ver(world, |d| d.warps.get(&n).cloned())?.ok_or("Esse lugar ainda não foi marcado.")?;
            viajar(q, pos, l)
        }
        ("kit", "") => {
            let nivel = ver(world, |d| d.nivel(eu))?;
            let v: Vec<_> = KITS.iter().filter(|k| k.nivel <= nivel).map(|k| (k.nome.to_string(), format!("kit/{}", k.nome))).collect();
            mostrar(q, "Kits", "Cada kit pode ser pego uma vez por dia.".into(), &v)
        }
        ("kit", n) => {
            let kit = KITS.iter().find(|k| k.nome == n).ok_or("Esse kit não existe.")?;
            let (primeiro, resto) = kit.itens.split_first().ok_or("Kit vazio.")?;
            let texto = mudar_dando(world, q.corpo, &item(primeiro.0, primeiro.1)?, |d| {
                if d.nivel(eu) < kit.nivel {
                    return Err(format!("O kit {n} pede o rank {}.", RANKS[kit.nivel].nome));
                }
                let livre = d.conta(eu).kits.get(n).copied().unwrap_or(0);
                if livre > agora() {
                    return Err(format!("Espere mais {} minutos por esse kit.", (livre - agora()).div_ceil(60)));
                }
                d.conta(eu).kits.insert(n.into(), agora() + kit.espera);
                Ok(format!("Kit {n} recebido."))
            })?;
            // ponytail: o resto não está na mesma transação; numa queda aqui, faltam itens, nunca sobram.
            for (id, n) in resto {
                mudar_dando(world, q.corpo, &item(id, *n)?, |_| Ok(()))?;
            }
            Ok(texto)
        }
        ("vip", _) => ver(world, |d| {
            let r = &RANKS[d.nivel(eu)];
            let dias = d.contas.get(eu).map_or(0, |c| c.vip_ate.saturating_sub(agora()).div_ceil(DIA));
            format!("Rank {}: {} casas e {} terrenos. Dias restantes: {dias}.", r.nome, r.casas, r.terrenos)
        }),
        ("banco", _) => {
            let n = ver(world, |d| d.contas.get(eu).map_or(0, |c| c.coroas))?;
            mostrar(q, "Banco Real", format!("Saldo: {n} coroas"), &[("Guardar tudo", "depositar"), ("Sacar 1", "sacar/1"), ("Sacar 10", "sacar/10"), ("Sacar 64", "sacar/64")].map(|(a, b)| (a.into(), b.into())))
        }
        ("casadragao", "construir") => construir_estabulo(world, q, dim, pos, olhar[0]),
        ("casadragao", _) => mostrar(q, "Casa do dragão", format!("Um estábulo de 11 por 11 com ninho, cocho e água. No ninho, ovos chocam 5 vezes mais rápido e o dragão descansa e come sozinho.\n\nFique no seu terreno, de frente para um lugar plano e livre. Custa {PRECO_ESTABULO} coroas."), &[("Construir à minha frente".into(), "casadragao/construir".into())]),
        ("evento", "participar") => {
            mudar(world, |d| {
                if d.evento.fim <= agora() {
                    return Err("Nenhum evento agora. Veja a agenda em /evento.".into());
                }
                if !d.evento.inscritos.insert(eu.into()) {
                    return Err("Você já está participando.".into());
                }
                Ok(format!("§6Você entrou: {}.§r {}", d.evento.tipo().nome, d.evento.tipo().regra))
            })
        }
        ("evento", "sair") => {
            tranca(&VOLTAS).remove(eu);
            mudar(world, |d| if d.evento.inscritos.remove(eu) { Ok("Você saiu do evento. O que já marcou continua valendo.".into()) } else { Err("Você não está em um evento.".into()) })
        }
        ("evento", _) => {
            let (corpo, botoes) = ver(world, |d| painel_evento(d, eu))?;
            mostrar(q, "Eventos da semana", corpo, &botoes)
        }
        ("disputa", _) => {
            let corpo = ver(world, |d| painel_disputa(d, eu))?;
            mostrar(q, "Disputa entre reinos", corpo, &[("Missões do dia", "missao"), ("Eventos da semana", "evento"), ("A história", "historia"), ("Menu", "menu")].map(|(a, b)| (a.into(), b.into())))
        }
        ("missao", "entregar") => {
            let n = usize::try_from(numero(args, 2)?).unwrap_or(0) - 1;
            let hoje = agora() / DIA;
            let (id, quero, premio) = *missoes_de(hoje).get(n).and_then(|m| MISSOES.get(*m)).ok_or("Escolha a missão 1, 2 ou 3.")?;
            let quero = quero.unsigned_abs().into();
            let foto = api.trocas.snapshot(q.corpo).ok_or("Inventário ocupado. Tente de novo.")?;
            let (edicoes, total) = tirar(&foto.slots, id, quero)?;
            if total < quero {
                return Err(format!("Faltam {} de {}.", quero - total, nome_item(id)));
            }
            let slots: Vec<_> = edicoes.iter().map(|(i, novo)| SlotEdit { slot: *i, expected: &foto.slots[*i as usize], replacement: novo }).collect();
            mudar_tirando(world, q.corpo, &slots, |d| {
                let c = d.conta(eu);
                if c.missoes.0 != hoje {
                    c.missoes = (hoje, BTreeSet::new());
                }
                if !c.missoes.1.insert(n) {
                    return Err("Você já entregou essa missão hoje.".into());
                }
                d.creditar(eu, premio)?;
                let mais = d.pontuar(eu, 1, hoje / 7);
                Ok(format!("Missão cumprida! Você recebeu {premio} coroas.{mais}"))
            })
        }
        ("missao", _) => {
            let hoje = agora() / DIA;
            let feitas = ver(world, |d| d.contas.get(eu).filter(|c| c.missoes.0 == hoje).map(|c| c.missoes.1.clone()).unwrap_or_default())?;
            let v: Vec<_> = missoes_de(hoje).iter().enumerate().filter(|(i, _)| !feitas.contains(i)).map(|(i, m)| {
                let (id, n, premio) = MISSOES[*m];
                (format!("{n} {}: {premio} coroas", nome_item(id)), format!("missao/entregar/{}", i + 1))
            }).collect();
            mostrar(q, "Quadro de missões", format!("Leve os itens no inventário e escolha a missão. Feitas hoje: {} de 3.", feitas.len()), &v)
        }
        ("poco", _) => {
            let sorte = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.subsec_micros() / 7 % 100);
            let premio = match sorte { 0..55 => 0, 55..80 => 1, 80..94 => 3, _ => 5 };
            mudar(world, |d| {
                d.debitar(eu, 1)?;
                d.creditar(eu, premio)?;
                Ok(if premio == 0 { "A água engole sua coroa em silêncio.".into() } else { format!("A água brilha e devolve {premio} coroas!") })
            })
        }
        ("reliquia", n) => {
            let n: u8 = n.parse().map_err(|_| "Relíquia desconhecida.")?;
            mudar(world, |d| {
                let c = d.conta(eu);
                if !c.reliquias.insert(n) {
                    return Err(format!("Você já tocou esta relíquia. Achadas: {} de {RELIQUIAS}.", c.reliquias.len()));
                }
                let achadas = c.reliquias.len();
                if achadas == RELIQUIAS {
                    d.creditar(eu, 100)?;
                    return Ok("Você achou as oito relíquias de Eldravar e recebeu 100 coroas!".into());
                }
                let mais = d.pontuar(eu, 2, agora() / (7 * DIA));
                Ok(format!("Relíquia encontrada! {achadas} de {RELIQUIAS}.{mais}"))
            })
        }
        ("livro", n) => {
            let (titulo, texto) = n.parse::<usize>().ok().and_then(|n| LIVROS.get(n.wrapping_sub(1))).ok_or("Livro em branco.")?;
            mostrar(q, titulo, (*texto).into(), &[("Menu do reino".into(), "menu".into())])
        }
        ("fala", papel) => {
            let frases = FALAS.iter().find(|f| f.0 == papel).ok_or("Ninguém responde.")?.1;
            let vez = usize::try_from(TIQUE.load(std::sync::atomic::Ordering::Relaxed) / 60).unwrap_or(0);
            Ok(format!("§6{}:§r {}", palavra(args, 2)?, frases[vez % frases.len()]))
        }
        ("refeicao", _) => {
            esperar(world, eu, "refeicao", 300, 0, "Você ainda está cheio")?;
            q.corpo.add_effect("minecraft:saturation", 20, 0, false, false);
            q.corpo.add_effect("minecraft:regeneration", 200, 0, false, true);
            Ok("Você se serve à vontade. Que banquete!".into())
        }
        ("descanso", _) => {
            esperar(world, eu, "descanso", 300, 0, "Você já está descansado")?;
            q.corpo.add_effect("minecraft:regeneration", 400, 1, false, true);
            q.corpo.add_effect("minecraft:haste", 6000, 0, false, true);
            Ok("A água quente leva o cansaço embora.".into())
        }
        ("bencao", reino) => {
            let (efeito, texto) = match reino {
                "norvendal" => ("minecraft:resistance", "O gelo de Norvendal endurece sua pele."),
                "solmar" => ("minecraft:speed", "O vento de Solmar empurra seus pés."),
                "brasmonte" => ("minecraft:strength", "As brasas de Brasmonte aquecem seus braços."),
                _ => return Err("Este altar está em silêncio.".into()),
            };
            esperar(world, eu, &format!("bencao-{reino}"), 1200, 0, "O altar ainda descansa")?;
            q.corpo.add_effect(efeito, 12_000, 0, false, true);
            Ok(format!("{texto} A bênção dura 10 minutos."))
        }
        ("tesouro", lugar) => {
            let premio = if lugar.starts_with("labirinto") { 10 } else { 15 };
            esperar(world, eu, &format!("tesouro-{lugar}"), DIA, premio, "Você já pegou sua parte daqui")?;
            Ok(format!("Você achou {premio} coroas! Elas foram para o seu saldo. Volte amanhã."))
        }
        ("habilidades", _) => arvore::comando(world, q, sub, args.get(2..).unwrap_or_default()),
        ("dicas", _) => trilha::comando(world, q, sub),
        ("mapa", _) => aventura::mapa(world, q),
        ("lobby" | "mundo" | "ir" | "pve" | "pvp" | "duelo" | "dungeon" | "evoluir" | "efeitos" | "roleta" | "jogo" | "torre", _) => aventura::comando(world, q, pos, raiz, sub, args),
        ("guia", _) => aventura::guia(world, q),
        ("historia", _) => historia(world, q, pos[1], sub, args),
        ("cla", _) => cla(world, q, sub, args),
        ("terreno", _) => terreno(world, q, sub, args, &aqui),
        ("mercado", _) => mercado(world, q, api, sub, args),
        _ => Err("Comando desconhecido.".into()),
    }
}

/// Libera uma ação por vez a cada `segundos` e paga o prêmio na mesma gravação.
fn esperar(world: World<'_>, id: &str, chave: &str, segundos: u64, premio: u64, cedo: &str) -> Result<(), String> {
    mudar(world, |d| {
        let livre = d.conta(id).kits.get(chave).copied().unwrap_or(0);
        if livre > agora() {
            return Err(format!("{cedo}. Volte em {} minutos.", (livre - agora()).div_ceil(60)));
        }
        d.conta(id).kits.insert(chave.into(), agora() + segundos);
        d.creditar(id, premio)
    })
}

fn ponto_perto(chave: &str, dim: &str, x: i32, z: i32) -> bool {
    let mut p = chave.split('|');
    let (d, px, pz) = (p.next(), p.next().and_then(|v| v.parse::<i32>().ok()), p.nth(1).and_then(|v| v.parse::<i32>().ok()));
    d == Some(dim) && px.is_some_and(|v| v.abs_diff(x) <= 200) && pz.is_some_and(|v| v.abs_diff(z) <= 200)
}

/// Quem está sentado e o apoio invisível em que está.
struct Assento {
    id: [u8; 16],
    dim: String,
    apoio: i32,
}
static ASSENTOS: Mutex<Vec<Assento>> = Mutex::new(Vec::new());

/// Mão vazia numa escada do servidor vira cadeira.
fn sentar(c: &PreUseRay<'_>, p: Pos) -> Option<()> {
    let api = API.get()?;
    let dim = c.world.dimension_id()?;
    let estado = nome_do_bloco(c.world, p)?;
    if !estado.contains("_stairs[") || !estado.contains("half=bottom") || c.player.vehicle().is_some() {
        return None;
    }
    if nome_do_bloco(c.world, Pos { y: p.y + 1, ..p }).is_none_or(|n| !n.starts_with("minecraft:air")) || !ver(c.world, |d| d.terrenos.get(&chunk(dim, p.x, p.z)).is_some_and(|t| t.dono.is_none())).ok()? {
        return None;
    }
    let id = api.mobs.uuid(c.player)?;
    let position = [f64::from(p.x) + 0.5, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5];
    let apoio = api.apoios.spawn_item(c.world, &item("minecraft:stone_button", 1).ok()?, &ItemDisplay { position, rotation: [0.0, 0.0, 0.0, 1.0], scale: 0.001, context: 0, interpolation: 0 })?;
    if !c.player.start_riding(apoio, true) {
        api.apoios.remove(c.world, apoio);
        return None;
    }
    tranca(&ASSENTOS).push(Assento { id, dim: dim.into(), apoio });
    Some(())
}

/// Clique com qualquer mão num morador do reino que não vende nada.
fn conversar(c: &mut UseMob<'_>) -> UseResult {
    let (Some(corpo), Some(dim)) = (c.player, c.world.dimension_id()) else { return UseResult::Pass };
    let (Some(player), Some(p)) = (corpo.as_player(), c.mob.and_then(|m| m.view()).map(|v| v.position)) else { return UseResult::Pass };
    #[allow(clippy::cast_possible_truncation)]
    let k = format!("{dim}|{}|{}|{}", p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
    let Ok(Some(acao)) = ver(c.world, |d| d.pontos.get(&k).filter(|a| a.starts_with("fala-")).cloned()) else { return UseResult::Pass };
    if c.main_hand && pode_clicar(player.name()) {
        let args: Vec<&str> = acao.split('-').collect();
        match agir(c.world, player, corpo, &args, None) {
            Ok(t) | Err(t) => player.send_message(&t),
        }
    }
    UseResult::Success
}

fn cla(world: World<'_>, q: &Quem<'_>, sub: &str, args: &[&str]) -> Res {
    let eu = q.id.as_str();
    const SEM: &str = "Você não está em um clã.";
    match sub {
        "" => ver(world, |d| {
            d.cla_de(eu).and_then(|n| d.clas.get(n).map(|c| (n, c))).map_or_else(
                || "Você não está em um clã. Use /cla criar <nome>.".to_string(),
                |(n, c)| format!("Clã {n}, nível {}, líder {}, cofre com {} coroas. Meta da semana: {} de {} pontos (missão 1, relíquia 2, capítulo da história 3). Cada nível dá mais {TERRENOS_POR_NIVEL} terrenos por membro. Membros: {}", c.nivel(), d.nome(&c.dono), c.cofre, c.pontos(agora() / (7 * DIA)), c.meta(), c.membros.iter().map(|m| d.nome(m)).collect::<Vec<_>>().join(", ")),
            )
        }),
        "convidar" => {
            let nome = palavra(args, 2)?;
            let (para, cla) = mudar(world, |d| {
                let cla = d.cla_de(eu).ok_or(SEM)?.to_string();
                if d.clas.get(&cla).is_none_or(|c| c.dono != eu) {
                    return Err("Só o líder convida.".into());
                }
                let para = d.por_nome(nome)?;
                if d.cla_de(&para).is_some() {
                    return Err("Essa pessoa já tem clã.".into());
                }
                d.conta(&para).convite = Some(cla.clone());
                Ok((para, cla))
            })?;
            avisar(world, &para, &format!("Convite para o clã {cla}. Use /cla entrar para aceitar."));
            Ok(format!("Convite enviado a {nome}."))
        }
        _ => mudar(world, |d| {
            let meu = d.cla_de(eu).map(String::from);
            match sub {
                "criar" => {
                    let n = nome_valido(palavra(args, 2)?)?;
                    if meu.is_some() {
                        return Err("Saia do seu clã antes.".into());
                    }
                    if d.clas.contains_key(&n) {
                        return Err("Já existe um clã com esse nome.".into());
                    }
                    d.clas.insert(n.clone(), Cla { dono: eu.into(), membros: vec![eu.into()], ..Cla::default() });
                    Ok(format!("Clã {n} fundado."))
                }
                "entrar" => {
                    if meu.is_some() {
                        return Err("Saia do seu clã antes.".into());
                    }
                    let n = d.conta(eu).convite.take().ok_or("Você não tem convite.")?;
                    d.clas.get_mut(&n).ok_or("Esse clã acabou.")?.membros.push(eu.into());
                    Ok(format!("Você entrou no clã {n}."))
                }
                "sair" => {
                    let n = meu.ok_or(SEM)?;
                    let c = d.clas.get_mut(&n).ok_or(SEM)?;
                    if c.dono == eu && c.membros.len() > 1 {
                        return Err("O líder só sai quando for a última pessoa do clã.".into());
                    }
                    c.membros.retain(|m| m != eu);
                    if c.membros.is_empty() {
                        let cofre = c.cofre;
                        d.clas.remove(&n);
                        d.creditar(eu, cofre)?;
                        return Ok(format!("Clã {n} encerrado. O cofre voltou para você: {cofre} coroas."));
                    }
                    Ok(format!("Você saiu do clã {n}."))
                }
                "expulsar" => {
                    let alvo = d.por_nome(palavra(args, 2)?)?;
                    let c = d.clas.get_mut(&meu.ok_or(SEM)?).ok_or(SEM)?;
                    if c.dono != eu || alvo == eu || !c.membros.contains(&alvo) {
                        return Err("Só o líder expulsa, e só quem é membro.".into());
                    }
                    c.membros.retain(|m| *m != alvo);
                    Ok("Membro expulso.".into())
                }
                "depositar" | "sacar" => {
                    let (valor, n) = (numero(args, 2)?, meu.ok_or(SEM)?);
                    if sub == "depositar" {
                        d.debitar(eu, valor)?;
                    }
                    let c = d.clas.get_mut(&n).ok_or(SEM)?;
                    if sub == "depositar" {
                        c.cofre = c.cofre.checked_add(valor).ok_or("Cofre no limite.")?;
                    } else if c.dono == eu {
                        c.cofre = c.cofre.checked_sub(valor).ok_or("O cofre não tem isso tudo.")?;
                    } else {
                        return Err("Só o líder saca do cofre.".into());
                    }
                    let cofre = c.cofre;
                    if sub == "sacar" {
                        d.creditar(eu, valor)?;
                    }
                    Ok(format!("Cofre do clã: {cofre} coroas."))
                }
                _ => Err("Opção de clã desconhecida.".into()),
            }
        }),
    }
}

fn terreno(world: World<'_>, q: &Quem<'_>, sub: &str, args: &[&str], aqui: &str) -> Res {
    let eu = q.id.as_str();
    match sub {
        "" => ver(world, |d| match d.terrenos.get(aqui) {
            None => format!("Terreno livre. /terreno comprar custa {PRECO_TERRENO} coroas do saldo e protege este quadrado de 16 por 16."),
            Some(Terreno { dono: None, pvp, .. }) => format!("Área do servidor. Combate {}.", if *pvp { "liberado" } else { "proibido" }),
            Some(t) => format!("Terreno de {}. Confiança: {}. Clã: {}.", t.dono.as_deref().map_or("", |x| d.nome(x)), t.confiados.iter().map(|c| d.nome(c)).collect::<Vec<_>>().join(", "), if t.cla { "sim" } else { "não" }),
        }),
        "comprar" => mudar(world, |d| {
            if d.terrenos.contains_key(aqui) {
                return Err("Este terreno já tem dono.".into());
            }
            let (tenho, limite) = (d.terrenos.values().filter(|t| t.dono.as_deref() == Some(eu)).count(), d.limite_terrenos(eu));
            if tenho >= limite {
                return Err(format!("Você já tem {limite} terrenos, o seu limite."));
            }
            d.debitar(eu, PRECO_TERRENO)?;
            d.terrenos.insert(aqui.into(), Terreno { dono: Some(eu.into()), ..Terreno::default() });
            Ok(format!("Terreno comprado ({} de {limite}).", tenho + 1))
        }),
        _ => mudar(world, |d| {
            if d.terrenos.get(aqui).is_none_or(|t| t.dono.as_deref() != Some(eu)) {
                return Err("Este terreno não é seu.".into());
            }
            let alvo = if sub == "confiar" { Some(d.por_nome(palavra(args, 2)?)?) } else { None };
            let t = d.terrenos.get_mut(aqui).ok_or("Terreno sumiu.")?;
            match (sub, alvo) {
                ("liberar", _) => {
                    d.terrenos.remove(aqui);
                    d.creditar(eu, PRECO_TERRENO / 2)?;
                    Ok(format!("Terreno liberado. Você recebeu {} coroas de volta.", PRECO_TERRENO / 2))
                }
                ("cla", _) => {
                    t.cla = !t.cla;
                    Ok(format!("Acesso do clã: {}.", if t.cla { "ligado" } else { "desligado" }))
                }
                ("confiar", Some(a)) if t.confiados.contains(&a) => {
                    t.confiados.retain(|c| *c != a);
                    Ok("Confiança removida.".into())
                }
                ("confiar", Some(a)) => {
                    t.confiados.push(a);
                    Ok("Agora essa pessoa pode usar este terreno.".into())
                }
                _ => Err("Opção de terreno desconhecida.".into()),
            }
        }),
    }
}

fn mercado(world: World<'_>, q: &Quem<'_>, api: &Api, sub: &str, args: &[&str]) -> Res {
    let eu = q.id.as_str();
    match sub {
        "" => {
            // ponytail: mostra as 40 mais novas; paginar quando o mercado passar disso.
            let v = ver(world, |d| {
                d.mercado.iter().rev().take(40).filter_map(|o| {
                    let (_, id, n) = ler_item(&o.item)?;
                    let nome = id.split(':').next_back().unwrap_or(&id).replace('_', " ");
                    let acao = if o.dono == eu { "retirar" } else { "comprar" };
                    Some((format!("{n}x {nome}, {} coroas, {}", o.preco, if o.dono == eu { "retirar" } else { d.nome(&o.dono) }), format!("mercado/{acao}/{}", o.id)))
                }).collect::<Vec<_>>()
            })?;
            mostrar(q, "Mercado", "Para vender, segure o item e use /mercado vender <preço>. O pagamento sai do saldo.".into(), &v)
        }
        "vender" => {
            let preco = numero(args, 2)?;
            let foto = api.trocas.snapshot(q.corpo).ok_or("Inventário ocupado. Tente de novo.")?;
            let mao = &foto.slots[usize::from(foto.selected)];
            if mao.is_empty() {
                return Err("Segure o item que quer vender.".into());
            }
            mudar_tirando(world, q.corpo, &[SlotEdit { slot: u32::from(foto.selected), expected: mao, replacement: &[] }], |d| {
                if d.mercado.iter().filter(|o| o.dono == eu).count() >= 10 {
                    return Err("Você já tem 10 ofertas abertas.".into());
                }
                d.proxima += 1;
                d.mercado.push(Oferta { id: d.proxima, dono: eu.into(), preco, item: mao.clone() });
                Ok(format!("Oferta {} aberta por {preco} coroas.", d.proxima))
            })
        }
        "comprar" | "retirar" => {
            let n = numero(args, 2)?;
            const SUMIU: &str = "Essa oferta não existe mais.";
            let o = ver(world, |d| d.mercado.iter().find(|o| o.id == n).cloned())?.ok_or(SUMIU)?;
            if (o.dono == eu) != (sub == "retirar") {
                return Err(if sub == "retirar" { "Essa oferta não é sua." } else { "Essa oferta é sua: use retirar." }.into());
            }
            let texto = mudar_dando(world, q.corpo, &o.item, |d| {
                let i = d.mercado.iter().position(|x| x.id == n).ok_or(SUMIU)?;
                d.mercado.remove(i);
                if sub == "retirar" {
                    return Ok("Oferta retirada.".to_string());
                }
                d.debitar(eu, o.preco)?;
                d.creditar(&o.dono, o.preco)?;
                Ok(format!("Compra feita por {} coroas.", o.preco))
            })?;
            if sub == "comprar" {
                avisar(world, &o.dono, &format!("{} comprou sua oferta por {} coroas.", q.player.name(), o.preco));
            }
            Ok(texto)
        }
        _ => Err("Opção de mercado desconhecida.".into()),
    }
}

fn mostrar(q: &Quem<'_>, titulo: &str, corpo: String, botoes: &[(String, String)]) -> Res {
    if botoes.is_empty() {
        return Ok(format!("{titulo}: nada por aqui ainda. {corpo}"));
    }
    let buttons = botoes.iter().map(|(label, acao)| MenuButton { label: label.clone(), tooltip: String::new(), action: format!("eldravar:{acao}") }).collect();
    q.player.show_menu(&Menu { title: titulo.into(), body: corpo, buttons });
    Ok(String::new())
}

/// ponytail: só alcança quem está na mesma dimensão; os outros veem no saldo ou no /cla.
fn avisar(world: World<'_>, id: &str, texto: &str) {
    let Some(api) = API.get() else { return };
    let mut uuid = [0; 16];
    for (i, b) in uuid.iter_mut().enumerate() {
        *b = id.get(i * 2..i * 2 + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0);
    }
    if let Some(n) = api.mobs.by_uuid(world, &uuid) {
        api.entities.with_entity(world, n, |e| api.mobs.message(e, texto, false));
    }
}

fn viajar(q: &Quem<'_>, de: [f64; 3], para: Local) -> Res {
    let quando = TIQUE.load(std::sync::atomic::Ordering::Relaxed) + ESPERA_VIAGEM;
    let mut v = tranca(&VIAGENS);
    v.retain(|x| x.id != q.uuid);
    v.push(Viagem { id: q.uuid, quando, de, para });
    Ok("Viagem em 3 segundos. Não se mova.".into())
}

/// Voltas em andamento na corrida: próximo anel e quando a volta começou.
static VOLTAS: Mutex<BTreeMap<Id, (usize, u64)>> = Mutex::new(BTreeMap::new());
/// Monstros derrotados que ainda não entraram no placar. Mortes podem acontecer em paralelo.
static ABATES: Mutex<Vec<(Id, u64)>> = Mutex::new(Vec::new());
static CACANDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static AVISADO: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const SUPERFICIE: &str = "minecraft:overworld";

/// ponytail: fazenda de monstros também pontua; limitar por lugar se alguém abusar.
fn abate(m: living_death::Death<'_>) -> Vec<Vec<u8>> {
    if CACANDO.load(std::sync::atomic::Ordering::Relaxed)
        && let (Some(api), Some(autor)) = (API.get(), m.causing.filter(|a| a.type_id().trim_start_matches("minecraft:") == "player"))
        && api.mobs.kind(m.victim).is_none()
        && let (Some(id), n @ 1..) = (api.mobs.uuid(autor), evento::valor(m.victim.type_id()))
    {
        tranca(&ABATES).push((hex(id), n));
    }
    aventura::derrubou(&m);
    aventura::espolio(&m)
}

/// ponytail: só quem está na superfície lê; os outros veem ao entrar ou em /evento.
fn anunciar(world: World<'_>, texto: &str) {
    let Some(api) = API.get() else { return };
    for n in api.entities.players(world) {
        api.entities.with_entity(world, n, |e| {
            api.mobs.message(e, texto, false);
            if let Some(v) = e.view() {
                api.efeitos.play_sound(world, v.position, "minecraft:block.bell.use", moddedmc_api::abi::SOUND_NEUTRAL, 0.6, 1.0);
            }
        });
    }
}

/// Um lugar entre 60 e 220 blocos da capital, fora de terreno com dono ou do reino.
fn esconder(d: &Dados) -> Result<[i32; 2], String> {
    use std::hash::{BuildHasher, Hasher};
    let centro = d.warps.get("spawn").ok_or("A capital ainda não foi marcada.")?.pos;
    for _ in 0..64 {
        let n = std::hash::RandomState::new().build_hasher().finish();
        #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
        let [x, z] = {
            let (a, r) = ((n % 3600) as f64 / 1800.0 * std::f64::consts::PI, 60.0 + (n >> 32) as f64 % 160.0);
            [(centro[0] + r * a.cos()) as i32, (centro[2] + r * a.sin()) as i32]
        };
        if !d.terrenos.contains_key(&chunk(SUPERFICIE, x, z)) {
            return Ok([x, z]);
        }
    }
    Err("Não há lugar livre para o tesouro.".into())
}

fn comecar_evento(world: World<'_>, tipo: usize, fim: u64, agenda: Option<u64>) -> Result<(), String> {
    let nome = mudar(world, |d| {
        if d.evento.fim != 0 {
            return Err("Já há um evento acontecendo.".into());
        }
        if !d.warps.contains_key("spawn") {
            return Err("A capital ainda não foi marcada.".into());
        }
        let tesouro = if tipo == evento::TESOURO { esconder(d)? } else { [0; 2] };
        d.evento = Evento { tipo, fim, agenda: agenda.unwrap_or(d.evento.agenda), tesouro, ultimo: std::mem::take(&mut d.evento.ultimo), ..Evento::default() };
        Ok(d.evento.tipo().nome)
    })?;
    tranca(&VOLTAS).clear();
    tranca(&ABATES).clear();
    anunciar(world, &format!("§6§l{nome} começou!§r Dura {} minutos. Use /evento para participar.", fim.saturating_sub(agora()).div_ceil(60)));
    Ok(())
}

/// Paga os prêmios e fecha o evento na mesma gravação: ninguém recebe duas vezes.
fn encerrar_evento(world: World<'_>) -> Res {
    somar_abates(world)?;
    let (texto, premiados) = mudar(world, |d| {
        if d.evento.fim == 0 {
            return Err("Nenhum evento agora.".into());
        }
        let ev = std::mem::take(&mut d.evento);
        let mut premiados = Vec::new();
        let mut linhas = Vec::new();
        for (lugar, id, valor) in ev.placar() {
            let (coroas, pontos) = evento::premio(lugar);
            // Saldo no limite não pode impedir o prêmio dos outros.
            let pago = d.creditar(id, coroas).is_ok();
            let cla = d.pontuar(id, pontos, agora() / (7 * DIA));
            if lugar < 3 {
                linhas.push(format!("{}º {}, {}", lugar + 1, d.nome(id), ev.marca(valor)));
            }
            premiados.push((id.to_string(), format!("§6Você ficou em {}º lugar e recebeu {} coroas.§r{cla}", lugar + 1, if pago { coroas } else { 0 })));
        }
        let texto = format!("{}: {}", ev.tipo().nome, if linhas.is_empty() { "ninguém pontuou".into() } else { linhas.join("; ") });
        d.evento = Evento { agenda: ev.agenda, ultimo: texto.clone(), ..Evento::default() };
        Ok((texto, premiados))
    })?;
    CACANDO.store(false, std::sync::atomic::Ordering::Relaxed);
    tranca(&VOLTAS).clear();
    anunciar(world, &format!("§6Fim do evento!§r {texto}."));
    for (id, t) in premiados {
        avisar(world, &id, &t);
    }
    Ok(texto)
}

fn somar_abates(world: World<'_>) -> Result<(), String> {
    let novos = std::mem::take(&mut *tranca(&ABATES));
    if novos.is_empty() {
        return Ok(());
    }
    mudar(world, |d| {
        for (id, n) in &novos {
            if d.evento.tipo == evento::CACA && d.evento.fim != 0 && d.evento.inscritos.contains(id) {
                d.evento.anotar(id, *n);
            }
        }
        Ok(())
    })
}

fn painel_evento(d: &Dados, eu: &str) -> (String, Vec<(String, String)>) {
    let (ev, t) = (&d.evento, agora());
    let mut v = Vec::new();
    let mut corpo = if ev.fim > t {
        if !ev.inscritos.contains(eu) {
            v.push(("Participar".into(), "evento/participar".into()));
        } else {
            v.push(("Sair do evento".into(), "evento/sair".into()));
        }
        v.push(("Ir para Pedralva".into(), "spawn".into()));
        let placar: Vec<_> = ev.placar().iter().filter(|p| p.0 < 5 || p.1 == eu).map(|(l, id, p)| format!("{}º {}: {}", l + 1, d.nome(id), ev.marca(*p))).collect();
        format!("§6{}§r, termina em {} minutos.\n{}\n\n{}", ev.tipo().nome, (ev.fim - t).div_ceil(60), ev.tipo().regra, if placar.is_empty() { "Ninguém pontuou ainda.".into() } else { placar.join("\n") })
    } else {
        "Nenhum evento agora.".into()
    };
    if let Some((quando, tipo)) = evento::proxima(t) {
        corpo += &format!("\n\nPróximo: {}, {}.", evento::TIPOS[tipo].nome, evento::quando(quando));
    }
    corpo += "\n\nAgenda (horário de Brasília):";
    for (dia, hora, tipo) in evento::AGENDA {
        corpo += &format!("\n{}, {hora}h: {}", evento::DIAS[usize::try_from(dia).unwrap_or(0)], evento::TIPOS[tipo].nome);
    }
    corpo += "\n\nPrêmios: 60, 40 e 25 coroas para os três primeiros e 10 para quem pontuar. Também conta para a meta do clã.";
    if !ev.ultimo.is_empty() {
        corpo += &format!("\n\nÚltimo resultado: {}.", ev.ultimo);
    }
    if v.is_empty() {
        v.push(("Menu".into(), "menu".into()));
    }
    (corpo, v)
}

fn painel_disputa(d: &Dados, eu: &str) -> String {
    let semana = agora() / (7 * DIA);
    let meu = d.contas.get(eu).and_then(|c| c.reino);
    let mut v: Vec<_> = disputa::REINOS.iter().enumerate().map(|(r, x)| (if d.disputa.semana == semana { d.disputa.total(r) } else { 0 }, r, x)).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    let mut corpo = String::from("Pontos desta semana:");
    for (total, r, (_, nome, cor)) in v {
        corpo += &format!("\n{cor}{nome}§r: {total} (vitórias: {}){}", d.disputa.vitorias[r], if meu == Some(r) { ", o seu" } else { "" });
    }
    corpo += &match meu {
        Some(r) => format!("\n\nVocê fez {} pontos.", if d.disputa.semana == semana { d.disputa.pontos.get(r).and_then(|p| p.get(eu)).copied().unwrap_or(0) } else { 0 }),
        None => "\n\nVocê ainda não jurou a um reino. É para sempre! Escreva:\n/trigger reino set 1 para Norvendal\n/trigger reino set 2 para Solmar\n/trigger reino set 3 para Brasmonte".into(),
    };
    corpo += &format!("\n\nMissão do dia vale 1 ponto, relíquia 2, capítulo da história 3 e evento de 1 a 3. Fecha {}. Quem ajudar o reino vencedor ganha {} coroas.", evento::quando((semana + 1) * 7 * DIA), disputa::PREMIO);
    if !d.disputa.ultimo.is_empty() {
        corpo += &format!("\n\nÚltima vitória: {}.", d.disputa.ultimo);
    }
    corpo
}

/// Encerra a disputa, paga e anuncia.
fn virar_disputa(world: World<'_>) -> Res {
    let Some((texto, premiados)) = mudar(world, |d| Ok(d.fechar_disputa(agora() / (7 * DIA))))? else { return Ok("Ninguém pontuou nesta disputa.".into()) };
    anunciar(world, &format!("§6§lFim da disputa entre reinos!§r Venceu {texto}."));
    for id in premiados {
        avisar(world, &id, &format!("§6Seu reino venceu! Você recebeu {} coroas.", disputa::PREMIO));
    }
    Ok(texto)
}

/// Começa, conduz e encerra os eventos. Roda só na superfície e só com alguém nela.
fn eventos(world: World<'_>, tick: u64) -> Result<(), String> {
    let api = API.get().ok_or("Sistema ainda carregando.")?;
    if tick % 2 != 0 || world.dimension_id() != Some(SUPERFICIE) {
        return Ok(());
    }
    let jogadores = api.entities.players(world);
    if jogadores.is_empty() {
        return Ok(());
    }
    if tick % 100 == 0 && ver(world, |d| d.disputa.semana != agora() / (7 * DIA))? {
        virar_disputa(world)?;
    }
    let (ev, centro) = ver(world, |d| (d.evento.clone(), d.warps.get("spawn").map(|l| l.pos)))?;
    let t = agora();
    CACANDO.store(ev.tipo == evento::CACA && ev.fim > t, std::sync::atomic::Ordering::Relaxed);
    let Some(centro) = centro else { return Ok(()) };
    if ev.fim == 0 {
        if tick % 20 == 0 {
            if let Some((inicio, tipo)) = evento::corrente(t).filter(|s| s.0 > ev.agenda) {
                return comecar_evento(world, tipo, inicio + evento::DURACAO, Some(inicio));
            }
            if let Some((inicio, tipo)) = evento::proxima(t).filter(|s| s.0 - t <= evento::AVISO)
                && AVISADO.swap(inicio, std::sync::atomic::Ordering::Relaxed) != inicio
            {
                anunciar(world, &format!("§6{} começa em {} minutos.§r Veja como funciona em /evento.", evento::TIPOS[tipo].nome, (inicio - t).div_ceil(60)));
            }
        }
        return Ok(());
    }
    if t >= ev.fim {
        return encerrar_evento(world).map(|_| ());
    }
    if ev.tipo == evento::CACA && tick % 20 == 0 {
        somar_abates(world)?;
    }
    if ev.tipo == evento::CORRIDA || (ev.tipo == evento::TESOURO && tick % 10 == 0) {
        for n in jogadores {
            let feito = api.entities.with_entity(world, n, |e| {
                let (id, v) = (hex(api.mobs.uuid(e)?), e.view()?);
                if !ev.inscritos.contains(&id) {
                    return None;
                }
                if ev.tipo == evento::TESOURO { procurar(api, e, v.position, ev.tesouro).then_some((id, 1)) } else { correr(api, world, e, id, v.position, v.yaw, centro, tick) }
            });
            // Fora da conversa com o jogador, para gravar e anunciar sem ele preso.
            if let Some(Some((id, valor))) = feito {
                marcar_evento(world, &id, valor)?;
                if ev.tipo == evento::TESOURO {
                    break; // o tesouro mudou de lugar
                }
            }
        }
    }
    Ok(())
}

fn marcar_evento(world: World<'_>, id: &str, valor: u64) -> Result<(), String> {
    let texto = mudar(world, |d| {
        d.evento.anotar(id, valor);
        if d.evento.tipo == evento::TESOURO {
            d.evento.tesouro = esconder(d)?;
            return Ok(format!("§6{} achou o tesouro!§r Outro já foi escondido.", d.nome(id)));
        }
        Ok(format!("§6{}§r completou uma volta em {}.", d.nome(id), d.evento.marca(valor)))
    })?;
    anunciar(world, &texto);
    Ok(())
}

fn procurar(api: &Api, e: Entity<'_>, p: [f64; 3], tesouro: [i32; 2]) -> bool {
    let longe = (p[0] - f64::from(tesouro[0]) - 0.5).hypot(p[2] - f64::from(tesouro[1]) - 0.5);
    api.mobs.message(e, evento::calor(longe), true);
    longe <= 3.0 && e.vehicle().is_none()
}

/// Leva o corredor ao próximo anel. Devolve o tempo, em centésimos, quando a volta fecha.
#[allow(clippy::too_many_arguments)]
fn correr(api: &Api, world: World<'_>, e: Entity<'_>, id: Id, p: [f64; 3], giro: f32, centro: [f64; 3], tick: u64) -> Option<(Id, u64)> {
    let mut voltas = tranca(&VOLTAS);
    let montado = e.vehicle().and_then(|n| api.entities.with_entity(world, n, |m| api.mobs.kind(m).is_some_and(|k| k.starts_with("trovaal:")))) == Some(true);
    if !montado {
        let caiu = voltas.remove(&id).is_some();
        if caiu || tick % 20 == 0 {
            api.mobs.message(e, if caiu { "§cVocê desmontou: a volta recomeça no primeiro anel" } else { "§6Monte no seu dragão para correr" }, true);
        }
        return None;
    }
    let (proximo, inicio) = voltas.get(&id).copied().unwrap_or((0, tick));
    let mut alvo = evento::anel(centro, proximo);
    #[allow(clippy::cast_possible_truncation)]
    let chao = world.surface_height(alvo[0].floor() as i32, alvo[2].floor() as i32, moddedmc_api::abi::heightmap::MOTION_BLOCKING);
    alvo[1] = alvo[1].max(chao.map_or(alvo[1], |y| f64::from(y) + 12.0)); // montanha no caminho
    let d = [alvo[0] - p[0], alvo[1] - p[1], alvo[2] - p[2]];
    let longe = d.iter().map(|c| c * c).sum::<f64>().sqrt();
    if longe > evento::RAIO_ANEL {
        if tick % 10 == 0 {
            let nome = if proximo == evento::ANEIS { "Chegada".into() } else { format!("Anel {} de {}", proximo + 1, evento::ANEIS) };
            let altura = if d[1] > 8.0 { ", suba" } else if d[1] < -8.0 { ", desça" } else { "" };
            api.mobs.message(e, &format!("§6{nome}§r: {longe:.0} blocos, {}{altura}", evento::seta(p, giro, alvo)), true);
            // Uma trilha à frente aponta o caminho mesmo com o anel fora da vista.
            for k in [10.0, 14.0, 18.0] {
                let f = f64::min(k / longe, 1.0);
                api.efeitos.particles(world, "minecraft:end_rod", [p[0] + d[0] * f, p[1] + 1.0 + d[1] * f, p[2] + d[2] * f], [0.1; 3], 0.0, 2);
            }
            let raio = [alvo[0] - centro[0], alvo[2] - centro[2]].map(|c| c / 90.0);
            for k in 0..20 {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 20.0).sin_cos();
                api.efeitos.particles(world, "minecraft:flame", [alvo[0] + raio[0] * c * 6.0, alvo[1] + s * 6.0, alvo[2] + raio[1] * c * 6.0], [0.05; 3], 0.0, 1);
            }
        }
        return None;
    }
    api.efeitos.play_sound(world, p, "minecraft:block.note_block.bell", moddedmc_api::abi::SOUND_NEUTRAL, 1.0, 1.4);
    // O relógio começa no primeiro anel, e a chegada já abre a volta seguinte.
    voltas.insert(id.clone(), if proximo == evento::ANEIS || proximo == 0 { (1, tick) } else { (proximo + 1, inicio) });
    (proximo == evento::ANEIS).then(|| (id, (tick - inicio) * 5))
}

/// Quantas conferências seguidas cada pessoa passou dentro de um bloco cheio.
static ENTERRADOS: Mutex<BTreeMap<i32, u8>> = Mutex::new(BTreeMap::new());
/// Numa viagem longa, o jogo afunda a pessoa enquanto o terreno não chega, e o motor aceita qualquer posição que ele mande.
/// Quem ficou dentro de um bloco cheio volta para cima dele. Porta, escada e andaime não contam.
fn desenterrar(world: World<'_>) {
    let Some(api) = API.get() else { return };
    let caixas = |p: Pos| world.collision_shape(p).unwrap_or_default();
    for n in api.entities.players(world) {
        let para = api.entities.with_entity(world, n, |e| {
            if e.vehicle().is_some() || api.mobs.game_mode(e) == Some(3) {
                return None;
            }
            let p = e.view()?.position;
            #[allow(clippy::cast_possible_truncation)]
            let [x, y, z] = [p[0], p[1] + 0.2, p[2]].map(|c| c.floor() as i32);
            // Quem afunda de verdade para em cima do bloco de baixo, um inteiro ou mais dentro do chão.
            let cheio = caixas(Pos { x, y, z }).iter().any(|c| c.min[1] <= 0.0 && [0, 2].iter().all(|i| c.min[*i] <= 0.0 && c.max[*i] >= 1.0) && f64::from(y) + f64::from(c.max[1]) > p[1] + 0.2);
            if !cheio {
                return None;
            }
            let h = (y + 1..=y + 40).find(|h| (0..2).all(|i| caixas(Pos { x, y: h + i, z }).is_empty()))?;
            let chao = caixas(Pos { x, y: h - 1, z }).iter().map(|c| f64::from(c.max[1])).fold(0.0, f64::max);
            Some([p[0], f64::from(h - 1) + chao, p[2]])
        }).flatten();
        let mut presos = tranca(&ENTERRADOS);
        let Some(para) = para else { presos.remove(&n); continue };
        let vezes = presos.entry(n).or_insert(0);
        *vezes += 1;
        if *vezes >= 2 {
            presos.remove(&n);
            drop(presos);
            if let Some(dim) = world.dimension_id() {
                api.entities.with_entity(world, n, |e| e.as_player().is_some_and(|p| p.teleport(dim, para[0], para[1], para[2], None)));
            }
        }
    }
}

fn tique(world: World<'_>, tick: u64, _: &[ContentEvent]) {
    TIQUE.store(tick, std::sync::atomic::Ordering::Relaxed);
    if tick % 5 == 0 {
        desenterrar(world);
    }
    arvore::tique(world, tick);
    aventura::tique(world, tick);
    if let Err(e) = eventos(world, tick)
        && tick % 1200 == 0
    {
        moddedmc_api::warn(&e);
    }
    let Some(api) = API.get() else { return };
    let dim = world.dimension_id();
    tranca(&ASSENTOS).retain(|a| {
        if dim != Some(a.dim.as_str()) || api.mobs.by_uuid(world, &a.id).and_then(|n| api.entities.with_entity(world, n, |e| e.vehicle() == Some(a.apoio))) == Some(true) {
            return true;
        }
        api.apoios.remove(world, a.apoio);
        false
    });
    let mut viagens = tranca(&VIAGENS);
    viagens.retain(|v| {
        // Quem saiu do servidor ou não está nesta dimensão perde a viagem um segundo depois do prazo.
        let Some(n) = api.mobs.by_uuid(world, &v.id) else { return tick < v.quando + 20 };
        api.entities
            .with_entity(world, n, |e| {
                let Some(p) = e.view().map(|x| x.position) else { return false };
                if (0..3).any(|i| (p[i] - v.de[i]).abs() > 0.6) {
                    api.mobs.message(e, "Viagem cancelada: você se moveu.", false);
                    return false;
                }
                if tick < v.quando {
                    return true;
                }
                if !api.travel.teleport(e, &v.para.dim, v.para.pos, v.para.olhar[0], v.para.olhar[1], |_| ()) {
                    api.mobs.message(e, "Não consegui levar você até lá.", false);
                } else if crate::zonas::em(v.para.pos).is_some() && v.para.dim == SUPERFICIE {
                    if world.dimension_id() != Some(SUPERFICIE) || crate::zonas::em(v.de).is_none() {
                        let saida = Local { dim: world.dimension_id().unwrap_or(SUPERFICIE).into(), pos: v.de, olhar: [0.0; 2] };
                        let _ = mudar(world, |d| { d.conta(&hex(v.id)).saida = Some(saida); Ok(String::new()) });
                    }
                    api.mobs.message(e, "Para voltar ao mundo aberto, use /mundo.", false);
                }
                false
            })
            .unwrap_or(false)
    });
}

/// Levanta a casa à frente do jogador. Confere tudo antes de cobrar e nunca troca bloco de ninguém.
fn construir_estabulo(world: World<'_>, q: &Quem<'_>, dim: &str, pos: [f64; 3], giro: f32) -> Res {
    use crate::estabulo::{ALTO, FUNDO, LARGO, livre, planta};
    let api = API.get().ok_or("Indisponível.")?;
    let eu = q.id.as_str();
    #[allow(clippy::cast_possible_truncation)]
    let ([x, y, z], quarto) = ([pos[0], pos[1] + 0.2, pos[2]].map(|c| c.floor() as i32), // caminho de terra é um pouco mais baixo que o bloco
        (giro / 90.0).round().rem_euclid(4.0) as i32);
    let (fx, fz) = [(0, 1), (-1, 0), (0, -1), (1, 0)][usize::try_from(quarto).unwrap_or(0) % 4];
    let nome = |(x, z)| match (x, z) { (0, 1) => "south", (-1, 0) => "west", (0, -1) => "north", _ => "east" };
    // Para quem olha para a frente (fx, fz), o lado positivo é a direita: (-fz, fx).
    let mut obra = Vec::new();
    for u in -LARGO..=LARGO {
        for v in 0..=FUNDO {
            for h in 0..=ALTO {
                let d = v + 2;
                let onde = Pos { x: x + fx * d - fz * u, y: y - 1 + h, z: z + fz * d + fx * u };
                let s = -u.signum();
                let bloco = planta(u, v, h).replace("{dentro}", nome((-fz * s, fx * s))).replace("{lado}", if fx == 0 { "x" } else { "z" });
                obra.push((onde, h, api.content.state(&bloco).ok_or("A casa de dragão não está disponível agora.")?));
            }
        }
    }
    let chunks: BTreeSet<String> = obra.iter().map(|(o, ..)| chunk(dim, o.x, o.z)).collect();
    if !ver(world, |d| chunks.iter().all(|k| d.terrenos.get(k).is_some_and(|t| t.dono.is_some()) && d.pode(k, eu, true)))? {
        return Err("A casa inteira precisa caber em terreno seu. Ela tem 11 por 11 e começa 2 blocos à sua frente. Use /terreno comprar em cada quadrado.".into());
    }
    let lugares: Vec<Pos> = obra.iter().map(|o| o.0).collect();
    let mut antes = vec![0; lugares.len()];
    if !world.read(&lugares, &mut antes) {
        return Err("Chegue mais perto do lugar.".into());
    }
    let mut nomes: HashMap<u32, String> = HashMap::new();
    for ((onde, h, _), s) in obra.iter().zip(&antes) {
        let b = nomes.entry(*s).or_insert_with(|| api.content.describe_state(*s).unwrap_or_default());
        let serve = if *h == 0 { !b.is_empty() && !b.contains("bedrock") && !usavel(world, *onde) } else { livre(b) };
        if !serve {
            return Err(format!("O lugar precisa estar plano e livre. Tem {} em {} {} {}.", b.split('[').next().unwrap_or("algo").trim_start_matches("minecraft:"), onde.x, onde.y, onde.z));
        }
    }
    mudar(world, |d| d.debitar(eu, PRECO_ESTABULO))?;
    let trocas: Vec<BlockUpdate> = obra.iter().map(|(position, _, state)| BlockUpdate { position: *position, state: *state, flags: UPDATE_CLIENTS | UPDATE_KNOWN_SHAPE }).collect();
    if world.write(&trocas) == 0 {
        mudar(world, |d| d.creditar(eu, PRECO_ESTABULO))?;
        return Err("Não consegui construir aqui. Suas coroas voltaram.".into());
    }
    Ok(format!("Casa pronta por {PRECO_ESTABULO} coroas! Ponha a comida do dragão nos barris e o ovo em cima do ninho. Clique no ninho para ver como todos estão."))
}

/// As ilhas do céu (lobby, jogos, duelo, PVP, caça) não mudam nem para operador no criativo: só por comando, como `/setblock`.
fn ilha(world: World<'_>, p: [f64; 3]) -> bool {
    world.dimension_id() == Some(SUPERFICIE) && (crate::zonas::em(p).is_some() || aventura::torre::em(p))
}
fn permitido(world: World<'_>, quem: Entity<'_>, x: i32, z: i32, mexer: bool) -> bool {
    let (Some(api), Some(dim)) = (API.get(), world.dimension_id()) else { return false };
    let Some(id) = api.mobs.uuid(quem) else { return false };
    ver(world, |d| d.pode(&chunk(dim, x, z), &hex(id), mexer)).unwrap_or(false)
}
fn criativo_operador(e: Entity<'_>) -> bool {
    API.get().and_then(|a| a.mobs.game_mode(e)) == Some(1) && e.as_player().and_then(|p| p.permission_level()).is_some_and(|n| n >= 2)
}
fn negar(e: Entity<'_>) {
    if let Some(p) = e.as_player() {
        p.action_bar("Este terreno é protegido.");
    }
}

fn bloco(c: &PlayerBlockPermission<'_>, operador: bool) -> bool {
    if ilha(c.world, [c.position.x, c.position.y, c.position.z].map(f64::from)) || !operador && !permitido(c.world, c.player, c.position.x, c.position.z, true) {
        negar(c.player);
        return false;
    }
    anotar(c);
    true
}

fn usar(c: &PreUseRay<'_>) -> bool {
    if API.get().is_some_and(|api| arvore::magia(api, c)) {
        return true;
    }
    if c.main_hand && c.block.is_some_and(|(p, _)| aventura::clicar(c, p)) {
        return true;
    }
    if let (Some((p, _)), Some(dim), Some(player)) = (c.block, c.world.dimension_id(), c.player.as_player()) {
        let k = format!("{dim}|{}|{}|{}", p.x, p.y, p.z);
        if let Ok(Some(acao)) = ver(c.world, |d| d.pontos.get(&k).cloned()) {
            // Segurar o botão repete o clique a cada 4 tiques: vale um por segundo.
            if c.main_hand && pode_clicar(player.name()) {
                let args: Vec<&str> = acao.split('-').collect();
                match agir(c.world, player, c.player, &args, None) {
                    Ok(t) | Err(t) if !t.is_empty() => player.send_message(&t),
                    _ => {}
                }
            }
            return true;
        }
    }
    if let Some((p, _)) = c.block
        && c.main_hand
        && !c.sneaking
        && ler_item(c.stack_nbt).is_none()
        && sentar(c, p).is_some()
    {
        return true;
    }
    if criativo_operador(c.player) && !ilha(c.world, c.eye) {
        return false;
    }
    let id = ler_item(c.stack_nbt).map(|i| i.1).unwrap_or_default();
    // Balde e fogo agem num bloco que o clique não informa: vale todo o caminho do olhar.
    #[allow(clippy::cast_possible_truncation)]
    let nega = if id.ends_with("bucket") || id == "minecraft:flint_and_steel" || id == "minecraft:fire_charge" {
        (0..=20).any(|i| {
            let t = f64::from(i) / 20.0;
            let p: [f64; 3] = std::array::from_fn(|k| c.eye[k] + (c.end[k] - c.eye[k]) * t);
            ilha(c.world, p) || !permitido(c.world, c.player, p[0].floor() as i32, p[2].floor() as i32, true)
        })
    } else {
        c.block.is_some_and(|(p, _)| usavel(c.world, p) && !permitido(c.world, c.player, p.x, p.z, false))
    };
    if nega {
        negar(c.player);
    }
    nega
}

fn pode_clicar(nome: &str) -> bool {
    static ULTIMO: LazyLock<Mutex<HashMap<String, u64>>> = LazyLock::new(Mutex::default);
    let agora = TIQUE.load(std::sync::atomic::Ordering::Relaxed);
    let mut m = tranca(&ULTIMO);
    m.retain(|_, t| agora.wrapping_sub(*t) < 20);
    m.len() < 10_000 && m.insert(nome.into(), agora).is_none()
}

fn nome_do_bloco(world: World<'_>, pos: Pos) -> Option<String> {
    let mut estado = [0];
    world.read(&[pos], &mut estado).then(|| API.get()?.content.describe_state(estado[0])).flatten()
}
fn usavel(world: World<'_>, pos: Pos) -> bool {
    if API.get().is_some_and(|a| a.containers.at(world, pos, NO_FACE).is_some()) {
        return true;
    }
    let Some(d) = nome_do_bloco(world, pos) else { return true };
    let id = d.split('[').next().unwrap_or(&d);
    ["door", "gate", "button", "lever", "repeater", "comparator", "anvil", "chest", "barrel", "shulker_box", "furnace", "smoker", "hopper", "dispenser", "dropper", "brewing_stand", "crafter", "bookshelf", "pot", "shelf", "lectern", "jukebox", "beacon"].iter().any(|f| id.ends_with(f))
}

fn explosao(c: &mut ExplosionBlocks<'_>) {
    let Some(dim) = c.world.dimension_id() else { return };
    let world = c.world;
    let Ok(cache) = abrir(world) else {
        c.retain(|_| false);
        return;
    };
    c.retain(|p| cache.as_ref().is_some_and(|(_, d)| !d.terrenos.contains_key(&chunk(dim, p.x, p.z))));
}

/// Vale para qualquer dano de jogador em jogador: arma, flecha e ataque de dragão. Verdadeiro impede.
fn poupar(world: World<'_>, vitima: Player<'_>, golpe: DamageSource<'_>) -> bool {
    let eu = API.get().and_then(|api| vitima.with_entity_context(|_, v| api.mobs.uuid(v)).flatten()).map(hex);
    if eu.is_some_and(|eu| esquiva::escapa(&eu, golpe.damage_type)) {
        return true;
    }
    if let Some(impede) = aventura::golpe(world, vitima, &golpe) {
        return impede;
    }
    let Some(autor) = golpe.causing.filter(|a| a.as_player().is_some_and(|p| p.name() != vitima.name())) else { return false };
    let p = vitima.position();
    let livre = (|| {
        let api = API.get()?;
        let a = hex(api.mobs.uuid(autor)?);
        let b = hex(vitima.with_entity_context(|_, v| api.mobs.uuid(v)).flatten()?);
        #[allow(clippy::cast_possible_truncation)]
        let k = chunk(world.dimension_id()?, p.x.floor() as i32, p.z.floor() as i32);
        ver(world, |d| d.terrenos.get(&k).is_none_or(|t| t.dono.is_some() || t.pvp) && !d.mesmo_cla(&a, &b)).ok()
    })();
    livre != Some(true)
}

/// Uma linha por bloco posto ou quebrado, gravada fora do tique.
static FILA: LazyLock<mpsc::Sender<String>> = LazyLock::new(|| {
    let (tx, rx) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        for linha in rx {
            // ponytail: arquivo único; dividir por mês quando crescer demais.
            if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(REGISTRO) {
                let _ = f.write_all(linha.as_bytes());
            }
        }
    });
    tx
});
fn anotar(c: &PlayerBlockPermission<'_>) {
    let nome = c.player.as_player().map_or("?", |p| p.name());
    let acao = if c.action == PlayerBlockAction::Place { "pos" } else { "quebrou" };
    let bloco = API.get().and_then(|a| a.content.describe_state(c.state)).unwrap_or_default();
    let _ = FILA.send(format!("{}\t{nome}\t{acao}\t{}\t{}\t{}\t{}\t{bloco}\n", agora(), c.world.dimension_id().unwrap_or("?"), c.position.x, c.position.y, c.position.z));
}
fn ler_registro(dim: &str, x: i32, z: i32) -> Res {
    let f = std::fs::File::open(REGISTRO).map_err(|_| "Nenhuma mudança registrada ainda.")?;
    let perto = |v: &str, c: i32| v.parse::<i32>().is_ok_and(|n| (n - c).abs() <= 5);
    let mut achados = std::collections::VecDeque::new();
    for linha in BufReader::new(f).lines().map_while(Result::ok) {
        let c: Vec<_> = linha.split('\t').collect();
        if c.len() == 8 && c[3] == dim && perto(c[4], x) && perto(c[6], z) {
            let min = agora().saturating_sub(c[0].parse().unwrap_or(0)) / 60;
            achados.push_back(format!("há {min} min, {} {} {} em {} {} {}", c[1], c[2], c[7].split('[').next().unwrap_or(""), c[4], c[5], c[6]));
            if achados.len() > 10 {
                achados.pop_front();
            }
        }
    }
    if achados.is_empty() { Err("Nada registrado a 5 blocos daqui.".into()) } else { Ok(Vec::from(achados).join("\n")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dinheiro_nao_nasce_nem_some() {
        let mut d = Dados::default();
        d.creditar("a", 50).unwrap();
        assert!(d.debitar("a", 51).is_err());
        assert_eq!(d.conta("a").coroas, 50);
        d.creditar("b", u64::MAX).unwrap();
        assert!(d.creditar("b", 1).is_err());
        let slots = vec![item(MOEDA, 10).unwrap(), Vec::new(), item("minecraft:dirt", 5).unwrap(), item(MOEDA, 7).unwrap()];
        let (e, total) = tirar(&slots, MOEDA, 12).unwrap();
        assert_eq!(total, 12);
        assert!(e[0].1.is_empty());
        assert_eq!(ler_item(&e[1].1).unwrap().2, 5);
        assert_eq!(tirar(&slots, MOEDA, u64::MAX).unwrap().1, 17);
    }

    #[test]
    fn terreno_respeita_dono_confianca_e_cla() {
        let mut d = Dados::default();
        let k = chunk("o", -1, 15);
        assert_eq!(k, "o|-1|0");
        assert!(d.pode(&k, "b", true));
        d.terrenos.insert(k.clone(), Terreno { dono: Some("a".into()), ..Terreno::default() });
        assert!(d.pode(&k, "a", true) && !d.pode(&k, "b", false));
        d.clas.insert("x".into(), Cla { dono: "a".into(), membros: vec!["a".into(), "b".into()], ..Cla::default() });
        assert!(!d.pode(&k, "b", true));
        d.terrenos.get_mut(&k).unwrap().cla = true;
        assert!(d.pode(&k, "b", true) && !d.pode(&k, "c", true));
        d.terrenos.insert(k.clone(), Terreno::default());
        assert!(!d.pode(&k, "a", true) && d.pode(&k, "a", false));
    }

    #[test]
    fn missoes_do_dia_sao_diferentes() {
        for dia in 0..100 {
            let [a, b, c] = missoes_de(dia);
            assert!(a != b && b != c && a != c);
        }
    }

    #[test]
    fn limpar_um_reino_poupa_os_outros() {
        assert!(ponto_perto("o|-10|66|190", "o", 0, 0) && ponto_perto("o|1000|-3|-900", "o", 1100, -800));
        assert!(!ponto_perto("o|-10|66|201", "o", 0, 0) && !ponto_perto("n|0|0|0", "o", 0, 0) && !ponto_perto("lixo", "o", 0, 0));
        assert!(FALAS.iter().all(|f| !f.1.is_empty()));
    }

    #[test]
    fn meta_do_cla_paga_uma_vez_por_semana() {
        let mut d = Dados::default();
        assert_eq!(d.pontuar("a", 5, 1), "");
        // Com reino jurado, o ponto vai para a disputa mesmo sem clã, e a semana nova paga a anterior.
        d.conta("j").reino = Some(1);
        assert_eq!(d.pontuar("j", 2, 1), " §6Solmar§r: 2 na disputa.");
        assert_eq!(d.pontuar("j", 1, 2), " §6Solmar§r: 1 na disputa.");
        assert_eq!((d.conta("j").coroas, d.disputa.vitorias), (disputa::PREMIO, [0, 1, 0]));
        d.clas.insert("x".into(), Cla { dono: "a".into(), membros: vec!["a".into()], ..Cla::default() });
        let base = d.limite_terrenos("a");
        d.pontuar("a", 14, 1);
        assert_eq!((d.clas["x"].cofre, d.clas["x"].nivel()), (0, 1));
        d.pontuar("a", 1, 1);
        d.pontuar("a", 50, 1);
        assert_eq!((d.clas["x"].cofre, d.clas["x"].nivel()), (60, 2));
        assert_eq!(d.limite_terrenos("a"), base + TERRENOS_POR_NIVEL);
        d.pontuar("a", 3, 2);
        assert_eq!((d.clas["x"].pontos(2), d.clas["x"].pontos(3), d.clas["x"].cofre), (3, 0, 60));
        // Conta salva antes da história continua abrindo.
        let antiga: Conta = serde_json::from_str(r#"{"nome":"a","coroas":5}"#).unwrap();
        assert_eq!((antiga.capitulo, antiga.coroas), (0, 5));
    }

    #[test]
    fn vip_vence() {
        let mut d = Dados::default();
        d.conta("a").vip = 3;
        assert_eq!(d.nivel("a"), 0);
        d.conta("a").vip_ate = agora() + 60;
        assert_eq!(d.nivel("a"), 3);
    }
}
