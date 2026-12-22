//! Leitura de um Parquet remoto por faixas de bytes, com filtro de linhas.
//!
//! O `layer.addUrl` com `fields` lê só as colunas pedidas, mas traz as linhas do país inteiro: não
//! serve para os microdados (dezenas de milhões de linhas). Aqui o rodapé diz onde está cada
//! coluna de cada grupo de linhas, só os grupos que interessam são pedidos (pelo mínimo e máximo
//! da chave), e a conta é feita na hora, sem guardar as linhas.
//!
//! Decodificar cabe numa ferramenta do plugin (30 bilhões de instruções), não num comando (500
//! milhões); e só o comando usa a rede. Então a ferramenta diz as faixas ([`Arquivo::faixas`]), o
//! comando as baixa e a ferramenta as lê: ver [`crate::consulta`].
//!
//! O crate `parquet` decodifica as páginas. O cabeçalho delas e a descompressão são daqui: o crate
//! só descomprime Zstandard pela biblioteca em C, e o `ruzstd` é Rust puro.

use bytes::Bytes;
use parquet::basic::{Compression, Encoding};
use parquet::column::page::{Page, PageMetadata, PageReader};
use parquet::column::reader::{ColumnReader, get_column_reader};
use parquet::errors::ParquetError;
use parquet::file::metadata::{ParquetMetaData, ParquetMetaDataReader};
use parquet::file::statistics::Statistics;
use std::collections::BTreeMap;
use std::io::Read;

/// O tamanho de cada pedido (o limite do `host.fetch` sem `maxBytes`).
pub const PEDIDO: u64 = 2 * 1024 * 1024;

/// O começo de cada faixa baixada e os bytes dela.
pub type Faixas = BTreeMap<u64, Vec<u8>>;

pub struct Arquivo {
    faixas: Faixas,
    meta: ParquetMetaData,
}

/// O fim de um arquivo, já com o rodapé inteiro, ou de quantos bytes ele precisa.
pub enum Rodape {
    Lido(Box<Arquivo>),
    Falta(u64),
}

/// O mínimo e o máximo de uma coluna num grupo de linhas.
pub enum Limites<'a> {
    Numero(f64, f64),
    Texto(&'a [u8], &'a [u8]),
}

fn erro(e: impl std::fmt::Display) -> String {
    format!("Parquet: {e}")
}

impl Arquivo {
    /// O arquivo pelos últimos bytes dele (`fim`) e pelas faixas já baixadas.
    pub fn abrir(fim: &[u8], faixas: Faixas) -> Result<Rodape, String> {
        let n = fim.len();
        if n < 12 || &fim[n - 4..] != b"PAR1" {
            return Err("o endereço não respondeu um arquivo Parquet".into());
        }
        let rodape = u32::from_le_bytes(fim[n - 8..n - 4].try_into().unwrap()) as usize;
        if rodape + 8 > n {
            if rodape as u64 + 8 > PEDIDO {
                return Err(format!("o rodapé do arquivo é grande demais ({rodape} bytes)"));
            }
            return Ok(Rodape::Falta(rodape as u64 + 8));
        }
        let meta = ParquetMetaDataReader::decode_metadata(&fim[n - 8 - rodape..n - 8]).map_err(erro)?;
        Ok(Rodape::Lido(Box::new(Arquivo { faixas, meta })))
    }

    /// As faixas (primeiro e último byte) das colunas nos grupos, em pedaços de até [`PEDIDO`].
    pub fn faixas(&self, grupos: &[usize], colunas: &[&str]) -> Result<Vec<(u64, u64)>, String> {
        let mut out = Vec::new();
        for g in grupos {
            for c in colunas {
                let (inicio, tamanho) = self.meta.row_group(*g).column(self.coluna(c)?).byte_range();
                let fim = inicio + tamanho;
                out.extend((inicio..fim).step_by(PEDIDO as usize).map(|a| (a, (a + PEDIDO).min(fim) - 1)));
            }
        }
        Ok(out)
    }

    pub fn grupos(&self) -> usize {
        self.meta.num_row_groups()
    }

    fn coluna(&self, nome: &str) -> Result<usize, String> {
        let esquema = self.meta.file_metadata().schema_descr();
        (0..esquema.num_columns())
            .find(|i| esquema.column(*i).path().string() == nome)
            .ok_or_else(|| format!("o arquivo não tem a coluna {nome}"))
    }

    /// Os grupos de linhas em que `serve` aceita o mínimo e o máximo da coluna. Um grupo sem essa
    /// estatística entra: ele pode ter o que se procura.
    pub fn grupos_com(&self, coluna: &str, serve: impl Fn(Limites) -> bool) -> Result<Vec<usize>, String> {
        let c = self.coluna(coluna)?;
        Ok((0..self.grupos())
            .filter(|g| match self.meta.row_group(*g).column(c).statistics() {
                Some(Statistics::Int32(s)) => match (s.min_opt(), s.max_opt()) {
                    (Some(a), Some(b)) => serve(Limites::Numero(*a as f64, *b as f64)),
                    _ => true,
                },
                Some(Statistics::Int64(s)) => match (s.min_opt(), s.max_opt()) {
                    (Some(a), Some(b)) => serve(Limites::Numero(*a as f64, *b as f64)),
                    _ => true,
                },
                Some(Statistics::ByteArray(s)) => match (s.min_opt(), s.max_opt()) {
                    (Some(a), Some(b)) => serve(Limites::Texto(a.data(), b.data())),
                    _ => true,
                },
                _ => true,
            })
            .collect())
    }

    /// Os valores de uma coluna num grupo de linhas, um por linha; `NaN` onde não há valor. O texto
    /// passa por `do_texto` (ver [`numero`]).
    pub fn valores(&self, grupo: usize, coluna: &str, do_texto: fn(&[u8]) -> f64) -> Result<Vec<f64>, String> {
        let c = self.coluna(coluna)?;
        let g = self.meta.row_group(grupo);
        let m = g.column(c);
        let descr = m.column_descr_ptr();
        if descr.max_rep_level() > 0 || descr.max_def_level() > 1 {
            return Err(format!("a coluna {coluna} tem listas ou estruturas"));
        }
        let (inicio, tamanho) = m.byte_range();
        let mut dados = Vec::with_capacity(tamanho as usize);
        while (dados.len() as u64) < tamanho {
            let parte = self.faixas.get(&(inicio + dados.len() as u64)).filter(|p| !p.is_empty());
            dados.extend_from_slice(parte.ok_or_else(|| format!("faltam bytes da coluna {coluna}"))?);
        }
        if dados.len() as u64 != tamanho {
            return Err(format!("a coluna {coluna} veio com {} bytes de {tamanho}", dados.len()));
        }
        let linhas = g.num_rows() as usize;
        let opcional = descr.max_def_level() == 1;
        let paginas = Paginas { dados: Bytes::from(dados), pos: 0, compressao: m.compression(), faltam: m.num_values() };
        let mut out = Vec::with_capacity(linhas);
        macro_rules! ler {
            ($r:expr, $f:expr) => {{
                let mut r = $r;
                let (mut niveis, mut lidos) = (Vec::new(), Vec::new());
                while out.len() < linhas {
                    niveis.clear();
                    lidos.clear();
                    let (registros, _, _) = r.read_records(65_536, opcional.then_some(&mut niveis), None, &mut lidos).map_err(erro)?;
                    if registros == 0 {
                        break;
                    }
                    let mut it = lidos.iter().map($f);
                    if opcional {
                        out.extend(niveis.iter().map(|n| if *n == 1 { it.next().unwrap_or(f64::NAN) } else { f64::NAN }));
                    } else {
                        out.extend(it);
                    }
                }
            }};
        }
        match get_column_reader(descr.clone(), Box::new(paginas)) {
            ColumnReader::Int32ColumnReader(r) => ler!(r, |v| *v as f64),
            ColumnReader::Int64ColumnReader(r) => ler!(r, |v| *v as f64),
            ColumnReader::FloatColumnReader(r) => ler!(r, |v| *v as f64),
            ColumnReader::DoubleColumnReader(r) => ler!(r, |v| *v),
            ColumnReader::BoolColumnReader(r) => ler!(r, |v| f64::from(u8::from(*v))),
            ColumnReader::ByteArrayColumnReader(r) => ler!(r, |v| do_texto(v.data())),
            _ => return Err(format!("a coluna {coluna} é de um tipo que o plugin não lê ({:?})", descr.physical_type())),
        }
        if out.len() != linhas {
            return Err(format!("a coluna {coluna} veio com {} linhas de {linhas}", out.len()));
        }
        Ok(out)
    }
}

/// O número escrito num texto; `NaN` se não for um.
pub fn numero(t: &[u8]) -> f64 {
    // Os códigos são inteiros curtos, e são milhões deles.
    if !t.is_empty() && t.len() <= 9 && t.iter().all(u8::is_ascii_digit) {
        return f64::from(t.iter().fold(0u32, |n, b| n * 10 + u32::from(b - b'0')));
    }
    std::str::from_utf8(t).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(f64::NAN)
}

/// As páginas de uma coluna já baixada, descomprimidas.
struct Paginas {
    dados: Bytes,
    pos: usize,
    compressao: Compression,
    /// Quantos valores ainda não saíram: depois do último pode haver enchimento.
    faltam: i64,
}

impl Paginas {
    fn descomprimir(&self, dados: &[u8], tamanho: usize) -> Result<Bytes, ParquetError> {
        let ruim = |e: String| ParquetError::General(e);
        let mut out = Vec::new();
        match self.compressao {
            Compression::UNCOMPRESSED => out.extend_from_slice(dados),
            // Uma página sem valores (todos nulos) pode vir vazia.
            _ if tamanho == 0 => {}
            Compression::SNAPPY => {
                out = snap::raw::Decoder::new().decompress_vec(dados).map_err(|e| ruim(e.to_string()))?;
            }
            Compression::ZSTD(_) => {
                out.reserve(tamanho);
                let mut resto = dados;
                // Uma página pode ter mais de um quadro.
                while !resto.is_empty() {
                    let mut d = ruzstd::decoding::StreamingDecoder::new(&mut resto).map_err(|e| ruim(e.to_string()))?;
                    d.read_to_end(&mut out).map_err(|e| ruim(e.to_string()))?;
                }
            }
            outra => return Err(ruim(format!("a compressão {outra:?} não é lida pelo plugin"))),
        }
        if out.len() != tamanho {
            return Err(ruim(format!("a página tem {} bytes, e não {tamanho}", out.len())));
        }
        Ok(Bytes::from(out))
    }
}

impl PageReader for Paginas {
    fn get_next_page(&mut self) -> Result<Option<Page>, ParquetError> {
        while self.faltam > 0 && self.pos < self.dados.len() {
            let (cab, n) = Cabecalho::ler(&self.dados[self.pos..])
                .ok_or_else(|| ParquetError::General("o cabeçalho de uma página está corrompido".into()))?;
            let inicio = self.pos + n;
            let fim = inicio + cab.comprimido;
            if fim > self.dados.len() {
                return Err(ParquetError::EOF("a última página está cortada".into()));
            }
            self.pos = fim;
            let corpo = self.dados.slice(inicio..fim);
            match cab.tipo {
                0 => {
                    self.faltam -= i64::from(cab.valores);
                    return Ok(Some(Page::DataPage {
                        buf: self.descomprimir(&corpo, cab.tamanho)?,
                        num_values: cab.valores,
                        encoding: codificacao(cab.codificacao)?,
                        def_level_encoding: codificacao(cab.niveis_def)?,
                        rep_level_encoding: codificacao(cab.niveis_rep)?,
                        statistics: None,
                    }));
                }
                2 => {
                    return Ok(Some(Page::DictionaryPage {
                        buf: self.descomprimir(&corpo, cab.tamanho)?,
                        num_values: cab.valores,
                        encoding: codificacao(cab.codificacao)?,
                        is_sorted: false,
                    }));
                }
                3 => {
                    self.faltam -= i64::from(cab.valores);
                    // Na versão 2, os níveis vêm antes dos valores e nunca são comprimidos.
                    let niveis = (cab.bytes_def + cab.bytes_rep) as usize;
                    if niveis > corpo.len() || niveis > cab.tamanho {
                        return Err(ParquetError::General("os níveis de uma página estão corrompidos".into()));
                    }
                    let buf = if cab.v2_comprimida {
                        let mut b = corpo[..niveis].to_vec();
                        b.extend_from_slice(&self.descomprimir(&corpo[niveis..], cab.tamanho - niveis)?);
                        Bytes::from(b)
                    } else {
                        corpo
                    };
                    return Ok(Some(Page::DataPageV2 {
                        buf,
                        num_values: cab.valores,
                        encoding: codificacao(cab.codificacao)?,
                        num_nulls: cab.nulos,
                        num_rows: cab.linhas,
                        def_levels_byte_len: cab.bytes_def,
                        rep_levels_byte_len: cab.bytes_rep,
                        is_compressed: false,
                        statistics: None,
                    }));
                }
                // Uma página de índice, ou de um tipo novo: pula.
                _ => {}
            }
        }
        Ok(None)
    }

    // O leitor de colunas só as usa para pular linhas, o que não se faz aqui.
    fn peek_next_page(&mut self) -> Result<Option<PageMetadata>, ParquetError> {
        Err(ParquetError::NYI("pular páginas".into()))
    }

    fn skip_next_page(&mut self) -> Result<(), ParquetError> {
        Err(ParquetError::NYI("pular páginas".into()))
    }
}

impl Iterator for Paginas {
    type Item = Result<Page, ParquetError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.get_next_page().transpose()
    }
}

fn codificacao(n: i32) -> Result<Encoding, ParquetError> {
    Ok(match n {
        0 => Encoding::PLAIN,
        2 => Encoding::PLAIN_DICTIONARY,
        3 => Encoding::RLE,
        #[allow(deprecated)]
        4 => Encoding::BIT_PACKED,
        5 => Encoding::DELTA_BINARY_PACKED,
        6 => Encoding::DELTA_LENGTH_BYTE_ARRAY,
        7 => Encoding::DELTA_BYTE_ARRAY,
        8 => Encoding::RLE_DICTIONARY,
        9 => Encoding::BYTE_STREAM_SPLIT,
        _ => return Err(ParquetError::General(format!("codificação {n} desconhecida"))),
    })
}

/// O cabeçalho de uma página (`PageHeader`), do Thrift compacto.
#[derive(Default, Debug)]
struct Cabecalho {
    tipo: i32,
    tamanho: usize,
    comprimido: usize,
    valores: u32,
    codificacao: i32,
    niveis_def: i32,
    niveis_rep: i32,
    nulos: u32,
    linhas: u32,
    bytes_def: u32,
    bytes_rep: u32,
    v2_comprimida: bool,
}

impl Cabecalho {
    /// O cabeçalho no começo de `b` e quantos bytes ele ocupa.
    fn ler(b: &[u8]) -> Option<(Cabecalho, usize)> {
        let mut t = Thrift { b, pos: 0 };
        let mut c = Cabecalho { v2_comprimida: true, ..Default::default() };
        let mut campo = 0;
        while let Some(tipo) = t.campo(&mut campo)? {
            match campo {
                1 => c.tipo = t.inteiro()?,
                2 => c.tamanho = usize::try_from(t.inteiro()?).ok()?,
                3 => c.comprimido = usize::try_from(t.inteiro()?).ok()?,
                5 | 7 | 8 if tipo == 12 => {
                    let pagina = campo;
                    let mut dentro = 0;
                    while let Some(tipo) = t.campo(&mut dentro)? {
                        match (pagina, dentro) {
                            (_, 1) => c.valores = u32::try_from(t.inteiro()?).ok()?,
                            (5 | 7, 2) | (8, 4) => c.codificacao = t.inteiro()?,
                            (5, 3) => c.niveis_def = t.inteiro()?,
                            (5, 4) => c.niveis_rep = t.inteiro()?,
                            (8, 2) => c.nulos = u32::try_from(t.inteiro()?).ok()?,
                            (8, 3) => c.linhas = u32::try_from(t.inteiro()?).ok()?,
                            (8, 5) => c.bytes_def = u32::try_from(t.inteiro()?).ok()?,
                            (8, 6) => c.bytes_rep = u32::try_from(t.inteiro()?).ok()?,
                            // Um booleano do Thrift compacto vai no próprio tipo do campo.
                            (8, 7) => c.v2_comprimida = tipo == 1,
                            _ => t.pular(tipo, 0)?,
                        }
                    }
                }
                _ => t.pular(tipo, 0)?,
            }
        }
        Some((c, t.pos))
    }
}

struct Thrift<'a> {
    b: &'a [u8],
    pos: usize,
}

impl Thrift<'_> {
    fn byte(&mut self) -> Option<u8> {
        let v = *self.b.get(self.pos)?;
        self.pos += 1;
        Some(v)
    }

    fn varint(&mut self) -> Option<u64> {
        let mut v = 0u64;
        for i in 0..10 {
            let b = self.byte()?;
            v |= u64::from(b & 0x7f) << (7 * i);
            if b & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }

    fn inteiro(&mut self) -> Option<i32> {
        let v = self.varint()?;
        i32::try_from((v >> 1) as i64 ^ -((v & 1) as i64)).ok()
    }

    /// O próximo campo da estrutura: o número vai para `campo` e o tipo volta; `Some(None)` no fim.
    fn campo(&mut self, campo: &mut i32) -> Option<Option<u8>> {
        let b = self.byte()?;
        if b == 0 {
            return Some(None);
        }
        *campo = if b >> 4 == 0 { self.inteiro()? } else { *campo + i32::from(b >> 4) };
        Some(Some(b & 0x0f))
    }

    fn pular(&mut self, tipo: u8, fundo: u8) -> Option<()> {
        if fundo > 8 {
            return None;
        }
        match tipo {
            1 | 2 => {}
            3 => self.pos += 1,
            4..=6 => {
                self.varint()?;
            }
            7 => self.pos += 8,
            8 => {
                let n = usize::try_from(self.varint()?).ok()?;
                self.pos = self.pos.checked_add(n)?;
            }
            9 | 10 => {
                let b = self.byte()?;
                let n = if b >> 4 == 15 { self.varint()? } else { u64::from(b >> 4) };
                for _ in 0..n {
                    // Numa lista, um booleano ocupa um byte.
                    if matches!(b & 0x0f, 1 | 2) { self.pos += 1 } else { self.pular(b & 0x0f, fundo + 1)? }
                }
            }
            12 => {
                let mut c = 0;
                while let Some(t) = self.campo(&mut c)? {
                    self.pular(t, fundo + 1)?;
                }
            }
            _ => return None,
        }
        (self.pos <= self.b.len()).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Os quatro arquivos (de `scripts/parquet_de_teste.py`) têm as mesmas 3.000 linhas, em grupos
    /// de 1.000: `mun` = 100 + linha/1000, `peso` = linha/4, `texto` = linha%7 com nulo a cada 5.
    fn conferir(dados: &'static [u8]) {
        // Um fim curto demais diz quanto falta.
        let Rodape::Falta(n) = Arquivo::abrir(&dados[dados.len() - 100..], Faixas::new()).unwrap() else { panic!() };
        let fim = &dados[dados.len() - n as usize..];
        let abrir = |f| match Arquivo::abrir(fim, f).unwrap() {
            Rodape::Lido(a) => a,
            Rodape::Falta(_) => panic!(),
        };
        let pedidas = abrir(Faixas::new()).faixas(&[1, 2], &["mun", "peso", "texto"]).unwrap();
        let a = abrir(pedidas.iter().map(|(a, b)| (*a, dados[*a as usize..=*b as usize].to_vec())).collect());
        assert_eq!(a.grupos(), 3);
        let g = a.grupos_com("mun", |l| matches!(l, Limites::Numero(a, b) if a <= 101.0 && 101.0 <= b)).unwrap();
        assert_eq!(g, [1]);
        assert!(a.valores(1, "mun", numero).unwrap().iter().all(|v| *v == 101.0));
        let peso = a.valores(1, "peso", numero).unwrap();
        assert!(peso.iter().enumerate().all(|(i, v)| *v == (1000 + i) as f64 / 4.0));
        let texto = a.valores(2, "texto", numero).unwrap();
        assert_eq!(texto.len(), 1000);
        for (i, v) in texto.iter().enumerate() {
            let linha = 2000 + i;
            if linha % 5 == 0 { assert!(v.is_nan()) } else { assert_eq!(*v, (linha % 7) as f64) }
        }
        assert!(a.valores(0, "mun", numero).is_err(), "o grupo 0 não foi baixado");
        assert!(a.valores(1, "nada", numero).is_err());
    }

    #[test]
    fn le_snappy_e_zstandard_nas_duas_versoes_de_pagina() {
        conferir(include_bytes!("../testes/snappy_v1.parquet"));
        conferir(include_bytes!("../testes/snappy_v2.parquet"));
        conferir(include_bytes!("../testes/zstd_v1.parquet"));
        conferir(include_bytes!("../testes/zstd_v2.parquet"));
    }

    #[test]
    fn recusa_o_que_nao_e_parquet() {
        assert!(Arquivo::abrir(b"<html>nao encontrado</html>", Faixas::new()).is_err());
    }
}
