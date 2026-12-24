//! A Coroa Partida: a história de Eldravar. É opcional, e o que a pessoa já fez antes conta.

pub enum Passo {
    /// Algo feito num lugar do reino, com o nome gravado em `Conta::marcos`.
    Marco(&'static str),
    /// Estar montado num dragão, nesta altura ou acima.
    Voando(f64),
    Reliquias(usize),
}

pub struct Capitulo {
    pub titulo: &'static str,
    pub texto: &'static str,
    pub objetivo: &'static str,
    pub passo: Passo,
    /// Lugar público onde o capítulo acontece; vazio quando pode ser em qualquer canto.
    pub onde: &'static str,
    pub premio: u64,
    pub fim: &'static str,
}

macro_rules! cap {
    ($titulo:literal, $texto:literal, $objetivo:literal, $passo:expr, $onde:literal, $premio:literal, $fim:literal) => {
        Capitulo { titulo: $titulo, texto: $texto, objetivo: $objetivo, passo: $passo, onde: $onde, premio: $premio, fim: $fim }
    };
}

pub static CAPITULOS: [Capitulo; 10] = [
    cap!("O Chamado", "Você chega a Pedralva numa manhã sem vento. Os dragões pararam de cantar há três noites, e ninguém na capital quer dizer por quê. Um velho no porto aponta para os livros: toda resposta de Eldravar começa pela Fundação.", "Leia o livro A Fundação, perto da chegada de Pedralva.", Passo::Marco("livro-1"), "spawn", 10, "O livro fala em três casas e uma ilha. Mas uma página foi arrancada: a que contava por que a tempestade começou."),
    cap!("Um Nome na Cidade", "Ninguém conta segredos a estranhos. O mestre do quadro de missões é direto: primeiro ajude a cidade, depois faça perguntas.", "Entregue uma missão do dia.", Passo::Marco("missao-entregar"), "spawn", 10, "O mestre baixa a voz. A página arrancada falava da rainha Elira e da Coroa dos Quatro Ventos, que unia pessoas e dragões por promessa, nunca por corrente."),
    cap!("O Caco de Gelo", "Morvan, irmão da rainha, queria mandar nos dragões à força. Na briga dos dois a coroa se partiu, e o céu se partiu junto. O primeiro caco foi levado para o norte gelado.", "Receba a bênção no altar de Norvendal.", Passo::Marco("bencao-norvendal"), "norvendal", 15, "O altar esfria sua mão e mostra uma lembrança: Elira chorando ao lado de um dragão acorrentado."),
    cap!("O Caco de Sol", "O segundo caco cruzou o mar até Solmar, onde um dragão ferido trocou o próprio fogo por água.", "Receba a bênção no altar de Solmar.", Passo::Marco("bencao-solmar"), "solmar", 15, "No calor do altar você ouve a voz de Morvan: ele não morreu. Virou sombra, e sombra precisa de céu para voltar."),
    cap!("O Caco de Brasa", "O último caco dorme em Brasmonte, sobre a rocha que nunca esfriou.", "Receba a bênção no altar de Brasmonte.", Passo::Marco("bencao-brasmonte"), "brasmonte", 15, "Os três cacos respondem ao seu toque. Falta quem jure de novo a promessa de Elira."),
    cap!("A Palavra de um Rei", "Uma promessa entre reinos precisa de um rei que a escute. Escolha o trono que quiser e fale com quem se senta nele.", "Converse com o rei de qualquer um dos três reinos.", Passo::Marco("fala-rei"), "", 10, "O rei fica em silêncio por um tempo. Depois diz: nenhum de nós pode jurar. Só quem tem a confiança de um dragão."),
    cap!("Sem Correntes", "Elira nunca montou um dragão que não quisesse ser montado. Encontre o seu, ofereça a comida de que ele gosta e espere.", "Monte num dragão que confie em você.", Passo::Voando(-1000.0), "", 30, "O dragão baixa a cabeça. Por um instante você enxerga pelos olhos dele, e o mundo é muito maior."),
    cap!("Acima das Nuvens", "A sombra de Morvan se esconde onde ninguém olha. Suba até o ar ficar frio e veja o que restou do céu partido.", "Voe num dragão até a altura 200.", Passo::Voando(200.0), "", 25, "Lá em cima há uma rachadura escura atravessando o azul. Algo do outro lado percebe você."),
    cap!("As Cinzas dos Fundadores", "Para fechar a rachadura é preciso o que sobrou de quem a viu nascer. Oito vasos em Pedralva guardam as cinzas dos fundadores.", "Encontre quatro das oito relíquias de Pedralva.", Passo::Reliquias(4), "spawn", 25, "As cinzas brilham quando ficam juntas. Metade da coroa já lembra a forma que tinha."),
    cap!("A Coroa Inteira", "Quatro relíquias ainda faltam. Quando a última acordar, a coroa vai escolher a quem pertence.", "Encontre as oito relíquias de Pedralva.", Passo::Reliquias(8), "spawn", 60, "A coroa se fecha, e não procura uma cabeça: ela se desfaz em luz sobre todos os dragões de Eldravar. Longe dali, no alto, Morvan abre os olhos. A história continua no céu."),
];

#[test]
fn capitulos_completos() {
    for (i, c) in CAPITULOS.iter().enumerate() {
        assert!(c.premio > 0 && !c.objetivo.is_empty() && !c.fim.is_empty() && !c.texto.contains('\u{2014}'), "{}", c.titulo);
        assert!(CAPITULOS[..i].iter().all(|a| a.titulo != c.titulo));
    }
}
