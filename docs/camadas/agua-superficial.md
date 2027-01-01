# Água superficial 1984–2024 (JRC)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Onde houve água em 41 anos de imagens do Landsat, a 30 m (Global Surface Water do JRC): a ocorrência, a recorrência, os meses com água em 2024, a mudança da ocorrência entre 1984–1999 e 2000–2024 ou as transições entre água permanente, sazonal, nova e perdida.

*O mapa exemplo, de Viçosa (MG), ainda não foi gerado: rode `scripts/mapas_exemplo.py agua-superficial`.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | Comissão Europeia, Centro Comum de Investigação (JRC), com o Google, pelo servidor de download do JRC; na reserva, pelo Planetary Computer da Microsoft. |
| **Período** | de março de 1984 a dezembro de 2024 (versão 1.5); na reserva, até dezembro de 2020 (versão 1.3). |
| **Resolução ou escala** | 0,00025° (cerca de 30 m); numa área grande, a pirâmide do arquivo (60 m, 120 m...). |
| **Unidades** | % dos meses com água (ocorrência), % dos anos (recorrência), meses (sazonalidade), pontos percentuais (mudança) ou classes (transições). |
| **Legenda** | Escala contínua do rosa (pouca água) ao azul-escuro (água o tempo todo); a mudança do vermelho (perdeu água) ao azul (ganhou); as transições em dez classes, nas cores do JRC. |
| **Cuidados de uso** | Só onde houve água em algum mês: o resto da área fica sem dado. Nuvens, sombras do relevo e rios mais estreitos que uns 30 m escapam ao Landsat; a ocorrência é dos meses com imagem, não de todos. As imagens de 2022 em diante são de outra coleção do Landsat e em alguns lugares ficam deslocadas até uma célula das anteriores: desconfie da mudança numa faixa de uma célula na margem. Numa área grande, ou numa grade de 60 m ou mais, a ocorrência da 1.5 vem da pirâmide do arquivo, que faz a média da água com o terreno seco em volta: nas margens e nos rios estreitos ela sai menor do que a 30 m, e o resultado avisa. Não compare a 1.5 com a 1.3 para medir mudança: o JRC refez parte do cálculo. |
| **Licença** | programa Copernicus: uso livre e sem restrição, com a citação. |
| **Citação** | Pekel, J.-F., Cottam, A., Gorelick, N. e Belward, A. S. (2016), High-resolution mapping of global surface water and its long-term changes, Nature 540, 418–422, doi:10.1038/nature20584. |
| **App desktop** | sim |
| **App web** | ainda não testado no web: o servidor do JRC não aceita pedidos do navegador, e lá vem a reserva, a versão 1.3 (até 2020), do Planetary Computer; precisa de um RustGIS depois da 0.5.0. |

[Todas as camadas](README.md)
