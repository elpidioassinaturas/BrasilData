# Checagem geral das camadas (19/12/2026)

A tabela de áreas está em [limites-area.md](limites-area.md) e o CSV em [limites-area.csv](limites-area.csv).
Ela vem de `scripts/limites_area.py`, que roda cada comando de dados no rustgis-cli numa escada de áreas.
O script mede só o que falta. Por isso, uma camada nova faz o teste `limites::tests::toda_camada_tem_medida`
falhar até ser medida.

## Resultado

| Situação | Camadas |
|---|--:|
| Vêm do Brasil inteiro sem erro | 163 |
| Recusam a área com mensagem própria e clara (tiles, células, feições, municípios) | 31 |
| Falhavam sem explicar (memória, timeout, erro do servidor ou mais de 5 min): agora recusam antes, pelo `src/limites.rs` | 30 |
| Rasters lentos ou com erro em inglês (o limite depende da célula da grade) | 4 |
| Pedem o login Earthdata ou CDSE (não medidas) | 10 |
| Fora do ar do lado do servidor (crédito rural do SICOR) | 1 |
| Servidor sem resposta ou limite de pedidos (Ottobacias, Cobertura 100 m no Zenodo, ERA5 umidade no Open-Meteo) | 3 |

A leitura em páginas (`pagina` e `ordem` no `fontes.csv`) fez 11 limites do IBGE passarem a vir do Brasil inteiro:
municípios, distritos, bairros, micro e mesorregiões, regiões imediatas e intermediárias, hierarquia urbana,
áreas de ponderação, área urbana e área rural. Antes, alguns paravam em 185 mil km².
Geologia também passou a vir do Brasil inteiro. Solos, geomorfologia e vegetação subiram para 4,6 a 9,2 milhões de km².

## Alternativas para as camadas de área pequena

| Camada | Até (km²) | Alternativa |
|---|--:|---|
| Indicadores, Indicadores do Data Commons, Todos os indicadores | 23 mil | Censos por município (IBGE), até 117 mil km². A correção certa é a leitura mais leve da resposta (ver bugs) |
| Censo Agropecuário, Agroecologia | 33 mil | Pedir a API de agregados do IBGE por UF (`localidades=N6[N3[31]]`) em vez de listar município por município: um pedido por estado |
| Pix (Banco Central) | 33 mil | O filtro lista cada município com `or`, e a URL cresce com a área. Em vez disso, filtrar por UF ou pedir o mês inteiro e filtrar no plugin |
| Hidrografia FBDS | 5,8 mil | Trechos de drenagem (BHO 2017, ANA), que vêm do Brasil inteiro (já sugerido na mensagem) |
| Setores censitários | 290 mil | Áreas de ponderação (IBGE), que vêm do Brasil inteiro (já sugerido na mensagem) |
| Drenagem (BC250) | 1,1 milhão | Trechos de drenagem (BHO, ANA) (já sugerido na mensagem) |
| Geologia do SGB | 1,1 milhão | Geologia (BDiA 1:250.000), que agora vem do Brasil inteiro (já sugerido na mensagem) |
| Altura do dossel CTrees (3 mil), Meta 1 m e Forty (11,7 mil) | | Para áreas grandes, uma altura de dossel a 30 m (GLAD/Potapov 2019) ou a 10 m (ETH, Lang 2022), ambas em COG global |
| WorldCover 10 m, Radar 10 m | 23 mil | Com grade de 30 m. Numa grade mais grossa a área cresce na mesma proporção. Para cobertura em áreas grandes: MapBiomas (30 m) ou Cobertura 100 m (Copernicus) |
| Imagens sem nuvens (cenas, cubo do INPE), Radar 10 m em cor | 4 a 8 mil | Com grade de 30 m. Precisam de uma guarda de células como a `conferir_grade_fina`, com mensagem em português |

## Bugs encontrados

### Corrigidos em 19/12/2026 (medidos de novo)
1. **`rodovias`**: o SinglepartToMultipart da GeoLibre recusava os trechos, que agora chegam como multilinha. O agrupamento das siglas passou para o Dissolve, só com os trechos que levam sigla. **Vem do Brasil inteiro** (124.669 trechos, 72 s).
2. **`mg-outorgas`**: a camada do IGAM foi refeita, com campos novos e a geometria em `geometry`. O `fontes.csv` foi atualizado, sem o requerente e o CPF/CNPJ. **Vem do Brasil inteiro.**
3. **`mg-barragens`**: `nome_estru` virou `nome`. Os campos foram atualizados, sem a razão social e o empreendedor. **Vem do Brasil inteiro.**
4. **`mapbiomas-atmosfera`**: a plataforma refez o tema Atmosfera (chaves `atmosfera-copia-pv0jeu_…`). A tabela (`scripts/mapbiomas_tabela.py`, `mapbiomas.json`) foi gerada de novo:
   - Saíram o déficit de pressão de vapor e a temperatura da superfície (agora há uma só temperatura média).
   - Entraram a onda de calor e as anomalias anuais.
   - Os mensais agora vão até 2026, e o mês 3 continua aceito (a plataforma passou a usar "03").
   - Na mesma regeneração, a perda acumulada e o subgrupo textural mudaram de chave, e a frequência da perda saiu da plataforma.

   **Vem do Brasil inteiro.**
5. **`anm-processos`**: o `returnCountOnly` da ANM contava mais feições do que a consulta devolve (134.054 contra 133.821), e a última página vinha vazia. A contagem dos ArcGIS passou a ser pelos ids (`returnIdsOnly`). O erro sumiu. Acima de 1,1 milhão de km² a camada passa de 5 minutos, e agora tem esse limite.
6. **`indicadores-credito`**: o erro é do Banco Central. Os recursos por município do SICOR (`CusteioMunicipioProduto`, `InvestMunicipioProduto`) respondem 500 a qualquer consulta, até sem filtro, e os recursos por UF respondem. Não há o que corrigir no plugin. O erro agora diz que é do Banco Central, em vez do HTTP 500 cru.

### Ainda abertos
7. **`bdc-indice`**: o erro de células sai em inglês (do RustGIS), sem a guarda do plugin.

### Lógica (da revisão do código)
8. **"Já está no mapa" quando a área cresce**: `ja_no_mapa` e `retangulo_cabe` dizem que a camada já está no mapa e não baixam o resto quando a área nova contém a antiga (de Viçosa para MG, por exemplo). Afeta `tema`, focos, saúde, pontos e FBDS.
9. **MODIS**: `modis_na_area` tem o ano limitado a `..=2026` e deixa de achar dados em 2027.
10. **Imagens sem nuvens**: a busca STAC usa `limit=200` sem página seguinte e perde datas em silêncio.
11. **DIST**: `maxResults=200` sem conferir se a página veio cheia.
12. **GEDI**: pede a janela da área inteira a cada arquivo de zona UTM e confere `retangulo_cabe`, com risco de repetir o pedido em áreas que cruzam zonas (não reproduzido).
13. **Radar em 3 meses**: passa da fila de 16 downloads do app.
14. **ZEE do estado e setores censitários**: recortam e renomeiam a 1ª UF antes de chegar o pedido pendente da 2ª.
15. **Camadas apagadas antes do download pendente**: radar, NISAR, DIST, elevação, GEDI, saúde, pontos, cartas, indicadores, agroindústria e metano removem a camada antiga antes de o novo download chegar. No clique (segundo plano) o usuário fica sem nada até a nova rodada.
16. **Radar PC**: `MAX_BUSCA` de 100 torna inalcançável `MAX_PASSAGENS` de 30.
17. **JAXA**: `MAX_DIAS` permite 61 meses, e a JAXA não tem limite de área.
18. **`package.py`** baixa `build.py` do main sem fixar a versão e, se falha, usa uma cópia antiga em silêncio.

### Ineficiências
- **500 milhões de instruções** ao ler respostas grandes: indicadores, CAR, drenagem, geologia do SGB, ZEE do estado, setores censitários, poços da ANA e metano. É a causa da maioria dos limites abaixo de 1 milhão de km². O plugin lê o GeoJSON inteiro no wasm. Passar o arquivo direto para o RustGIS (`layer.addUrl`/`addData`) e consultar só os atributos necessários evitaria esse teto.
- **Arquivos do Brasil inteiro baixados de novo a cada área**: CNES (98 MB), SoilData, rios da vazão de referência (56 MB) e GeoParquet da agroindústria. Poderiam ficar em cache por versão.
- Estilos salvos e restaurados a cada clique. Geologia do SGB faz um `select` por símbolo, e classes_presentes faz 38 `select`s.
- Indicadores leem o contorno da área duas vezes. Deduplicação O(n²) em `ufs_da_area`. Focos fazem um recorte por dia.
- `remover()` lê a lista inteira de camadas a cada chamada (na bisseção de `datas_presentes`).
- GEM15 busca os blocos um depois do outro. GEDI sempre lê a 30 m. GFW sem overviews (cerca de 50 mil leituras).
- ERA5 monta um vetor de `usize::MAX` só para contar.
- A amostragem monta o vetor de latitudes antes de conferir o teto.
- Power API: 25 a 50 pedidos para o Brasil.
- Limites em graus ignoram cos(lat). GHSL usa um só cos(lat) para a área toda.

## Não medidas
- **Login Earthdata ou CDSE** (DIST, EMIT cobertura, GEDI ×3, NISAR ×3, radar OPERA, NDVI Copernicus): o rustgis-cli não tem esses logins salvos.
- **Open-Meteo (ERA5 umidade)**: recusou por excesso de pedidos durante a varredura. Medir sozinho, depois.
