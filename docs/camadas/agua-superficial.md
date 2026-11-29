# Água superficial 1984–2020 (JRC)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Onde houve água em 37 anos de imagens do Landsat, a 30 m (Global Surface Water do JRC): a ocorrência, a recorrência, os meses com água em 2020, a mudança da ocorrência entre 1984–1999 e 2000–2020 ou as transições entre água permanente, sazonal, nova e perdida.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py agua-superficial`.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | Comissão Europeia, Centro Comum de Investigação (JRC), com o Google, pelo Planetary Computer da Microsoft. |
| **Período** | de março de 1984 a dezembro de 2020 (versão 1.3). |
| **Resolução ou escala** | 0,00025° (cerca de 30 m); numa área grande, a pirâmide do arquivo (60 m, 120 m...). |
| **Unidades** | % dos meses com água (ocorrência), % dos anos (recorrência), meses (sazonalidade), pontos percentuais (mudança) ou classes (transições). |
| **Legenda** | Escala contínua do rosa (pouca água) ao azul-escuro (água o tempo todo); a mudança do vermelho (perdeu água) ao azul (ganhou); as transições em dez classes, nas cores do JRC. |
| **Cuidados de uso** | Só onde houve água em algum mês: o resto da área fica sem dado. Nuvens, sombras do relevo e rios mais estreitos que uns 30 m escapam ao Landsat; a ocorrência é dos meses com imagem, não de todos. |
| **Licença** | programa Copernicus: uso livre e sem restrição, com a citação. |
| **Citação** | Pekel, J.-F., Cottam, A., Gorelick, N. e Belward, A. S. (2016), High-resolution mapping of global surface water and its long-term changes, Nature 540, 418–422, doi:10.1038/nature20584. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o Planetary Computer libera a leitura pelo navegador (CORS), com o token anônimo; precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
