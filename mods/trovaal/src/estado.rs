//! O que fica salvo em cada dragão: dono, confiança, cor, fome, humor, crescimento e ovo.

const GANHO: u8 = 10;
const SEM_COR: u8 = 255;
const XP_ADULTO: u16 = 900;
const XP_MAXIMO: u16 = 2900;
/// Segundos até o ovo abrir sem ajuda; perto do fogo, um terço disso.
pub const CHOCO: u16 = 900;
/// Segundos entre uma ninhada e outra, e entre uma coleta de sangue e outra.
pub const DESCANSO: u32 = 1200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fase {
    Ovo,
    Filhote,
    Jovem,
    Adulto,
    Anciao,
}

impl Fase {
    pub fn nome(self) -> &'static str {
        ["Ovo", "Filhote", "Jovem", "Adulto", "Ancião"][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Estado {
    /// Quem está ganhando a confiança; vira dono quando ela chega a 100.
    pub dono: Option<[u8; 16]>,
    pub confianca: u8,
    pub sela: bool,
    pub sentado: bool,
    /// Sem cor herdada, ela sai do identificador do dragão.
    pub cor: Option<u8>,
    pub fome: u8,
    pub humor: u8,
    pub xp: u16,
    /// Segundos vividos com dono.
    pub idade: u32,
    /// Segundos que faltam para o ovo abrir; zero depois de nascer.
    pub choco: u16,
    pub cria_em: u32,
    pub sangue_em: u32,
}

/// Selvagem nasce adulto.
impl Default for Estado {
    fn default() -> Self {
        Self { dono: None, confianca: 0, sela: false, sentado: false, cor: None, fome: 70, humor: 70, xp: XP_ADULTO, idade: 0, choco: 0, cria_em: 0, sangue_em: 0 }
    }
}

impl Estado {
    pub fn ovo(dono: Option<[u8; 16]>, cor: Option<u8>, choco: u16) -> Self {
        Self { dono, confianca: if dono.is_some() { 100 } else { 0 }, cor, choco: choco.max(1), xp: 0, ..Self::default() }
    }

    pub fn domado(&self) -> bool {
        self.dono.is_some() && self.confianca >= 100
    }

    pub fn dono_e(&self, uuid: &[u8; 16]) -> bool {
        self.domado() && self.dono.as_ref() == Some(uuid)
    }

    pub fn nivel(&self) -> u16 {
        1 + self.xp / 100
    }

    pub fn fase(&self) -> Fase {
        match self.nivel() {
            _ if self.choco > 0 => Fase::Ovo,
            ..=4 => Fase::Filhote,
            5..=9 => Fase::Jovem,
            10..=24 => Fase::Adulto,
            _ => Fase::Anciao,
        }
    }

    pub fn crescido(&self) -> bool {
        matches!(self.fase(), Fase::Adulto | Fase::Anciao)
    }

    /// Tamanho em relação ao adulto: 0,3 ao nascer, 1 no nível 10 e 1,25 no 30.
    pub fn escala(&self) -> f32 {
        let n = f32::from(self.nivel());
        if n < 10.0 { 0.3 + 0.7 * (n - 1.0) / 9.0 } else { 1.0 + 0.25 * (n - 10.0) / 20.0 }
    }

    /// Multiplica vida e dano: 1 no adulto recém-crescido, 1,8 no nível 30.
    pub fn forca(&self) -> f32 {
        let n = f32::from(self.nivel());
        if n < 10.0 { self.escala() } else { 1.0 + 0.04 * (n - 10.0) }
    }

    pub fn ganhar(&mut self, xp: u16) {
        self.xp = (self.xp + xp).min(XP_MAXIMO);
    }

    pub fn faminto(&self) -> bool {
        self.domado() && self.fome < 15
    }

    /// Outra pessoa alimentando um dragão selvagem recomeça a conta.
    pub fn alimentar(&mut self, uuid: [u8; 16]) {
        if self.domado() {
            // Só aprende comendo com fome, senão bastaria empurrar comida.
            if self.fome <= 90 {
                self.ganhar(30);
            }
            self.fome = (self.fome + 25).min(100);
            self.humor = (self.humor + 5).min(100);
            return;
        }
        if self.dono != Some(uuid) {
            (self.dono, self.confianca) = (Some(uuid), 0);
        }
        self.confianca = (self.confianca + GANHO).min(100);
    }

    pub fn escovar(&mut self) {
        self.humor = (self.humor + 25).min(100);
        self.ganhar(20);
    }

    pub fn pode_criar(&self) -> bool {
        self.domado() && self.crescido() && self.idade >= self.cria_em && self.fome >= 50 && self.humor >= 50
    }

    /// Passa o tempo e diz se o ovo abriu agora. Sem o dono por perto, o dragão não sente falta de nada.
    pub fn viver(&mut self, segundos: u32, com_dono: bool, calor: u32, em_casa: bool) -> bool {
        if self.choco > 0 {
            let passou = u16::try_from(segundos.saturating_mul(calor)).unwrap_or(u16::MAX);
            self.choco = self.choco.saturating_sub(passou);
            return self.choco == 0;
        }
        if !self.domado() || !com_dono {
            return false;
        }
        let antes = self.idade;
        self.idade = antes.saturating_add(segundos);
        let vezes = |cada: u32| u8::try_from(self.idade / cada - antes / cada).unwrap_or(u8::MAX);
        let (fome, humor, aula) = (vezes(if em_casa { 90 } else { 45 }), vezes(if em_casa { 30 } else { 60 }), vezes(15));
        if self.fome >= 40 && self.humor >= 40 {
            self.ganhar(5 * u16::from(aula));
        }
        self.fome = self.fome.saturating_sub(fome);
        self.humor = if em_casa { self.humor.saturating_add(humor).min(100) } else { self.humor.saturating_sub(humor) };
        false
    }

    pub fn gravar(&self) -> Vec<u8> {
        let mut b = vec![2, self.confianca, u8::from(self.sela) | u8::from(self.sentado) << 1, self.cor.unwrap_or(SEM_COR), self.fome, self.humor];
        b.extend(self.xp.to_le_bytes());
        b.extend(self.choco.to_le_bytes());
        for n in [self.idade, self.cria_em, self.sangue_em] {
            b.extend(n.to_le_bytes());
        }
        b.extend(self.dono.iter().flatten());
        b
    }

    pub fn ler(b: &[u8]) -> Self {
        let marcas = |confianca: u8, m: u8, dono: &[u8]| Self { dono: dono.try_into().ok(), confianca: confianca.min(100), sela: m & 1 != 0, sentado: m & 2 != 0, ..Self::default() };
        match b {
            [1, confianca, m, dono @ ..] => marcas(*confianca, *m, dono), // dragões de antes do crescimento: adultos
            [2, confianca, m, cor, fome, humor, x0, x1, c0, c1, resto @ ..] if resto.len() >= 12 => {
                let n = |i: usize| u32::from_le_bytes([resto[i], resto[i + 1], resto[i + 2], resto[i + 3]]);
                Self {
                    cor: (*cor != SEM_COR).then_some(*cor),
                    fome: (*fome).min(100),
                    humor: (*humor).min(100),
                    xp: u16::from_le_bytes([*x0, *x1]).min(XP_MAXIMO),
                    choco: u16::from_le_bytes([*c0, *c1]),
                    idade: n(0),
                    cria_em: n(4),
                    sangue_em: n(8),
                    ..marcas(*confianca, *m, &resto[12..])
                }
            }
            _ => Self::default(),
        }
    }
}

/// Cor do filhote: quase sempre a de um dos pais, às vezes uma surpresa.
pub fn herdar(mae: u8, pai: u8, cores: u8, sorteio: u8) -> u8 {
    match sorteio % 100 {
        0..45 => mae,
        45..90 => pai,
        n => n % cores.max(1),
    }
}

#[test]
fn domar_salvar_e_ler() {
    let (a, b) = ([1; 16], [2; 16]);
    let mut e = Estado::default();
    (0..9).for_each(|_| e.alimentar(a));
    assert!(!e.domado() && e.confianca == 90);
    e.alimentar(b);
    assert_eq!((e.dono, e.confianca), (Some(b), 10));
    (0..12).for_each(|_| e.alimentar(b));
    e.alimentar(a); // já domado: não troca de dono
    assert!(e.dono_e(&b) && !e.dono_e(&a));
    (e.sela, e.cor, e.idade, e.cria_em, e.sangue_em) = (true, Some(3), 70_000, 71_000, 9);
    assert_eq!(Estado::ler(&e.gravar()), e);
    assert_eq!(Estado::ler(b""), Estado::default());
    assert_eq!(Estado::ler(&Estado::default().gravar()), Estado::default());
    let mut antigo = vec![1, 100, 1];
    antigo.extend([7; 16]);
    let antigo = Estado::ler(&antigo);
    assert!(antigo.dono_e(&[7; 16]) && antigo.sela && antigo.fase() == Fase::Adulto);
}

#[test]
fn do_ovo_ao_anciao() {
    let mut e = Estado::ovo(Some([1; 16]), Some(2), CHOCO);
    assert_eq!(e.fase(), Fase::Ovo);
    assert!(!e.viver(60, true, 1, false) && !e.viver(200, true, 3, false));
    assert!(e.viver(100, true, 3, false) && !e.viver(5, true, 3, false)); // 60 + 600 + 300 passam de 900, e só nasce uma vez
    assert_eq!((e.fase(), e.nivel()), (Fase::Filhote, 1));
    assert!(e.escala() < 0.31 && !e.pode_criar());
    let fome = e.fome;
    e.viver(3600, false, 1, false);
    assert_eq!(e.fome, fome, "sem o dono, o tempo não pesa");
    let (mut dentro, mut fora) = (e.clone(), e.clone());
    dentro.viver(900, true, 5, true);
    fora.viver(900, true, 1, false);
    assert!(dentro.fome == fome - 10 && fora.fome == fome - 20 && dentro.humor > fora.humor, "em casa cansa menos");
    for _ in 0..2000 {
        e.viver(15, true, 1, false);
        if e.fome < 60 {
            e.alimentar([1; 16]);
        }
        if e.humor < 60 {
            e.escovar();
        }
    }
    assert_eq!((e.fase(), e.nivel()), (Fase::Anciao, 30));
    assert!(e.pode_criar() && (e.forca() - 1.8).abs() < 0.01);
    (0..500).for_each(|_| _ = e.viver(60, true, 1, false));
    assert!(e.faminto() && !e.pode_criar(), "abandonado passa fome, mas não morre");
    assert!((0..=255).all(|s| herdar(1, 2, 4, s) < 4));
}
