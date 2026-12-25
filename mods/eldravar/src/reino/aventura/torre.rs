//! O jogo das torres: selos, chefes, armadilhas, baús, cartas e a volta de quem cai. Os números ficam em `crate::torres`.
//! O estado de cada andar vive só enquanto há gente nele; o que é da pessoa (andar alcançado, baús do dia, queda) vai para a conta.
use super::*;
use crate::torres::{self, ANDARES, Achado, BASE, CARTAS, Golpe, Lenda, Mao, PAREDE, PLANTAS, Planta, RAIO, RARIDADE, Regra, TEMAS, Tema};

/// Uma torre no mundo: tema e o bloco do marco.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub(in crate::reino) struct Torre {
    tema: usize,
    centro: [i32; 3],
}
impl Torre {
    fn chave(&self) -> String {
        format!("{}|{}", self.centro[0], self.centro[2])
    }
    fn tema(&self) -> &'static Tema {
        &TEMAS[self.tema.min(3)]
    }
    fn piso(&self, n: usize) -> i32 {
        self.centro[1] + BASE + torres::ALTURA * (i32::try_from(n).unwrap_or(1) - 1)
    }
    fn bloco(&self, n: usize, [x, z]: [i32; 2], h: i32) -> Pos {
        Pos { x: self.centro[0] + x, y: self.piso(n) + h, z: self.centro[2] + z }
    }
    fn ponto(&self, n: usize, a: [i32; 2], h: f64) -> [f64; 3] {
        let p = self.bloco(n, a, 0);
        [f64::from(p.x) + 0.5, f64::from(p.y) + h, f64::from(p.z) + 0.5]
    }
    fn porta(&self) -> Local {
        local(self.ponto(1, [0, 81], 1.0), 180.0)
    }
    #[allow(clippy::cast_possible_truncation)]
    fn entrada(&self, n: usize) -> Local {
        let [x, z] = PLANTAS[n - 1].entrada;
        local(self.ponto(n, [x, z], 1.0), f64::from(x).atan2(f64::from(-z)).to_degrees() as f32)
    }
    /// Longe do centro e, se estiver dentro das paredes, em que andar. Zero é a ilha em volta.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn dentro(&self, p: [f64; 3]) -> Option<(usize, f64)> {
        let (d, h) = ((p[0] - f64::from(self.centro[0]) - 0.5).hypot(p[2] - f64::from(self.centro[2]) - 0.5), p[1] - f64::from(self.piso(1)));
        if d > RAIO || !(-24.0..250.0).contains(&h) {
            return None;
        }
        let n = (h / f64::from(torres::ALTURA)).floor() as i64 + 1;
        Some((if d <= PAREDE && h >= 0.0 && n <= ANDARES as i64 { n as usize } else { 0 }, d))
    }
}

struct Pessoa {
    id: Id,
    corpo: i32,
    p: [f64; 3],
    /// Em relação ao centro da torre.
    aqui: [f64; 2],
    criativo: bool,
}
#[derive(Default)]
struct Sala {
    vaga: u8,
    vivos: Vec<i32>,
    quando: u64,
    limpa: bool,
}
struct Andar {
    torre: Torre,
    n: usize,
    salas: Vec<Sala>,
    soltos: Vec<i32>,
    chefe: Option<Chefe>,
    aberto: bool,
    venceu: bool,
    segredos: [bool; 2],
    visto: u64,
}
struct Chefe {
    id: i32,
    nome: &'static str,
    rei: bool,
    dano: f32,
    fase: u8,
    proximo: u64,
    vez: usize,
    /// O ataque em andamento e quando começou.
    uso: Option<(Golpe, u64)>,
    alvo: [f64; 3],
    feridos: BTreeSet<Id>,
    capangas: Vec<i32>,
    sozinho: u64,
    p: [f64; 3],
    giro: f64,
    tela: i32,
    clipe: Option<(&'static str, u64)>,
    mostrado: Option<&'static str>,
}
enum Forma {
    Circulo,
    /// Direção e comprimento.
    Faixa([f64; 2], f64),
    /// Quanto cresce por tique.
    Anel(f64),
    Bala([f64; 3]),
}
/// Um perigo avisado no chão antes de valer. Quem sair a tempo não leva nada.
struct Risco {
    dim_y: i32,
    inicio: u64,
    fim: u64,
    forma: Forma,
    centro: [f64; 3],
    raio: f64,
    dano: f32,
    /// No começo, o círculo vai para debaixo desta pessoa.
    segue: Option<Id>,
    efeito: Option<(&'static str, i32, u8)>,
    autor: i32,
    particula: &'static str,
    feridos: BTreeSet<Id>,
}
/// As cartas de quem está subindo. Vivem só na memória: valem para esta subida.
struct Mochila {
    torre: Torre,
    mao: Mao,
    ofertas: Vec<[u8; 3]>,
    fora: u64,
}

static TORRES: Mutex<Vec<Torre>> = Mutex::new(Vec::new());
static ANDARES_VIVOS: Mutex<Vec<Andar>> = Mutex::new(Vec::new());
static RISCOS: Mutex<Vec<Risco>> = Mutex::new(Vec::new());
static MOCHILAS: Mutex<BTreeMap<Id, Mochila>> = Mutex::new(BTreeMap::new());
static CAIDOS: Mutex<Vec<(Id, Torre, usize)>> = Mutex::new(Vec::new());
static CHEFES: Mutex<BTreeSet<i32>> = Mutex::new(BTreeSet::new());
static EXPLODEM: Mutex<Vec<([f64; 3], i32, f32)>> = Mutex::new(Vec::new());
/// Números dos botões na janela da loja: cartas daqui para cima.
pub(in crate::reino) const BOTAO: u64 = 5000;

fn onde(p: [f64; 3]) -> Option<(Torre, usize, f64)> {
    tranca(&TORRES).iter().find_map(|t| t.dentro(p).map(|(n, d)| (*t, n, d)))
}
/// Nada da torre nem da ilha dela muda por mão de ninguém.
pub(in crate::reino) fn em(p: [f64; 3]) -> bool {
    onde(p).is_some()
}
fn vivo(api: &Api, world: World<'_>, n: i32) -> bool {
    api.entities.with_entity(world, n, |e| api.mobs.health(e).is_some_and(|h| h.0 > 0.0)) == Some(true)
}
fn sorteia<T>(v: &[T]) -> &T {
    &v[usize::try_from(sorte(v.len() as u64)).unwrap_or(0)]
}
fn plana(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}
fn rumo(de: [f64; 3], para: [f64; 3]) -> [f64; 2] {
    let d = plana(de, para).max(0.01);
    [(para[0] - de[0]) / d, (para[2] - de[2]) / d]
}
fn botao(a: impl Into<String>, b: impl Into<String>) -> (String, String) {
    (a.into(), b.into())
}

/// Nasce e devolve quem nasceu: o ovo não conta o número, então procura o que não estava ali.
fn criar(api: &Api, world: World<'_>, p: Pos, m: torres::Monstro, tamanho: f64, mais: Vec<(&'static str, Value)>) -> Option<i32> {
    let c = [f64::from(p.x) + 0.5, f64::from(p.y) + 0.5, f64::from(p.z) + 0.5];
    let perto = || api.entities.entities_in(world, c.map(|k| k - 3.0), c.map(|k| k + 3.0), -1);
    let antes = perto();
    if !nascer_com(world, p, m, tamanho, mais) {
        return None;
    }
    perto().into_iter().find(|n| !antes.contains(n) && api.entities.with_entity(world, *n, |e| e.type_id().ends_with(m.0)) == Some(true))
}
fn sumir(api: &Api, world: World<'_>, quem: impl IntoIterator<Item = i32>) {
    for n in quem {
        api.entities.with_entity(world, n, |e| e.discard());
    }
}

impl Andar {
    fn planta(&self) -> &'static Planta {
        &PLANTAS[self.n - 1]
    }
    /// Fecha tudo e espalha os monstros do labirinto. Sobras de antes de uma queda do servidor saem primeiro.
    fn novo(api: &Api, world: World<'_>, torre: Torre, n: usize, gente: usize, tick: u64) -> Self {
        let mut a = Self { torre, n, salas: Vec::new(), soltos: Vec::new(), chefe: None, aberto: false, venceu: false, segredos: [false; 2], visto: tick };
        let (p, c) = (a.planta(), torre.ponto(n, [0, 0], 0.0));
        a.salas.resize_with(p.salas.len(), Sala::default);
        let sobras: Vec<i32> = api.entities.entities_in(world, [c[0] - 58.0, c[1] + 0.5, c[2] - 58.0], [c[0] + 58.0, c[1] + 10.5, c[2] + 58.0], -1).into_iter()
            .filter(|n| api.entities.with_entity(world, *n, |e| evento::valor(e.type_id()) > 0 && api.mobs.kind(e).is_none()) == Some(true)).collect();
        sumir(api, world, sobras);
        a.fechar(world);
        let longe: Vec<_> = p.corredor.iter().filter(|c| f64::from(c[0] - p.entrada[0]).hypot(f64::from(c[1] - p.entrada[1])) > 16.0).collect();
        for _ in 0..(6 + n / 2 + 2 * gente.saturating_sub(1)).min(18) {
            a.soltos.extend(a.monstro(api, world, **sorteia(&longe)));
        }
        a
    }
    fn fechar(&self, world: World<'_>) {
        const BARRA: &str = "minecraft:iron_bars[east=true,north=true,south=true,west=true]";
        let (p, t) = (self.planta(), self.torre);
        por(world, p.portas.iter().flat_map(|c| (1..=5).map(move |h| (t.bloco(self.n, *c, h), BARRA))));
        por(world, p.grade.iter().flat_map(|c| (1..=4).map(move |h| (t.bloco(self.n, *c, h), BARRA))));
        por(world, p.salas.iter().map(|s| (t.bloco(self.n, [s[0], s[1]], 2), t.tema().selo)));
        por(world, p.segredos.iter().flat_map(|s| s.parede.iter()).flat_map(|c| (1..=7).map(move |h| (t.bloco(self.n, *c, h), t.tema().falsa))));
    }
    fn abrir(&self, world: World<'_>, onde: &[[i32; 2]], alto: i32) {
        por(world, onde.iter().flat_map(|c| (1..=alto).map(move |h| (self.torre.bloco(self.n, *c, h), "minecraft:air"))));
    }
    fn monstro(&self, api: &Api, world: World<'_>, onde: [i32; 2]) -> Option<i32> {
        // Cada faixa de andares libera mais um tipo.
        let tipos = &self.torre.tema().monstros[..(2 + (self.n - 1) / 4).min(5)];
        let (m, elite) = (*sorteia(tipos), torres::regra(self.n) == Regra::Elite || sorte(100) < self.n as u64);
        let (vida, ataque) = torres::forca(m, self.n, elite);
        criar(api, world, self.torre.bloco(self.n, onde, 1), (m.0, m.1, vida, ataque), if elite { 1.25 } else { 1.0 }, vec![("PersistenceRequired", Value::Byte(1))])
    }
    fn avisar(&self, api: &Api, world: World<'_>, gente: &[Pessoa], texto: &str, som_: &str) {
        for g in gente {
            api.entities.with_entity(world, g.corpo, |e| api.mobs.message(e, texto, false));
            som(world, g.p, som_, 1.0);
        }
    }

    fn conduzir(&mut self, api: &Api, world: World<'_>, tick: u64, gente: &[Pessoa]) {
        let (p, t) = (self.planta(), self.torre);
        if tick % 20 == 0 {
            self.prender(api, world);
            self.perigos(world, tick, gente);
        }
        self.armadilhas(api, world, tick, gente);
        let (vagas, quantos) = torres::vagas(self.n, gente.len());
        for i in 0..self.salas.len() {
            if self.salas[i].limpa || tick % 10 != 0 {
                continue;
            }
            let [x, z, meia] = p.salas[i];
            let la = gente.iter().any(|g| (g.aqui[0] - f64::from(x)).abs() <= f64::from(meia) && (g.aqui[1] - f64::from(z)).abs() <= f64::from(meia));
            self.salas[i].vivos.retain(|n| vivo(api, world, *n));
            if !self.salas[i].vivos.is_empty() || tick < self.salas[i].quando || (self.salas[i].vaga == 0 && !la) {
                continue;
            }
            if self.salas[i].vaga < vagas {
                let mut nascidos = Vec::new();
                for k in 0..quantos {
                    // Em roda, para ninguém nascer em cima do altar.
                    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
                    let (a, r) = (k as f64 * std::f64::consts::TAU / quantos as f64, f64::from(meia) - 2.0 - (k % 2) as f64 * 2.0);
                    #[allow(clippy::cast_possible_truncation)]
                    nascidos.extend(self.monstro(api, world, [x + (a.cos() * r).round() as i32, z + (a.sin() * r).round() as i32]));
                }
                let s = &mut self.salas[i];
                (s.vaga, s.vivos, s.quando) = (s.vaga + 1, nascidos, tick + 40);
                let vaga = s.vaga;
                self.avisar(api, world, gente, &format!("§eSelo {} de {}: onda {vaga} de {vagas}!", i + 1, self.salas.len()), "minecraft:entity.evoker.prepare_summon");
                continue;
            }
            self.salas[i].limpa = true;
            por(world, [(t.bloco(self.n, [x, z], 2), "minecraft:air")]);
            api.efeitos.particles(world, t.tema().particula, t.ponto(self.n, [x, z], 2.5), [0.6; 3], 0.15, 60);
            let falta = self.salas.iter().filter(|s| !s.limpa).count();
            if falta > 0 {
                self.avisar(api, world, gente, &format!("§aSelo quebrado! Faltam {falta}."), "minecraft:block.respawn_anchor.deplete");
            } else {
                self.aberto = true;
                self.abrir(world, &p.portas, 5);
                self.avisar(api, world, gente, "§6Todos os selos caíram. A arena no centro está aberta!", "minecraft:block.end_portal.spawn");
            }
        }
        self.lutar(api, world, tick, gente);
    }

    /// Ninguém foge do próprio andar nem fica preso no anel da escada.
    fn prender(&self, api: &Api, world: World<'_>) {
        let (p, c) = (self.planta(), self.torre.ponto(self.n, [0, 0], 0.0));
        let volta = |n: i32, casa: [i32; 2], longe: f64| {
            api.entities.with_entity(world, n, |e| {
                let Some(v) = e.view() else { return };
                if !(-0.5..10.5).contains(&(v.position[1] - c[1])) || plana(v.position, c) > longe {
                    levar(e, &local(self.torre.ponto(self.n, casa, 1.0), 0.0));
                }
            });
        };
        self.soltos.iter().for_each(|n| volta(*n, *sorteia(&p.corredor), 52.5));
        for (s, casa) in self.salas.iter().zip(&p.salas) {
            s.vivos.iter().for_each(|n| volta(*n, [casa[0] + 3, casa[1]], 52.5));
        }
        if let Some(b) = self.chefe.as_ref() {
            b.capangas.iter().chain((!b.rei).then_some(&b.id)).for_each(|n| volta(*n, [0, 4], f64::from(p.arena) + 1.0));
        }
    }

    /// A regra do andar e as pistas das paredes falsas.
    fn perigos(&self, world: World<'_>, tick: u64, gente: &[Pessoa]) {
        let Some(api) = API.get() else { return };
        for g in gente {
            match torres::regra(self.n) {
                Regra::Nevoa if tick % 300 == 0 => { api.entities.with_entity(world, g.corpo, |e| e.add_effect("minecraft:darkness", 120, 0, true, false)); }
                Regra::Meteoros if tick % 80 == 0 && !self.venceu => tranca(&RISCOS).push(self.risco(tick, 34, 2.4, 3.0 + 0.8 * self.n as f32, Some(g.id.clone()), -1)),
                _ => {}
            }
            for (s, _) in self.planta().segredos.iter().zip(self.segredos).filter(|(_, aberto)| !aberto) {
                let m = s.parede[s.parede.len() / 2];
                let q = self.torre.ponto(self.n, m, 2.0);
                if plana(q, g.p) < 7.0 && tick % 40 == 0 {
                    api.efeitos.particles(world, "minecraft:enchant", q, [1.2, 1.2, 1.2], 0.4, 12);
                }
            }
        }
    }
    fn armadilhas(&self, api: &Api, world: World<'_>, tick: u64, gente: &[Pessoa]) {
        if tick % 5 != 0 {
            return;
        }
        for (i, c) in (0u64..).zip(&self.planta().armadilhas) {
            let (q, hora) = (self.torre.ponto(self.n, *c, 1.1), (tick + i * 30) % 100);
            if hora >= 50 || !gente.iter().any(|g| plana(g.p, q) < 24.0) {
                continue;
            }
            if hora < 25 {
                api.efeitos.particles(world, "minecraft:smoke", q, [1.0, 0.1, 1.0], 0.01, 6);
                continue;
            }
            api.efeitos.particles(world, "minecraft:flame", [q[0], q[1] + 0.8, q[2]], [0.9, 0.9, 0.9], 0.04, 24);
            for g in gente.iter().filter(|g| (g.p[0] - q[0]).abs() < 1.8 && (g.p[2] - q[2]).abs() < 1.8 && g.p[1] - q[1] < 3.0) {
                api.entities.with_entity(world, g.corpo, |e| e.hurt_by(g.corpo, "minecraft:in_fire", 2.0 + 0.4 * self.n as f32));
            }
        }
    }
    fn risco(&self, inicio: u64, dura: u64, raio: f64, dano: f32, segue: Option<Id>, autor: i32) -> Risco {
        Risco { dim_y: self.torre.piso(self.n), inicio, fim: inicio + dura, forma: Forma::Circulo, centro: self.torre.ponto(self.n, [0, 0], 1.0), raio, dano, segue, efeito: None, autor, particula: self.torre.tema().particula, feridos: BTreeSet::new() }
    }

    // --- o chefe
    fn chamar(&self, api: &Api, world: World<'_>, tick: u64, gente: usize) -> Option<Chefe> {
        let (tema, n) = (self.torre.tema(), self.n);
        let ((vida, armadura, dano), rei) = (torres::chefe(n, gente), torres::e_rei(n));
        let onde = self.torre.bloco(n, [0, 0], 1);
        let sem_nada = vec![("PersistenceRequired", Value::Byte(1)), ("DeathLootTable", Value::String("minecraft:empty".into()))];
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (nome, id) = if rei {
            let mais = sem_nada.into_iter().chain([("NoAI", Value::Byte(1)), ("Silent", Value::Byte(1))]).collect();
            (tema.rei.nome, criar(api, world, onde, ("ravager", tema.rei.nome, vida, dano as u8), tema.rei.corpo, mais))
        } else {
            let (tipo, nome, tamanho) = tema.chefes[(n - 1) % 5];
            (nome, criar(api, world, onde, (tipo, nome, vida, dano as u8), tamanho, sem_nada))
        };
        let id = id?;
        if let Some(x) = EXTRA.get() {
            api.entities.with_entity(world, id, |e| {
                x.forca.set(e, "minecraft:armor", "eldravar:torre", armadura, AttributeOperation::AddValue, false);
                x.forca.set(e, "minecraft:knockback_resistance", "eldravar:torre", 0.8, AttributeOperation::AddValue, false);
            });
        }
        tranca(&CHEFES).insert(id);
        let p = self.torre.ponto(n, [0, 0], 1.0);
        Some(Chefe { id, nome, rei, dano, fase: 0, proximo: tick + 60, vez: 0, uso: None, alvo: p, feridos: BTreeSet::new(), capangas: Vec::new(), sozinho: tick, p, giro: 0.0, tela: 0, clipe: None, mostrado: None })
    }

    fn lutar(&mut self, api: &Api, world: World<'_>, tick: u64, gente: &[Pessoa]) {
        if self.venceu || !self.aberto {
            return;
        }
        let arena = f64::from(self.planta().arena);
        let la: Vec<&Pessoa> = gente.iter().filter(|g| g.aqui[0].hypot(g.aqui[1]) < arena).collect();
        let Some(mut b) = self.chefe.take() else {
            if la.iter().any(|g| g.aqui[0].hypot(g.aqui[1]) < arena - 3.0) {
                self.chefe = self.chamar(api, world, tick, gente.len());
                if let Some(b) = &self.chefe {
                    self.avisar(api, world, gente, &format!("§4§l{}§r§c acordou!", b.nome), if b.rei { "minecraft:entity.ender_dragon.growl" } else { "minecraft:entity.wither.spawn" });
                }
            }
            return;
        };
        let Some((vida, max, p)) = api.entities.with_entity(world, b.id, |e| Some((api.mobs.health(e)?.0, api.mobs.health(e)?.1, e.view()?.position))).flatten().filter(|v| v.0 > 0.0) else {
            tranca(&CHEFES).remove(&b.id);
            sumir(api, world, b.capangas.iter().copied());
            api.apoios.remove(world, b.tela);
            tranca(&RISCOS).retain(|r| r.autor != b.id);
            self.vencer(api, world, gente, &b);
            return;
        };
        b.p = p;
        if tick % 10 == 0 {
            for g in gente {
                api.efeitos.boss_bar(world, g.corpo, "eldravar:torre", b.nome, (vida / max).clamp(0.0, 1.0), 2, if b.rei { 2 } else { 0 }, 30);
            }
        }
        if !la.is_empty() {
            b.sozinho = tick;
        } else if tick > b.sozinho + 200 && vida < max {
            api.entities.with_entity(world, b.id, |e| curar(e)); // fugir da arena não desgasta o chefe
        }
        let fase = if vida < max * 0.33 { 2 } else { u8::from(vida < max * 0.66) };
        if fase > b.fase {
            b.fase = fase;
            b.proximo = tick + 20;
            self.avisar(api, world, gente, &format!("§c{} ficou furioso!", b.nome), "eldravar:chefe.rage_prepare");
            if self.n >= 5 {
                self.capangas(api, world, &mut b);
            }
        }
        if let Some(alvo) = la.iter().min_by(|x, y| plana(x.p, p).total_cmp(&plana(y.p, p))) {
            if b.uso.is_none() && tick >= b.proximo {
                self.atacar(api, world, tick, &mut b, alvo, &la);
            }
            if b.rei {
                let d = rumo(p, alvo.p);
                b.giro = d[0].atan2(d[1]);
                let (passo, longe) = (self.torre.tema().rei.passo * (1.0 + 0.25 * f64::from(b.fase)), plana(p, alvo.p));
                // Investida e pancada já movem o chefe: só anda sozinho entre um golpe e outro.
                if passo > 0.0 && b.uso.is_none() && longe > 3.0 {
                    api.entities.with_entity(world, b.id, |e| e.move_by([d[0] * passo, 0.0, d[1] * passo]));
                }
                if tick % 20 == 0 {
                    for g in la.iter().filter(|g| plana(g.p, p) < 1.2 + 1.4 * self.torre.tema().rei.corpo) {
                        api.entities.with_entity(world, g.corpo, |e| e.hurt_by(b.id, "minecraft:mob_attack", b.dano * 0.7));
                    }
                }
            }
        }
        self.seguir_golpe(api, world, tick, &mut b, &la);
        if b.rei {
            self.desenhar(api, world, tick, &mut b);
        }
        self.chefe = Some(b);
    }

    fn capangas(&self, api: &Api, world: World<'_>, b: &mut Chefe) {
        b.capangas.retain(|n| vivo(api, world, *n));
        for k in 0..(2 + self.n / 7).min(8usize.saturating_sub(b.capangas.len())) {
            let (x, z) = [(6, 6), (-6, 6), (6, -6), (-6, -6), (9, 0)][k % 5];
            b.capangas.extend(self.monstro(api, world, [x, z]));
        }
    }

    /// Escolhe o próximo ataque, um depois do outro, e desenha o aviso dele no chão.
    #[allow(clippy::cast_precision_loss)]
    fn atacar(&self, api: &Api, world: World<'_>, tick: u64, b: &mut Chefe, alvo: &Pessoa, la: &[&Pessoa]) {
        let (tema, n) = (self.torre.tema(), self.n);
        let rei: Vec<(Golpe, &'static str)> = tema.rei.golpes.iter().copied().zip(tema.rei.clipes.iter().copied()).take(2 + n / 5).collect();
        let menores = torres::menores(n).map(|i| tema.menores[i]);
        let (g, clipe) = if b.rei { rei[b.vez % rei.len()] } else { (menores[b.vez % if n > 5 { 2 } else { 1 }], "") };
        b.vez += 1;
        b.feridos.clear();
        b.alvo = [alvo.p[0], f64::from(self.torre.piso(n)) + 1.0, alvo.p[2]];
        let (d, dano) = (rumo(b.p, b.alvo), b.dano);
        let base = |inicio: u64, dura: u64, raio: f64, dano: f32| Risco { centro: [b.p[0], b.alvo[1], b.p[2]], ..self.risco(tick + inicio, dura, raio, dano, None, b.id) };
        let gira = |a: f64| [d[0] * a.cos() - d[1] * a.sin(), d[0] * a.sin() + d[1] * a.cos()];
        let mut r: Vec<Risco> = Vec::new();
        let (dura, aviso) = match g {
            Golpe::Estouro => { r.push(base(0, 30, 7.0, dano * 1.3)); (34, "obsidilith_prepare_attack") }
            Golpe::Onda => {
                r.extend((0..5u32).map(|i| { let q = 3.0 + 4.0 * f64::from(i); Risco { centro: [b.p[0] + d[0] * q, b.alvo[1], b.p[2] + d[1] * q], ..base(5 * u64::from(i), 20, 3.0, dano) } }));
                (44, "wave_indicator")
            }
            Golpe::Cacada => {
                for (g, i) in la.iter().flat_map(|g| (0..3u64).map(move |i| (g, i))) {
                    r.push(Risco { segue: Some(g.id.clone()), efeito: Some(("minecraft:slowness", 40, 0)), ..base(24 * i, 20, 2.2, dano * 0.9) });
                }
                (72, "spike_indicator")
            }
            Golpe::Queda => { r.push(Risco { centro: b.alvo, ..base(0, 30, 4.5, dano * 1.4) }); (32, "teleport_prepare") }
            Golpe::Salva => {
                r.extend((-2..=2).map(|i| { let v = gira(f64::from(i) * 0.22); Risco { forma: Forma::Bala([v[0] * 0.7, 0.0, v[1] * 0.7]), centro: [b.p[0], b.alvo[1] + 0.9, b.p[2]], ..base(26, 60, 1.1, dano * 0.8) } }));
                (40, "missile_prepare")
            }
            Golpe::Cometa => { r.push(Risco { centro: b.alvo, efeito: Some(("minecraft:slowness", 60, 1)), ..base(10, 40, 5.0, dano * 1.6) }); (54, "comet_prepare") }
            Golpe::Investida => (46, "gauntlet_cast"),
            Golpe::Raio => (90, "gauntlet_laser_charge"),
            Golpe::Cegueira => {
                for g in la {
                    api.entities.with_entity(world, g.corpo, |e| e.add_effect("minecraft:blindness", 70, 0, true, false));
                }
                r.push(base(20, 34, 6.0, dano));
                (56, "gauntlet_cast")
            }
            Golpe::Aneis => { r.extend((0..=u64::from(b.fase) + 1).map(|i| Risco { forma: Forma::Anel(0.38), ..base(20 + 26 * i, 62, 0.0, dano) })); (70, "void_blossom_fall") }
            Golpe::Esporos => {
                r.extend((0..9).map(|_| {
                    let (a, q) = (sorte(628) as f64 / 100.0, 3.0 + sorte(120) as f64 / 10.0);
                    Risco { centro: [b.p[0] + a.cos() * q, b.alvo[1], b.p[2] + a.sin() * q], efeito: Some(("minecraft:poison", 80, 1)), ..base(sorte(14), 34, 2.8, dano * 0.6) }
                }));
                (52, "spore_prepare")
            }
            Golpe::Lamina => { r.extend([-0.36, 0.0, 0.36].map(|a| Risco { forma: Forma::Faixa(gira(a), 24.0), ..base(0, 28, 1.4, dano * 1.2) })); (34, "petal_blade") }
            Golpe::Capangas => { self.capangas(api, world, b); (40, "minion_summon") }
            Golpe::Sumico => (30, "teleport_prepare"),
        };
        som(world, b.p, &format!("eldravar:chefe.{aviso}"), 1.0);
        tranca(&RISCOS).append(&mut r);
        b.uso = Some((g, tick));
        b.proximo = tick + dura + torres::descanso(n, b.fase);
        if !clipe.is_empty() {
            b.clipe = Some((clipe, tick + dura.max(30)));
        }
        if !b.rei {
            api.efeitos.particles(world, "minecraft:angry_villager", [b.p[0], b.p[1] + 3.0, b.p[2]], [0.4; 3], 0.0, 4);
        }
    }

    /// Os ataques em que o próprio chefe se move ou mira continuam a cada tique.
    fn seguir_golpe(&self, api: &Api, world: World<'_>, tick: u64, b: &mut Chefe, la: &[&Pessoa]) {
        let Some((g, inicio)) = b.uso else { return };
        let t = tick - inicio;
        let chao = f64::from(self.torre.piso(self.n)) + 1.0;
        let mandar = |p: [f64; 3]| { api.entities.with_entity(world, b.id, |e| levar(e, &local(p, 0.0))); };
        let mut acabou = t >= 30;
        match g {
            Golpe::Queda if t == 30 => mandar(b.alvo),
            Golpe::Sumico if t == 24 => {
                #[allow(clippy::cast_precision_loss)]
                let (a, q) = (sorte(628) as f64 / 100.0, f64::from(self.planta().arena) - 5.0);
                let c = self.torre.ponto(self.n, [0, 0], 1.0);
                api.efeitos.particles(world, "minecraft:reverse_portal", [b.p[0], chao + 1.5, b.p[2]], [0.5, 1.0, 0.5], 0.1, 60);
                mandar([c[0] + a.cos() * q, chao, c[2] + a.sin() * q]);
            }
            Golpe::Investida => {
                let d = rumo(b.p, b.alvo);
                if t < 18 {
                    for k in 0..12 {
                        api.efeitos.particles(world, "minecraft:small_flame", [b.p[0] + d[0] * f64::from(k) * 1.5, chao + 0.2, b.p[2] + d[1] * f64::from(k) * 1.5], [0.3, 0.0, 0.3], 0.0, 1);
                    }
                } else {
                    if t == 18 {
                        som(world, b.p, "eldravar:chefe.gauntlet_spin_punch", 1.0);
                        // Passa um pouco do alvo: fugir em linha reta não basta.
                        b.alvo = [b.alvo[0] + d[0] * 5.0, b.alvo[1], b.alvo[2] + d[1] * 5.0];
                    }
                    let falta = plana(b.p, b.alvo);
                    api.entities.with_entity(world, b.id, |e| e.move_by([d[0] * falta.min(0.95), 0.0, d[1] * falta.min(0.95)]));
                    for g in la.iter().filter(|g| plana(g.p, b.p) < 2.9) {
                        if b.feridos.insert(g.id.clone()) {
                            api.entities.with_entity(world, g.corpo, |e| e.hurt_by(b.id, "minecraft:mob_attack", b.dano * 1.4));
                        }
                    }
                    acabou = falta < 1.0 || t > 44;
                }
                acabou &= t >= 18;
            }
            Golpe::Raio => {
                let olho = [b.p[0], chao + 1.8, b.p[2]];
                // A mira corre atrás da pessoa mais próxima, com atraso: dá para fugir correndo de lado.
                if let Some(g) = la.iter().min_by(|x, y| plana(x.p, b.alvo).total_cmp(&plana(y.p, b.alvo))) {
                    for i in [0, 2] {
                        b.alvo[i] += (g.p[i] - b.alvo[i]) * 0.10;
                    }
                }
                let d = rumo(olho, b.alvo);
                let comprimento = world.clip_colliders(olho, [olho[0] + d[0] * 26.0, chao + 1.0, olho[2] + d[1] * 26.0]).map_or(26.0, |h| plana(olho, h.location.0));
                let mut q = 1.0;
                while q < comprimento && t % 2 == 0 {
                    api.efeitos.particles(world, if t < 26 { "minecraft:electric_spark" } else { "minecraft:soul_fire_flame" }, [olho[0] + d[0] * q, chao + 1.0 + 0.8 * (1.0 - q / 26.0), olho[2] + d[1] * q], [0.05; 3], 0.0, 1);
                    q += if t < 26 { 1.6 } else { 0.7 };
                }
                if t >= 26 && t % 10 == 0 {
                    for g in la {
                        let v = [g.p[0] - olho[0], g.p[2] - olho[2]];
                        let (frente, lado) = (v[0] * d[0] + v[1] * d[1], (v[0] * d[1] - v[1] * d[0]).abs());
                        if (0.0..comprimento).contains(&frente) && lado < 1.0 {
                            api.entities.with_entity(world, g.corpo, |e| e.hurt_by(b.id, "minecraft:indirect_magic", b.dano * 0.6));
                        }
                    }
                }
                acabou = t >= 86;
            }
            _ => {}
        }
        if acabou {
            b.uso = None;
        }
    }

    /// O corpo visível é um modelo animado; quem apanha é um animal invisível no mesmo lugar.
    fn desenhar(&self, api: &Api, world: World<'_>, tick: u64, b: &mut Chefe) {
        let rei = &self.torre.tema().rei;
        if b.clipe.is_some_and(|c| c.1 <= tick) {
            b.clipe = None;
        }
        let clipe = b.clipe.map(|c| c.0);
        let pilha = || {
            let texto = |s: &str| Value::String(s.into());
            let clipes: HashMap<String, Value> = [("corpo", Some("idle")), ("ataque", clipe)].into_iter().filter_map(|(k, v)| Some((k.into(), texto(v?)))).collect();
            let dados = HashMap::from([("moddedmc:rig_clip".into(), texto("idle")), ("moddedmc:rig_clips".into(), Value::Compound(clipes)), ("moddedmc:rig_mount".into(), Value::Int(-1))]);
            fastnbt::to_bytes(&HashMap::from([("id", texto(rei.modelo)), ("count", Value::Int(1)), ("components", Value::Compound(HashMap::from([("minecraft:custom_data".into(), Value::Compound(dados))])))])).unwrap_or_default()
        };
        #[allow(clippy::cast_possible_truncation)]
        let quadro = { let (s, c) = (b.giro / 2.0).sin_cos(); ItemDisplay { position: b.p, rotation: [0.0, s as f32, 0.0, c as f32], scale: rei.escala, context: 0, interpolation: 2 } };
        if b.tela == 0 || !api.apoios.update(world, b.tela, &quadro) || (b.mostrado != clipe && !api.apoios.set_item(world, b.tela, &pilha())) {
            api.apoios.remove(world, b.tela);
            b.tela = api.apoios.spawn_item(world, &pilha(), &quadro).unwrap_or(0);
        }
        b.mostrado = clipe;
        if tick % 40 == 0 || b.proximo > tick + 58 {
            api.entities.with_entity(world, b.id, |e| e.add_effect("minecraft:invisibility", 100, 0, true, false));
        }
    }

    /// A escada abre, e cada pessoa do andar recebe o avanço, as moedas, a lenda e as cartas.
    fn vencer(&mut self, api: &Api, world: World<'_>, gente: &[Pessoa], b: &Chefe) {
        self.venceu = true;
        let (t, n, k) = (self.torre, self.n, self.torre.tema);
        self.abrir(world, &self.planta().grade, 4);
        api.efeitos.particles(world, "minecraft:totem_of_undying", [b.p[0], b.p[1] + 1.5, b.p[2]], [1.0; 3], 0.5, 120);
        self.avisar(api, world, gente, &if n < ANDARES { format!("§6{} caiu! A escada para o andar {} está aberta.", b.nome, n + 1) } else { format!("§6{} caiu! Você chegou ao topo da {}.", b.nome, t.tema().nome) }, "minecraft:ui.toast.challenge_complete");
        for g in gente {
            let r = mudar(world, |d| {
                let novo = usize::from(d.conta(&g.id).dungeons[k]) < n;
                let ganho = if novo { 10 + 5 * n as u64 } else { diario(d, &g.id, &format!("torre{k}-{n}"), 3 + n as u64)? };
                if novo {
                    d.creditar(&g.id, ganho)?;
                }
                let c = d.conta(&g.id);
                let (feito, livre) = (u8::try_from(n).unwrap_or(20), u8::try_from((n + 1).min(ANDARES)).unwrap_or(20));
                (c.dungeons[k], c.torre_nivel[k]) = (c.dungeons[k].max(feito), c.torre_nivel[k].max(livre));
                Ok((novo, ganho, c.nome.clone()))
            });
            let Ok((novo, ganho, nome)) = r else { continue };
            let mut texto = format!("§a+{ganho} coroas{}", if novo { " e 1 ponto de habilidade" } else { "" });
            if torres::e_rei(n) && (novo || sorte(4) == 0) {
                let l = &t.tema().lendas[n / 5 - 1];
                api.entities.with_entity(world, g.corpo, |e| if dar(world, e, &lenda(l)) { texto.push_str(&format!("\n§6§lLendário: {}", l.nome)); });
                if novo {
                    anunciar(world, &format!("§6{nome} venceu {} no andar {n} da {} e levou {}!", b.nome, t.tema().nome, l.nome));
                }
            }
            api.entities.with_entity(world, g.corpo, |e| {
                curar(e);
                api.mobs.message(e, &texto, false);
                if n < ANDARES {
                    let mut m = tranca(&MOCHILAS);
                    let m = m.entry(g.id.clone()).or_insert_with(|| Mochila { torre: t, mao: Mao::default(), ofertas: Vec::new(), fora: tique_agora() });
                    let tres = torres::oferecer(&m.mao, sorte);
                    m.ofertas.push(tres);
                }
                if let Some(p) = e.as_player() {
                    let _ = cartas(world, &p, &g.id);
                }
            });
        }
    }

    fn limpar(&mut self, api: &Api, world: World<'_>) {
        if let Some(b) = self.chefe.take() {
            tranca(&CHEFES).remove(&b.id);
            tranca(&RISCOS).retain(|r| r.autor != b.id);
            api.apoios.remove(world, b.tela);
            sumir(api, world, b.capangas.into_iter().chain([b.id]));
        }
        sumir(api, world, self.soltos.drain(..).chain(self.salas.iter_mut().flat_map(|s| s.vivos.drain(..))));
        self.fechar(world);
    }
}

// --- perigos no chão
fn tratar_riscos(api: &Api, world: World<'_>, tick: u64, gente: &[Pessoa]) {
    let mut riscos = std::mem::take(&mut *tranca(&RISCOS));
    riscos.retain_mut(|r| {
        if tick < r.inicio {
            return true;
        }
        let chao = f64::from(r.dim_y) + 1.0;
        let perto: Vec<&Pessoa> = gente.iter().filter(|g| (-1.0..9.5).contains(&(g.p[1] - chao))).collect();
        if let Some(g) = r.segue.take().and_then(|id| perto.iter().find(|g| g.id == id)) {
            r.centro = [g.p[0], chao, g.p[2]];
        }
        let ponto = |a: f64, q: f64| [r.centro[0] + a.cos() * q, chao + 0.15, r.centro[2] + a.sin() * q];
        let fere = |g: &Pessoa| {
            api.entities.with_entity(world, g.corpo, |e| {
                e.hurt_by(if r.autor < 0 { g.corpo } else { r.autor }, if r.autor < 0 { "minecraft:indirect_magic" } else { "minecraft:mob_attack" }, r.dano);
                if let Some((qual, dura, forca)) = r.efeito {
                    e.add_effect(qual, dura, forca, false, true);
                }
            });
        };
        let t = tick - r.inicio;
        match r.forma {
            Forma::Circulo => {
                if tick < r.fim {
                    if t % 4 == 0 {
                        let voltas = 8 + (r.raio * 4.0) as u32;
                        for i in 0..voltas {
                            api.efeitos.particles(world, "minecraft:small_flame", ponto(f64::from(i) * std::f64::consts::TAU / f64::from(voltas), r.raio), [0.0; 3], 0.0, 1);
                        }
                        api.efeitos.particles(world, r.particula, r.centro, [r.raio / 2.5, 0.05, r.raio / 2.5], 0.01, 6);
                    }
                    return true;
                }
                api.efeitos.particles(world, "minecraft:explosion", [r.centro[0], chao + 0.6, r.centro[2]], [r.raio / 3.0, 0.3, r.raio / 3.0], 0.0, 3 + r.raio as u32);
                api.efeitos.particles(world, r.particula, [r.centro[0], chao + 1.0, r.centro[2]], [r.raio / 2.5, 1.0, r.raio / 2.5], 0.1, 40);
                som(world, r.centro, "eldravar:chefe.obsidilith_burst", 1.0);
                perto.iter().filter(|g| plana(g.p, r.centro) <= r.raio + 0.3 && g.p[1] - chao < 4.0).for_each(|g| fere(g));
                false
            }
            Forma::Faixa(d, longe) => {
                let na = |g: &Pessoa| { let v = [g.p[0] - r.centro[0], g.p[2] - r.centro[2]]; (0.0..longe).contains(&(v[0] * d[0] + v[1] * d[1])) && (v[0] * d[1] - v[1] * d[0]).abs() <= r.raio + 0.3 };
                let fim = tick >= r.fim;
                if t % 4 == 0 || fim {
                    for i in 0..longe as u32 {
                        api.efeitos.particles(world, if fim { "minecraft:sweep_attack" } else { "minecraft:small_flame" }, [r.centro[0] + d[0] * f64::from(i), chao + if fim { 1.0 } else { 0.15 }, r.centro[2] + d[1] * f64::from(i)], [r.raio / 2.0, 0.0, r.raio / 2.0], 0.0, 2);
                    }
                }
                if fim {
                    perto.iter().filter(|g| na(g)).for_each(|g| fere(g));
                }
                !fim
            }
            Forma::Anel(cresce) => {
                let q = 1.5 + t as f64 * cresce;
                if t % 2 == 0 {
                    let voltas = (q * 4.0) as u32 + 6;
                    for i in 0..voltas {
                        api.efeitos.particles(world, "minecraft:soul_fire_flame", ponto(f64::from(i) * std::f64::consts::TAU / f64::from(voltas), q), [0.0; 3], 0.0, 1);
                    }
                }
                for g in perto.iter().filter(|g| (plana(g.p, r.centro) - q).abs() < 0.6 && g.p[1] - chao < 0.5) {
                    if r.feridos.insert(g.id.clone()) {
                        fere(g);
                    }
                }
                tick < r.fim
            }
            Forma::Bala(v) => {
                let segue: [f64; 3] = std::array::from_fn(|i| r.centro[i] + v[i]);
                api.efeitos.particles(world, r.particula, segue, [0.12; 3], 0.01, 5);
                api.efeitos.particles(world, "minecraft:soul_fire_flame", segue, [0.05; 3], 0.0, 1);
                let bateu = perto.iter().find(|g| plana(g.p, segue) < r.raio && (g.p[1] + 0.9 - segue[1]).abs() < 1.5);
                if let Some(g) = bateu {
                    fere(g);
                }
                let parou = bateu.is_some() || tick >= r.fim || world.clip_colliders(r.centro, segue).is_some();
                r.centro = segue;
                !parou
            }
        }
    });
    tranca(&RISCOS).append(&mut riscos);
}

// --- itens
fn composto<'a>(v: impl IntoIterator<Item = (&'a str, Value)>) -> Value {
    Value::Compound(v.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
fn encantada(id: &str, nome: &str, cor: &str, lema: &[(&str, &str)], encantos: &[(&str, i32)], raridade: &str) -> Vec<u8> {
    let linha = |t: &str, cor: &str, forte: bool| composto([("text", Value::String(t.into())), ("color", Value::String(cor.into())), ("italic", Value::Byte(0)), ("bold", Value::Byte(forte.into()))]);
    let c = composto([
        ("minecraft:custom_name", linha(nome, cor, raridade == "epic")),
        ("minecraft:lore", Value::List(lema.iter().map(|l| linha(l.0, l.1, false)).collect())),
        ("minecraft:enchantments", Value::Compound(encantos.iter().map(|(k, n)| (format!("minecraft:{k}"), Value::Int(*n))).collect())),
        ("minecraft:rarity", Value::String(raridade.into())),
    ]);
    fastnbt::to_bytes(&HashMap::from([("id", Value::String(id.into())), ("count", Value::Int(1)), ("components", c)])).unwrap_or_default()
}
fn lenda(l: &Lenda) -> Vec<u8> {
    encantada(l.item, l.nome, "gold", &[(l.lema, "gray"), ("Lendário", "gold")], l.encantos, "epic")
}
/// Uma peça de guerra com encantos sorteados. O nome diz de que torre veio.
fn peca(tema: &Tema, material: &str, forca: i32, faixa: usize) -> (String, Vec<u8>) {
    const PECAS: [(&str, &str, [&str; 4]); 8] = [
        ("sword", "Espada", ["sharpness", "unbreaking", "looting", "sweeping_edge"]), ("axe", "Machado", ["sharpness", "unbreaking", "efficiency", "mending"]),
        ("helmet", "Elmo", ["protection", "unbreaking", "respiration", "mending"]), ("chestplate", "Peitoral", ["protection", "unbreaking", "thorns", "mending"]),
        ("leggings", "Calça", ["protection", "unbreaking", "swift_sneak", "mending"]), ("boots", "Bota", ["protection", "unbreaking", "feather_falling", "depth_strider"]),
        ("pickaxe", "Picareta", ["efficiency", "unbreaking", "fortune", "mending"]), ("bow", "Arco", ["power", "unbreaking", "punch", "flame"]),
    ];
    let (tipo, nome, encantos) = sorteia(&PECAS);
    let id = if *tipo == "bow" { "minecraft:bow".into() } else { format!("minecraft:{material}_{tipo}") };
    let teto = |e: &str| match e { "mending" | "flame" => 1, "punch" => 2, "looting" | "respiration" | "thorns" | "swift_sneak" | "fortune" | "depth_strider" | "sweeping_edge" | "unbreaking" => 3, "protection" | "feather_falling" => 4, _ => 5 };
    let v: Vec<(&str, i32)> = encantos.iter().take(1 + faixa.min(3)).map(|e| (*e, (1 + i32::try_from(sorte(u64::try_from(forca).unwrap_or(1))).unwrap_or(0)).min(teto(e)))).collect();
    let (raro, cor) = RARIDADE[faixa.min(3)];
    let nome = format!("{nome} da {}", tema.nome);
    (nome.clone(), encantada(&id, &nome, cor, &[(raro, cor)], &v, ["common", "uncommon", "rare", "epic"][faixa.min(3)]))
}
/// ponytail: sem transação com a conta; numa queda do servidor aqui falta o item, nunca sobra.
fn dar(world: World<'_>, e: Entity<'_>, pilha: &[u8]) -> bool {
    mudar_dando(world, e, pilha, |_| Ok(())).is_ok()
}
fn achar(tema: &Tema, faixa: usize) -> (String, Result<Vec<u8>, u64>) {
    #[allow(clippy::cast_possible_truncation)]
    match torres::sortear(faixa, sorte(1 << 40)) {
        Achado::Coroas(a, b) => { let n = a + sorte(b - a + 1); (format!("{n} coroas"), Err(n)) }
        Achado::Pilha(id, a, b) => { let n = a + sorte(b - a + 1); (format!("{n}x {}", nome_item(id)), item(id, n as i32).map_err(|_| 0)) }
        Achado::Peca(material, forca) => { let (nome, p) = peca(tema, material, *forca, faixa); (nome, Ok(p)) }
        Achado::Ovo => ("Ovo de dragão".into(), item(sorteia(&tema.ovos), 1).map_err(|_| 0)),
        Achado::Lenda => { let l = sorteia(&tema.lendas[..3]); (format!("§6§l{}§r§7", l.nome), Ok(lenda(l))) }
    }
}

/// Cliques dentro da torre: baús e paredes falsas. Devolve verdadeiro quando o clique já foi atendido.
pub(super) fn clicar(c: &PreUseRay<'_>, p: Pos) -> bool {
    let (Some(api), Some((t, n, _))) = (API.get(), onde([p.x, p.y, p.z].map(|k| f64::from(k) + 0.5))) else { return false };
    if n == 0 || c.world.dimension_id() != Some(SUPERFICIE) {
        return false;
    }
    let (aqui, h, planta) = ([p.x - t.centro[0], p.z - t.centro[2]], p.y - t.piso(n), &PLANTAS[n - 1]);
    if let Some(i) = planta.segredos.iter().position(|s| s.parede.contains(&aqui)).filter(|_| (1..=7).contains(&h)) {
        let mut v = tranca(&ANDARES_VIVOS);
        if let Some(a) = v.iter_mut().find(|a| a.torre == t && a.n == n && !a.segredos[i]) {
            a.segredos[i] = true;
            a.abrir(c.world, &planta.segredos[i].parede, 7);
            som(c.world, [f64::from(p.x), f64::from(p.y), f64::from(p.z)], "minecraft:block.piston.contract", 0.6);
            api.mobs.message(c.player, "§dVocê achou uma passagem secreta!", true);
        }
        return true;
    }
    let bau = (h == 1).then(|| planta.baus.iter().chain(planta.segredos.iter().map(|s| &s.bau)).position(|b| *b == aqui)).flatten();
    let (Some(i), Some(id)) = (bau, api.mobs.uuid(c.player).map(hex)) else { return false };
    let segredo = i >= planta.baus.len();
    let (dia, chave) = (agora() / DIA, format!("{}-{n}", t.tema().chave));
    let livre = mudar(c.world, |d| {
        let b = d.conta(&id).baus.entry(chave).or_default();
        if b.0 != dia {
            *b = (dia, 0);
        }
        if b.1 & 1 << i != 0 {
            return Err("Você já abriu este baú hoje. Amanhã ele enche de novo.".into());
        }
        b.1 |= 1 << i;
        Ok(())
    });
    if let Err(e) = livre {
        api.mobs.message(c.player, &e, true);
        return true;
    }
    let faixa = (torres::faixa(n) + usize::from(segredo)).min(3);
    let mais = tranca(&MOCHILAS).get(&id).map_or(0, |m| usize::from(m.mao[torres::GANANCIA]));
    let (mut nomes, mut coroas) = (Vec::new(), 0);
    for _ in 0..3 + n / 7 + usize::from(segredo) * 2 + mais {
        match achar(t.tema(), faixa) {
            (nome, Ok(pilha)) => if dar(c.world, c.player, &pilha) { nomes.push(nome); },
            (_, Err(n)) => coroas += n,
        }
    }
    if coroas > 0 && mudar(c.world, |d| d.creditar(&id, coroas)).is_ok() {
        nomes.push(format!("{coroas} coroas"));
    }
    let q = [f64::from(p.x) + 0.5, f64::from(p.y) + 1.0, f64::from(p.z) + 0.5];
    api.efeitos.particles(c.world, if segredo { "minecraft:totem_of_undying" } else { "minecraft:wax_on" }, q, [0.4; 3], 0.2, 40);
    som(c.world, q, "minecraft:block.chest.open", 1.0);
    api.mobs.message(c.player, &format!("§6{}§7 {}", if segredo { "Baú secreto:" } else { "Baú:" }, nomes.join(", ")), false);
    // Às vezes o baú morde.
    if n >= 4 && !segredo && sorte(100) < 8 {
        let m = ("vindicator", "Mímico", 26, 6);
        let (vida, ataque) = torres::forca(m, n, true);
        let la = Pos { x: p.x - aqui[0] + 7 * (f64::from(aqui[0]) / 7.0).round() as i32, z: p.z - aqui[1] + 7 * (f64::from(aqui[1]) / 7.0).round() as i32, ..p };
        if let (Some(m), Some(a)) = (criar(api, c.world, la, (m.0, m.1, vida, ataque), 1.2, Vec::new()), tranca(&ANDARES_VIVOS).iter_mut().find(|a| a.torre == t && a.n == n)) {
            a.soltos.push(m);
            api.mobs.message(c.player, "§cEra um Mímico!", false);
        }
    }
    true
}

// --- cartas
/// Quando cada tela de cartas abriu: elas surgem de costas, giram e só valem o clique depois de paradas.
static GIRANDO: Mutex<BTreeMap<Id, u64>> = Mutex::new(BTreeMap::new());
/// Os quadros desenhados em `arte/cartas.py` e quanto uma carta espera pela anterior.
const QUADROS: u64 = 28;
const ESPERA: u64 = 6;
fn mesa(mao: &Mao, oferta: &[u8; 3], tempo: u64) -> loja::Casas {
    let mut casas = loja::Casas::new();
    for (i, c) in oferta.iter().enumerate() {
        let (chave, nome, faz, limite) = CARTAS[usize::from(*c)];
        let linhas = [(faz.to_string(), "white"), (format!("Você tem {} de {limite}", mao[usize::from(*c)]), "gray"), ("Clique para escolher".into(), "green")];
        let (quadro, pronta) = (tempo.saturating_sub(i as u64 * ESPERA), tempo >= i as u64 * ESPERA + QUADROS);
        // A carta é desenhada no meio de um quadrado de 3 por 3; as outras casas são transparentes e valem o mesmo clique.
        for casa in (0..9).map(|k| i * 3 + k % 3 + k / 3 * 9) {
            let pilha = match (casa == i * 3 + 10, pronta) {
                (true, true) => loja::item(&format!("carta_{chave}"), nome, "gold", &linhas, false),
                (false, true) => loja::item("sem_carta", nome, "gold", &linhas, false),
                #[allow(clippy::cast_precision_loss)]
                (true, false) if quadro > 0 => loja::item_quadro(&format!("carta_{chave}"), "?", "gray", &[], false, Some(quadro as f32)),
                _ => None,
            };
            casas.insert(casa, (Some(BOTAO + i as u64), pilha));
        }
    }
    casas
}
fn cartas(world: World<'_>, player: &Player<'_>, id: &str) -> Res {
    let Some((mao, oferta, resta)) = tranca(&MOCHILAS).get(id).and_then(|m| Some((m.mao, *m.ofertas.first()?, m.ofertas.len()))) else { return Err("Você não tem carta para escolher. Vença um chefe da torre.".into()) };
    loja::tela(world, player, id, if resta > 1 { "Escolha uma carta (há mais)" } else { "Escolha uma carta" }, 27, mesa(&mao, &oferta, 0))?;
    tranca(&GIRANDO).insert(id.into(), tique_agora());
    Ok(String::new())
}
fn girar(world: World<'_>) {
    let agora = tique_agora();
    let abertas: Vec<_> = tranca(&GIRANDO).iter().map(|(id, t)| (id.clone(), agora.saturating_sub(*t))).collect();
    for (id, t) in abertas {
        let segue = tranca(&MOCHILAS).get(&id).and_then(|m| Some((m.mao, *m.ofertas.first()?))).is_some_and(|(mao, oferta)| loja::trocar(world, &id, 27, mesa(&mao, &oferta, t)));
        for i in 0..3 {
            let nota = match t.checked_sub(i * ESPERA) { Some(1) => ("minecraft:item.book.page_turn", 1.2), Some(8) => ("minecraft:entity.player.attack.sweep", 1.6), Some(23) => ("minecraft:block.amethyst_block.chime", 1.0 + 0.2 * i as f32), _ => continue };
            por_id(world, &id, |e| if let Some(v) = e.view() { som(world, v.position, nota.0, nota.1); });
        }
        if !segue || t >= QUADROS + 2 * ESPERA {
            tranca(&GIRANDO).remove(&id);
        }
    }
}
fn escolher(api: &Api, world: World<'_>, q: &Quem<'_>, i: usize) -> Res {
    if tranca(&GIRANDO).contains_key(&q.id) {
        return Ok(String::new());
    }
    let (nome, faz, resta) = {
        let mut m = tranca(&MOCHILAS);
        let m = m.get_mut(&q.id).filter(|m| !m.ofertas.is_empty()).ok_or("Você não tem carta para escolher.")?;
        let c = usize::from(*m.ofertas[0].get(i).ok_or("São três cartas: 1, 2 ou 3.")?);
        m.ofertas.remove(0);
        m.mao[c] = (m.mao[c] + 1).min(CARTAS[c].3);
        (CARTAS[c].1, CARTAS[c].2, m.ofertas.len())
    };
    aplicar(q.corpo, &q.id);
    if nome == "Vigor" {
        api.mobs.heal(q.corpo, 4.0);
    }
    if resta > 0 { cartas(world, &q.player, &q.id)?; } else { loja::fechar(&q.id); }
    Ok(format!("§6Carta {nome}:§r {faz}."))
}
/// Atributos das cartas; quem não tem mochila volta ao normal.
fn aplicar(e: Entity<'_>, id: &str) {
    let (Some(x), mao) = (EXTRA.get(), tranca(&MOCHILAS).get(id).map(|m| m.mao).unwrap_or_default()) else { return };
    for (atributo, carta, cada, conta) in [
        ("minecraft:attack_damage", torres::FORCA, 0.12, AttributeOperation::AddMultipliedTotal),
        ("minecraft:max_health", torres::VIDA, 4.0, AttributeOperation::AddValue),
        ("minecraft:armor", torres::FERRO, 3.0, AttributeOperation::AddValue),
        ("minecraft:movement_speed", torres::PASSO, 0.07, AttributeOperation::AddMultipliedTotal),
        ("minecraft:attack_speed", torres::MAOS, 0.10, AttributeOperation::AddMultipliedTotal),
    ] {
        x.forca.set(e, atributo, "eldravar:carta", cada * f64::from(mao[carta]), conta, false);
    }
}
/// O que as cartas acrescentam a um golpe que já valeu. Quem chama impede que o golpe extra gere outro.
pub(in crate::reino) fn acertou(api: &Api, world: World<'_>, vitima: Entity<'_>, autor: i32, tipo: &str, bruto: f32, dano: f32) {
    let mao = |e: Entity<'_>| api.mobs.uuid(e).map(hex).and_then(|id| tranca(&MOCHILAS).get(&id).map(|m| m.mao));
    if let Some(m) = vitima.as_player().and_then(|_| mao(vitima)).filter(|m| m[torres::ESPINHO] > 0 && autor != vitima.id()) {
        arvore::agendar(world, autor, vitima.id(), "minecraft:thorns", 3.0 * f32::from(m[torres::ESPINHO]));
    }
    let Some(m) = api.entities.with_entity(world, autor, |a| a.as_player().and_then(|_| mao(a))).flatten().filter(|_| vitima.as_player().is_none()) else { return };
    if m[torres::SANGUE] > 0 {
        api.entities.with_entity(world, autor, |a| api.mobs.heal(a, (dano * 0.06 * f32::from(m[torres::SANGUE])).min(4.0)));
    }
    if m[torres::GEADA] > 0 {
        vitima.add_effect("minecraft:slowness", 50, 1, false, true);
    }
    let critico = sorte(100) < 12 * u64::from(m[torres::CRITICO]);
    let vezes = 1.0 + if critico { 1.0 } else { 0.0 } + if tranca(&CHEFES).contains(&vitima.id()) { 0.2 * f32::from(m[torres::CARRASCO]) } else { 0.0 };
    if vezes > 1.0 {
        // O alvo está no intervalo entre golpes: só a diferença para o primeiro conta.
        let tipo = if tipo.ends_with("arrow") { "minecraft:arrow" } else { "minecraft:player_attack" };
        arvore::agendar(world, vitima.id(), autor, tipo, bruto * vezes);
    }
    if critico && let Some(v) = vitima.view() {
        api.efeitos.particles(world, "minecraft:crit", [v.position[0], v.position[1] + 1.2, v.position[2]], [0.4; 3], 0.4, 20);
    }
}
pub(super) fn derrubou(m: &living_death::Death<'_>) {
    let (Some(api), Some(autor), Some(v)) = (API.get(), m.causing, m.victim.view()) else { return };
    let n = api.mobs.uuid(autor).map(hex).and_then(|id| tranca(&MOCHILAS).get(&id).map(|m| m.mao[torres::EXPLOSAO])).unwrap_or(0);
    // Quem morreu da explosão não explode de novo, senão a sala inteira some num golpe.
    if n > 0 && m.damage_type.is_none_or(|t| !t.ends_with("player_explosion")) {
        tranca(&EXPLODEM).push((v.position, autor.id(), 4.0 * f32::from(n)));
    }
}

// --- quedas
/// Dentro da torre ninguém morre de verdade: quem levaria o golpe final cai na porta. `None` devolve às regras comuns.
pub(super) fn golpe(world: World<'_>, vitima: Player<'_>, g: &DamageSource<'_>) -> Option<bool> {
    let p = vitima.position();
    let (t, n, _) = onde([p.x, p.y, p.z]).filter(|_| world.dimension_id() == Some(SUPERFICIE))?;
    let tipo = g.damage_type.trim_start_matches("minecraft:");
    if matches!(tipo, "generic_kill" | "out_of_world") {
        return Some(false);
    }
    let api = API.get()?;
    vitima.with_entity_context(|_, e| {
        let (eu, vida) = (hex(api.mobs.uuid(e)?), api.mobs.health(e)?.0);
        if g.causing.is_some_and(|a| a.as_player().is_some() && a.id() != e.id()) {
            return Some(true);
        }
        if tranca(&CAIDOS).iter().any(|c| c.0 == eu) {
            return Some(true);
        }
        let resiste = api.efeitos.effect_instance(e, "minecraft:resistance").map_or(1.0, |r| (1.0 - 0.2 * (f32::from(r.amplifier) + 1.0)).max(0.0));
        let bruto = g.amount * resiste;
        let atributo = |a: &str| e.attribute_value(a).unwrap_or(0.0);
        let (armadura, dureza) = (atributo("minecraft:armor"), atributo("minecraft:armor_toughness"));
        // A conta que não abre o inventário já resolve quase todo golpe.
        if n == 0 || torres::dano_final(tipo, bruto, armadura, dureza, 0) < vida {
            return Some(false);
        }
        let foto = api.trocas.snapshot(e)?;
        let encanto = |raw: &Vec<u8>| -> i32 {
            let Some((nbt, ..)) = ler_item(raw) else { return 0 };
            let Some(Value::Compound(c)) = nbt.get("components") else { return 0 };
            let Some(Value::Compound(v)) = c.get("minecraft:enchantments") else { return 0 };
            match v.get("minecraft:protection") { Some(Value::Int(n)) => *n, _ => 0 }
        };
        // Com um totem na mão, o jogo resolve do jeito dele.
        let totem = [usize::from(foto.selected), 40].iter().any(|i| foto.slots.get(*i).and_then(|r| ler_item(r)).is_some_and(|i| i.1 == "minecraft:totem_of_undying"));
        let protecao = foto.slots[36..40].iter().map(encanto).sum();
        if totem || torres::dano_final(tipo, bruto, armadura, dureza, protecao) < vida {
            return Some(false);
        }
        tranca(&CAIDOS).push((eu, t, n));
        Some(true)
    }).flatten()
}
fn tratar_quedas(api: &Api, world: World<'_>) {
    let caidos = std::mem::take(&mut *tranca(&CAIDOS));
    for (id, t, n) in caidos {
        let fenix = tranca(&MOCHILAS).get_mut(&id).is_some_and(|m| { let tem = m.mao[torres::FENIX] > 0; m.mao[torres::FENIX] = m.mao[torres::FENIX].saturating_sub(1); tem });
        por_id(world, &id, |e| {
            curar(e);
            for ruim in ["poison", "slowness", "blindness", "darkness", "wither"] {
                e.remove_effect(&format!("minecraft:{ruim}"));
            }
            if fenix {
                if let Some(v) = e.view() {
                    api.efeitos.particles(world, "minecraft:flame", [v.position[0], v.position[1] + 1.0, v.position[2]], [0.6; 3], 0.3, 80);
                }
                e.add_effect("minecraft:resistance", 60, 4, false, true);
                api.mobs.message(e, "§6A Fênix levantou você! A carta se queimou.", false);
                return;
            }
            let _ = mudar(world, |d| { d.conta(&id).caido = Some((t, n)); Ok(()) });
            levar(e, &t.porta());
            if let (Some(player), Some(uuid)) = (e.as_player(), api.mobs.uuid(e)) {
                player.send_message(&format!("§cVocê caiu no andar {n} da {}. Seus itens estão com você.", t.tema().nome));
                let _ = caido(api, world, &Quem { player, corpo: e, uuid, id: id.clone() }, t, n);
            }
        });
    }
}
/// O que a pessoa pode oferecer: ovos na mochila e dragões dela por perto.
fn ofertas(api: &Api, world: World<'_>, q: &Quem<'_>) -> Vec<(String, String)> {
    let mut v = BTreeMap::new();
    if let Some(foto) = api.trocas.snapshot(q.corpo) {
        for (_, id, _) in foto.slots.iter().take(36).filter_map(|r| ler_item(r)) {
            if let Some(o) = id.strip_prefix("trovaal:ovo_") {
                v.insert(format!("ovo_{o}"), format!("1 ovo de {}", o.replace('_', " ")));
            }
        }
    }
    let p = q.player.position();
    for n in api.entities.entities_in(world, [p.x - 64.0, p.y - 40.0, p.z - 64.0], [p.x + 64.0, p.y + 60.0, p.z + 64.0], -1) {
        if let Some(nome) = api.entities.with_entity(world, n, |e| meu_dragao(api, e, &q.uuid)).flatten() {
            v.insert(n.to_string(), format!("Dragão {nome}, para sempre"));
        }
    }
    v.into_iter().collect()
}
/// Dragão adulto ou filhote já domado por esta pessoa: os dados terminam com o dono, e a confiança vai até 100.
fn meu_dragao(api: &Api, e: Entity<'_>, uuid: &[u8; 16]) -> Option<String> {
    let nome = api.mobs.kind(e)?.strip_prefix("trovaal:")?;
    let b = api.mobs.state(e)?;
    (b.len() >= 38 && b[0] == 2 && b[1] >= 100 && b.ends_with(uuid)).then(|| nome.replace('_', " "))
}
fn caido(api: &Api, world: World<'_>, q: &Quem<'_>, t: Torre, n: usize) -> Res {
    let mut v: Vec<_> = ofertas(api, world, q).into_iter().map(|(chave, nome)| (format!("Sacrificar: {nome}"), format!("dungeon/oferta/{chave}"))).collect();
    let sem = if v.is_empty() { "\n\nVocê não tem ovo na mochila nem dragão seu por perto. Traga um até aqui e use /dungeon." } else { "" };
    v.push(botao("Desistir e voltar ao andar 1", "dungeon/desistir"));
    mostrar(q, "Você caiu", format!("A {} derrubou você no andar {n}.\n\nSacrifique um ovo ou um dragão para voltar ao andar que quiser, com suas cartas. Sem sacrifício, a subida recomeça do andar 1 e as cartas se perdem.{sem}", t.tema().nome), &v)
}

// --- comandos
fn conta(world: World<'_>, id: &str) -> Conta {
    ver(world, |d| d.contas.get(id).cloned()).ok().flatten().unwrap_or_default()
}
fn livre(c: &Conta, t: Torre) -> usize {
    usize::from(c.torre_nivel[t.tema]).clamp(1, ANDARES)
}
pub(super) fn comando(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], sub: &str, args: &[&str]) -> Res {
    let api = API.get().ok_or("Sistema ainda carregando.")?;
    let c = conta(world, &q.id);
    let aqui = onde(pos).filter(|_| world.dimension_id() == Some(SUPERFICIE));
    let numero = |i: usize| args.get(i).and_then(|a| a.parse::<usize>().ok()).unwrap_or(0);
    match sub {
        "carta" if args.len() > 2 => escolher(api, world, q, numero(2).wrapping_sub(1)),
        "carta" => cartas(world, &q.player, &q.id),
        "ir" => {
            let t = conhecidas(world, &c).get(numero(2).wrapping_sub(1)).copied().ok_or("Você ainda não descobriu essa torre.")?;
            viajar(q, pos, t.porta())
        }
        "desistir" => {
            let k = c.caido.map(|x| x.0).or(aqui.map(|a| a.0)).ok_or("Você não está em nenhuma torre.")?.tema;
            mudar(world, |d| { let c = d.conta(&q.id); (c.caido, c.torre_nivel[k]) = (None, 1); Ok(()) })?;
            tranca(&MOCHILAS).remove(&q.id);
            aplicar(q.corpo, &q.id);
            if let Some((t, 1.., _)) = aqui { levar(q.corpo, &t.porta()); }
            Ok("A subida recomeça do andar 1. Seu recorde e seus pontos continuam.".into())
        }
        "sair" => {
            let (t, ..) = aqui.filter(|a| a.1 > 0).ok_or("Você não está dentro de uma torre.")?;
            levar(q.corpo, &t.porta());
            Ok("Você saiu. O andar que alcançou continua aberto para você.".into())
        }
        "oferta" => {
            let (_, n) = c.caido.ok_or("Você não caiu em nenhuma torre.")?;
            let chave = palavra(args, 2)?;
            let nome = ofertas(api, world, q).into_iter().find(|o| o.0 == chave).ok_or("Isso não está mais com você.")?.1;
            let ate = topo(&c);
            let mut v: Vec<_> = (1..=ate).rev().map(|k| botao(format!("Renascer no andar {k}{}", if k == n { " (onde caí)" } else { "" }), format!("dungeon/renascer/{chave}/{k}"))).collect();
            v.push(botao("Não, voltar", "dungeon"));
            mostrar(q, "Confirmar o sacrifício", format!("Você vai perder: {nome}. Isso não tem volta.\n\nEm que andar quer renascer?"), &v)
        }
        "renascer" => {
            let (t, _) = c.caido.ok_or("Você não caiu em nenhuma torre.")?;
            let (chave, n) = (palavra(args, 2)?, numero(3));
            if !(1..=topo(&c)).contains(&n) {
                return Err("Esse andar você ainda não alcançou.".into());
            }
            let volta = |d: &mut Dados| { let c = d.conta(&q.id); (c.caido, c.torre_nivel[t.tema]) = (None, c.torre_nivel[t.tema].max(u8::try_from(n).unwrap_or(1))); Ok(()) };
            if let Ok(bicho) = chave.parse::<i32>() {
                if api.entities.with_entity(world, bicho, |e| meu_dragao(api, e, &q.uuid)).flatten().is_none() {
                    return Err("Esse dragão não é seu ou não está mais aqui.".into());
                }
                mudar(world, volta)?;
                api.entities.with_entity(world, bicho, |e| {
                    if let Some(v) = e.view() {
                        api.efeitos.particles(world, "minecraft:soul", [v.position[0], v.position[1] + 1.5, v.position[2]], [1.5; 3], 0.1, 150);
                        som(world, v.position, "minecraft:entity.ender_dragon.death", 1.4);
                    }
                    e.discard();
                });
            } else {
                let foto = api.trocas.snapshot(q.corpo).ok_or("Inventário ocupado. Tente de novo.")?;
                let (edicoes, total) = tirar(&foto.slots, &format!("trovaal:{chave}"), 1)?;
                if total == 0 || !chave.starts_with("ovo_") {
                    return Err("Esse ovo não está mais com você.".into());
                }
                let slots: Vec<_> = edicoes.iter().map(|(i, novo)| SlotEdit { slot: *i, expected: &foto.slots[*i as usize], replacement: novo }).collect();
                mudar_tirando(world, q.corpo, &slots, volta)?;
            }
            subir(world, q, t, n);
            Ok(format!("§5O sacrifício foi aceito. Você renasceu no andar {n}."))
        }
        "andar" => {
            if let Some((t, n)) = c.caido { return caido(api, world, q, t, n); }
            let (t, ..) = aqui.ok_or("Vá até a porta de uma torre.")?;
            let n = numero(2);
            if !(1..=livre(&c, t)).contains(&n) {
                return Err(format!("Você pode entrar até o andar {}. Vença o chefe dele para abrir o próximo.", livre(&c, t)));
            }
            subir(world, q, t, n);
            Ok(String::new())
        }
        _ => {
            if let Some((t, n)) = c.caido { return caido(api, world, q, t, n); }
            if let Some((t, ..)) = aqui {
                let ate = livre(&c, t);
                let v: Vec<_> = (1..=ate).rev().map(|n| botao(format!("Andar {n}{}", if torres::e_rei(n) { ": chefe maior" } else { "" }), format!("dungeon/andar/{n}"))).collect();
                return mostrar(q, t.tema().nome, format!("Vinte andares. Em cada um, limpe as salas dos selos para abrir a arena do centro, vença o chefe e suba a escada. Escolha uma carta a cada chefe.\n\nSeu recorde: andar {}. Os baús enchem de novo todo dia.\n\nSe cair, você não perde itens, mas só volta ao mesmo andar com o sacrifício de um ovo ou dragão.", c.dungeons[t.tema]), &v);
            }
            let achadas = conhecidas(world, &c);
            let mut v: Vec<_> = achadas.iter().enumerate().map(|(i, t)| botao(format!("{} ({}, {}): andar {}", t.tema().nome, t.centro[0], t.centro[2], c.dungeons[t.tema]), format!("dungeon/ir/{}", i + 1))).collect();
            v.push(botao("Masmorra do céu (ondas)", "dungeon/masmorra"));
            let todas = tranca(&TORRES).clone();
            let boato = todas.iter().filter(|t| !achadas.contains(t)).min_by(|a, b| { let d = |t: &Torre| (f64::from(t.centro[0]) - pos[0]).hypot(f64::from(t.centro[2]) - pos[2]); d(a).total_cmp(&d(b)) })
                .filter(|_| world.dimension_id() == Some(SUPERFICIE) && zonas::em(pos).is_none())
                .map_or(String::new(), |t| format!("\n\nBoato: viajantes viram uma torre {}.", torres::rumo([pos[0], pos[2]], [t.centro[0].into(), t.centro[2].into()])));
            mostrar(q, "Dungeons", format!("Torres de vinte andares estão espalhadas pelo mundo. Chegue perto de uma para descobri-la.\n\nVocê descobriu {} de {}.{boato}", achadas.len(), todas.len()), &v)
        }
    }
}
fn topo(c: &Conta) -> usize {
    c.caido.map_or(1, |(t, n)| (usize::from(c.dungeons[t.tema]) + 1).max(n).min(ANDARES))
}
fn conhecidas(world: World<'_>, c: &Conta) -> Vec<Torre> {
    ver(world, |d| d.torres.iter().filter(|t| c.torres.contains(&t.chave())).copied().collect()).unwrap_or_default()
}
fn subir(world: World<'_>, q: &Quem<'_>, t: Torre, n: usize) {
    tranca(&MOCHILAS).entry(q.id.clone()).and_modify(|m| if m.torre != t { (m.torre, m.mao, m.ofertas) = (t, Mao::default(), Vec::new()); }).or_insert(Mochila { torre: t, mao: Mao::default(), ofertas: Vec::new(), fora: tique_agora() });
    aplicar(q.corpo, &q.id);
    levar(q.corpo, &t.entrada(n));
    let r = torres::regra(n);
    q.player.send_message(&format!("§6{}, andar {n}§r. Selos: {}. Baús: {}. {}", t.tema().nome, PLANTAS[n - 1].salas.len(), PLANTAS[n - 1].baus.len() + 2, r.aviso()));
    som(world, t.entrada(n).pos, "minecraft:block.portal.travel", 1.6);
}
/// Só operador: abre os andares para si, para conferir um chefe sem subir tudo.
pub(super) fn nivel(world: World<'_>, q: &Quem<'_>, pos: [f64; 3], args: &[&str]) -> Res {
    let n = args.get(2).and_then(|a| a.parse::<u8>().ok()).filter(|n| (1..=20).contains(n)).ok_or("Escolha um andar de 1 a 20.")?;
    let (t, ..) = onde(pos).ok_or("Vá até uma torre.")?;
    mudar(world, |d| { d.conta(&q.id).torre_nivel[t.tema] = n; Ok(format!("Você pode entrar até o andar {n} da {}.", t.tema().nome)) })
}
/// Só operador ou função do servidor: põe ou tira do registro a torre deste lugar.
#[allow(clippy::cast_possible_truncation)]
pub(in crate::reino) fn registrar(world: World<'_>, pos: [f64; 3], sub: &str, args: &[&str]) -> Res {
    let centro = pos.map(|k| k.floor() as i32);
    let texto = match sub {
        "fundar" => {
            let tema = TEMAS.iter().position(|t| Some(&t.chave) == args.get(2)).ok_or("Torres: gelo, sol, forja, necropole.")?;
            mudar(world, |d| {
                d.torres.retain(|t| t.dentro(pos).is_none());
                d.torres.push(Torre { tema, centro });
                Ok(format!("{} registrada em {}, {}.", TEMAS[tema].nome, centro[0], centro[2]))
            })?
        }
        "remover" => mudar(world, |d| {
            let antes = d.torres.len();
            d.torres.retain(|t| t.dentro(pos).is_none());
            if d.torres.len() == antes { Err("Não há torre aqui.".into()) } else { Ok("Torre fora do registro. Os blocos continuam no lugar.".to_string()) }
        })?,
        _ => ver(world, |d| d.torres.iter().map(|t| format!("{} em {}, {}", t.tema().nome, t.centro[0], t.centro[2])).collect::<Vec<_>>().join("\n"))?,
    };
    atualizar(world);
    Ok(if texto.is_empty() { "Nenhuma torre registrada.".into() } else { texto })
}
fn atualizar(world: World<'_>) {
    if let Ok(v) = ver(world, |d| d.torres.clone()) {
        *tranca(&TORRES) = v;
    }
}

pub(super) fn tique(api: &Api, world: World<'_>, tick: u64) {
    if tick % 100 == 0 || tick < 3 {
        atualizar(world);
    }
    girar(world);
    let torres_ = tranca(&TORRES).clone();
    if torres_.is_empty() {
        return;
    }
    tratar_quedas(api, world);
    let mut dentro: Vec<(Torre, usize, Pessoa)> = Vec::new();
    let mut presentes = BTreeSet::new();
    for corpo in api.entities.players(world) {
        api.entities.with_entity(world, corpo, |e| {
            let (Some(id), Some(p), modo) = (api.mobs.uuid(e).map(hex), e.view().map(|v| v.position), api.mobs.game_mode(e)) else { return };
            if modo == Some(3) {
                return;
            }
            if tick % 40 == 0 {
                descobrir(api, world, e, &id, p, &torres_);
            }
            let Some((t, n, _)) = onde(p) else { return };
            presentes.insert(id.clone());
            if tick % 20 == 0 && tranca(&MOCHILAS).contains_key(&id) {
                aplicar(e, &id);
                let cura = tranca(&MOCHILAS).get(&id).map_or(0, |m| u64::from(m.mao[torres::CURA]));
                if tick % 80 < 20 * cura {
                    api.mobs.heal(e, 1.0);
                }
            }
            if n == 0 {
                return;
            }
            let criativo = modo == Some(1);
            // Quem ainda não abriu o andar volta para a porta; ajudar em andar mais baixo pode.
            if !criativo && tick % 10 == 0 {
                let c = conta(world, &id);
                if c.caido.is_some() || livre(&c, t) < n {
                    levar(e, &t.porta());
                    api.mobs.message(e, "Esse andar ainda está fechado para você. Toque a pedra na porta da torre.", false);
                    return;
                }
            }
            let aqui = [p[0] - f64::from(t.centro[0]) - 0.5, p[2] - f64::from(t.centro[2]) - 0.5];
            dentro.push((t, n, Pessoa { id, corpo, p, aqui, criativo }));
        });
    }
    if tick % 20 == 0 {
        let mut soltas = Vec::new();
        tranca(&MOCHILAS).retain(|id, m| {
            if presentes.contains(id) { m.fora = tick; }
            let fica = tick < m.fora + 400;
            if !fica { soltas.push(id.clone()); }
            fica
        });
        for id in soltas {
            por_id(world, &id, |e| { aplicar(e, &id); api.mobs.message(e, "Você se afastou da torre e suas cartas se perderam.", false); });
        }
    }
    for (p, autor, dano) in std::mem::take(&mut *tranca(&EXPLODEM)) {
        api.efeitos.particles(world, "minecraft:explosion", [p[0], p[1] + 0.8, p[2]], [0.5; 3], 0.0, 4);
        som(world, p, "minecraft:entity.generic.explode", 1.3);
        for n in api.entities.entities_in(world, p.map(|k| k - 3.5), p.map(|k| k + 3.5), autor) {
            if api.entities.with_entity(world, n, |e| evento::valor(e.type_id()) > 0 && api.mobs.kind(e).is_none()) == Some(true) {
                arvore::agendar(world, n, autor, "minecraft:player_explosion", dano);
            }
        }
    }
    let mut andares = std::mem::take(&mut *tranca(&ANDARES_VIVOS));
    let mut todos = Vec::new();
    while let Some((t, n, primeiro)) = dentro.pop() {
        let mut gente = vec![primeiro];
        let (mesmos, outros): (Vec<_>, Vec<_>) = dentro.into_iter().partition(|(a, b, _)| *a == t && *b == n);
        dentro = outros;
        gente.extend(mesmos.into_iter().map(|m| m.2));
        // Operador no criativo passeia sem acordar nada.
        if gente.iter().all(|g| g.criativo) {
            continue;
        }
        gente.retain(|g| !g.criativo);
        let i = andares.iter().position(|a| a.torre == t && a.n == n).unwrap_or_else(|| {
            andares.push(Andar::novo(api, world, t, n, gente.len(), tick));
            andares.len() - 1
        });
        andares[i].visto = tick;
        andares[i].conduzir(api, world, tick, &gente);
        todos.append(&mut gente);
    }
    andares.retain_mut(|a| {
        let fica = tick < a.visto + 200;
        if !fica {
            a.limpar(api, world);
        }
        fica
    });
    tranca(&ANDARES_VIVOS).append(&mut andares);
    tratar_riscos(api, world, tick, &todos);
}
fn descobrir(api: &Api, world: World<'_>, e: Entity<'_>, id: &str, p: [f64; 3], torres_: &[Torre]) {
    let Some(t) = torres_.iter().find(|t| (p[0] - f64::from(t.centro[0])).hypot(p[2] - f64::from(t.centro[2])) < 170.0) else { return };
    let chave = t.chave();
    if ver(world, |d| d.contas.get(id).is_some_and(|c| c.torres.contains(&chave))) != Ok(false) {
        return;
    }
    if mudar(world, |d| { d.conta(id).torres.insert(chave); d.creditar(id, 25) }).is_ok() {
        api.mobs.message(e, &format!("§6Você descobriu a {}!§r +25 coroas. Toque a pedra na porta para entrar. Agora ela aparece em /dungeon.", t.tema().nome), false);
        som(world, p, "minecraft:ui.toast.challenge_complete", 1.0);
    }
}
