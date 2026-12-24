//! O que fica salvo em cada Trovaal: versão, dono, confiança, sela e se está sentado.

const GANHO: u8 = 10;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Estado {
    /// Quem está ganhando a confiança; vira dono quando ela chega a 100.
    pub dono: Option<[u8; 16]>,
    pub confianca: u8,
    pub sela: bool,
    pub sentado: bool,
}

impl Estado {
    pub fn domado(&self) -> bool {
        self.dono.is_some() && self.confianca >= 100
    }

    pub fn dono_e(&self, uuid: &[u8; 16]) -> bool {
        self.domado() && self.dono.as_ref() == Some(uuid)
    }

    /// Outra pessoa alimentando um dragão selvagem recomeça a conta.
    pub fn alimentar(&mut self, uuid: [u8; 16]) {
        if self.domado() {
            return;
        }
        if self.dono != Some(uuid) {
            (self.dono, self.confianca) = (Some(uuid), 0);
        }
        self.confianca = (self.confianca + GANHO).min(100);
    }

    pub fn gravar(&self) -> Vec<u8> {
        let mut b = vec![1, self.confianca, u8::from(self.sela) | u8::from(self.sentado) << 1];
        b.extend(self.dono.iter().flatten());
        b
    }

    pub fn ler(b: &[u8]) -> Self {
        let [1, confianca, marcas, dono @ ..] = b else { return Self::default() };
        Self { dono: dono.try_into().ok(), confianca: (*confianca).min(100), sela: marcas & 1 != 0, sentado: marcas & 2 != 0 }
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
    e.sela = true;
    assert_eq!(Estado::ler(&e.gravar()), e);
    assert_eq!(Estado::ler(b""), Estado::default());
    assert_eq!(Estado::ler(&Estado::default().gravar()), Estado::default());
}
