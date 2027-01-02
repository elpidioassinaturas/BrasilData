//! As áreas úmidas do Global Lakes and Wetlands Database v2 (GLWD v2): o tipo que mais ocupa em cada
//! célula de 15″ (cerca de 500 m), entre 33 tipos de lago, rio e área úmida, por volta de 1984 a 2020.
//!
//! Os arquivos do Figshare são ZIPs de quase 1 GB, que não se leem por janela: o plugin lê o recorte do
//! Brasil em COG de uma release de dados do repositório (`scripts/glwd_areas_umidas.py`).

use crate::PREFIXO;
use crate::cog_global::Arquivo;

/// A release de dados com os arquivos.
pub const BASE: &str = "https://github.com/elpidioassinaturas/BrasilData/releases/download/dados-glwd-v2/";

/// O lado da célula, em graus (15″).
const GRAUS: f64 = 1.0 / 240.0;

/// As visões reduzidas dos arquivos, de dois em dois.
const PIRAMIDES: i32 = 5;

/// A caixa dos arquivos: [oeste, sul, leste, norte], em graus.
const CAIXA: [f64; 4] = [-74.05, -34.0, -28.75, 5.35];

/// O começo e o fim do nome das camadas.
const COMECO: &str = "Áreas úmidas, ";
const FIM: &str = " (GLWD v2)";

/// Os códigos das classes; o 0 é a terra seca, que fica sem cor.
pub const FAIXA: (f64, f64) = (1.0, 33.0);

pub const CITACAO: &str = "Lehner, B. et al. (2025), Mapping the world's inland surface waters: an upgrade to the Global Lakes and Wetlands Database (GLWD v2), Earth System Science Data 17, 2277–2329, doi:10.5194/essd-17-2277-2025. Dados: doi:10.6084/m9.figshare.28519994, recorte do Brasil pelo BrasilData";

pub const LICENCA: &str = "CC BY 4.0";

/// Quais células têm cor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Celulas {
    /// As que têm mais da metade coberta por área úmida.
    Maioria,
    /// As que têm alguma área úmida, por menor que seja.
    Qualquer,
}

impl Celulas {
    pub const TODAS: [Celulas; 2] = [Celulas::Maioria, Celulas::Qualquer];

    pub fn ler(t: &str) -> Option<Celulas> {
        let t = t.trim().to_lowercase();
        Self::TODAS.into_iter().find(|c| c.valor() == t)
    }

    pub fn valor(self) -> &'static str {
        match self {
            Celulas::Maioria => "mais-de-50",
            Celulas::Qualquer => "qualquer",
        }
    }

    fn nome(self) -> &'static str {
        match self {
            Celulas::Maioria => "mais de 50% da célula",
            Celulas::Qualquer => "qualquer parte da célula",
        }
    }

    pub fn arquivo(self) -> Arquivo {
        let qual = match self {
            Celulas::Maioria => "mais_de_50",
            Celulas::Qualquer => "qualquer",
        };
        Arquivo { url: format!("{BASE}glwd_v2_brasil_{qual}.tif"), graus: GRAUS, piramides: PIRAMIDES }
    }

    pub fn camada(self) -> String {
        format!("{PREFIXO}{COMECO}{}{FIM}", self.nome())
    }

    pub fn janela_nome(self, k: i32) -> String {
        format!("{PREFIXO}GLWD v2 (janela) {} {k}", self.valor())
    }
}

/// A célula da visão `k` dos arquivos, em texto: "15″ (cerca de 500 m)".
pub fn celula_do_nivel(k: i32) -> String {
    let vezes = 1 << k.clamp(0, PIRAMIDES);
    format!("{}″ (cerca de {} m)", 15 * vezes, (463.8 * f64::from(vezes) / 100.0).round() * 100.0)
}

/// A visão que se lê para a área `c` numa grade de `celula` metros (as duas opções têm as mesmas).
pub fn nivel(c: [f64; 4], celula: f64) -> i32 {
    let a = Celulas::Maioria.arquivo();
    a.nivel_que_cabe(c, a.nivel(celula, (c[1] + c[3]) / 2.0)).unwrap_or(PIRAMIDES)
}

/// Se a área `c` passa da caixa dos arquivos.
pub fn passa_do_arquivo(c: [f64; 4]) -> bool {
    c[0] < CAIXA[0] || c[1] < CAIXA[1] || c[2] > CAIXA[2] || c[3] > CAIXA[3]
}

/// O recorte de uma camada do GLWD: a do raster, com o prefixo, ou a das classes, sem ele.
pub fn da_camada(nome: &str) -> Option<Celulas> {
    let meio = nome.strip_prefix(PREFIXO).unwrap_or(nome).strip_prefix(COMECO)?.strip_suffix(FIM)?;
    Celulas::TODAS.into_iter().find(|c| c.nome() == meio)
}

/// As classes: o código, o nome e a cor.
pub const CLASSES: [(u8, &str, &str); 33] = [
    (1, "Lago de água doce", "#1f5fd0"),
    (2, "Lago salino", "#7f8fe0"),
    (3, "Reservatório", "#0b2f80"),
    (4, "Grande rio", "#2f8be6"),
    (5, "Grande rio, no estuário", "#59b4f0"),
    (6, "Outra água permanente", "#8cc8f5"),
    (7, "Pequenos cursos d'água", "#b9c6d3"),
    (8, "Beira de lago, com floresta", "#00796b"),
    (9, "Beira de lago, sem floresta", "#6cc5b6"),
    (10, "Várzea, inundação regular, com floresta", "#0f5c2e"),
    (11, "Várzea, inundação regular, sem floresta", "#b5b81f"),
    (12, "Várzea, inundação sazonal, com floresta", "#35a04a"),
    (13, "Várzea, inundação sazonal, sem floresta", "#e3dc55"),
    (14, "Várzea, solo encharcado, com floresta", "#94d07a"),
    (15, "Várzea, solo encharcado, sem floresta", "#f2edaa"),
    (16, "Brejo, inundação regular, com floresta", "#7a3b12"),
    (17, "Brejo, inundação regular, sem floresta", "#e0701a"),
    (18, "Brejo, solo encharcado, com floresta", "#b98250"),
    (19, "Brejo, solo encharcado, sem floresta", "#f7b66b"),
    (20, "Área úmida efêmera, com floresta", "#8d8d6a"),
    (21, "Área úmida efêmera, sem floresta", "#cfcba6"),
    (22, "Turfeira ártica ou boreal, com floresta", "#555555"),
    (23, "Turfeira ártica ou boreal, sem floresta", "#888888"),
    (24, "Turfeira temperada, com floresta", "#5d4a66"),
    (25, "Turfeira temperada, sem floresta", "#a08cab"),
    (26, "Turfeira tropical, com floresta", "#6a1b9a"),
    (27, "Turfeira tropical, sem floresta", "#c07fe0"),
    (28, "Manguezal", "#d81b60"),
    (29, "Marisma", "#f48fb1"),
    (30, "Delta de grande rio", "#ff5252"),
    (31, "Outra área úmida costeira", "#a3153f"),
    (32, "Salina ou área úmida salobra", "#e6b8c8"),
    (33, "Arrozal", "#00c8c8"),
];

/// A chave dos códigos, para o aviso.
pub fn chave() -> String {
    CLASSES.iter().map(|(v, n, _)| format!("{v} {}", n.to_lowercase())).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_opcao_tem_o_arquivo_e_o_nome() {
        for c in Celulas::TODAS {
            assert_eq!(Celulas::ler(c.valor()), Some(c));
            assert_eq!(da_camada(&c.camada()), Some(c));
            assert_eq!(da_camada(c.camada().trim_start_matches(PREFIXO)), Some(c));
            assert!(c.arquivo().url.starts_with("https://github.com/elpidioassinaturas/BrasilData/releases/download/dados-glwd-v2/"));
        }
        assert_ne!(Celulas::Maioria.arquivo().url, Celulas::Qualquer.arquivo().url);
        assert_eq!(da_camada("BrasilData: Áreas úmidas"), None);
        assert_eq!(Celulas::ler("50"), None);
    }

    #[test]
    fn as_classes_seguem_os_codigos() {
        for (i, (v, nome, cor)) in CLASSES.iter().enumerate() {
            assert_eq!(usize::from(*v), i + 1);
            assert!(cor.len() == 7 && cor.starts_with('#'), "{nome}");
            assert_eq!(CLASSES.iter().filter(|c| c.2 == *cor || c.1 == *nome).count(), 1, "{nome}");
        }
        assert_eq!(FAIXA.1, CLASSES.len() as f64);
    }

    #[test]
    fn minas_cabe_na_celula_do_dado_e_o_brasil_numa_visao() {
        let a = Celulas::Maioria.arquivo();
        assert_eq!(a.nivel_que_cabe([-51.05, -22.93, -39.85, -14.23], 0), Some(0));
        let brasil = [-74.0, -33.76, -28.8, 5.3];
        assert_eq!(a.nivel_que_cabe(brasil, 0), Some(1));
        assert_eq!((nivel([-51.05, -22.93, -39.85, -14.23], 250.0), nivel(brasil, 250.0), nivel(brasil, 500.0)), (0, 1, 1));
        assert_eq!(celula_do_nivel(0), "15″ (cerca de 500 m)");
        assert_eq!(celula_do_nivel(1), "30″ (cerca de 900 m)");
        assert!(!passa_do_arquivo(brasil) && passa_do_arquivo([-58.0, -35.0, -57.0, -33.0]));
    }
}
