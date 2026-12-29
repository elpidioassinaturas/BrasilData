# Poços com outorga ou cadastro nos estados (ANA, CNARH)

<!-- Gerado por scripts/gerar.py a partir do fontes.csv e do fichas.csv; não edite à mão. -->

Os poços com outorga de direito de uso, cadastro de uso insignificante ou autorização nos órgãos gestores dos estados, reunidos pela ANA no Cadastro Nacional de Usuários de Recursos Hídricos (CNARH): uns 250 mil no país, com a finalidade, a vazão média, o volume anual, o ato e a validade dele, a profundidade, o teste de bombeamento e, em parte, a análise química da água (pH, nitrato, cloreto, ferro, flúor, dureza, sólidos dissolvidos, cálcio, magnésio, sódio, potássio, sulfato e coliformes).

![Mapa exemplo: Poços com outorga ou cadastro nos estados (ANA, CNARH) em Zona da Mata (MG)](ana-outorgas-pocos.png)

*Mapa exemplo: Zona da Mata (MG), feito com o plugin.*

| | |
|---|---|
| **Onde na aba** | Água › Recursos hídricos |
| **Fonte** | ANA |
| **Período** | base da ANA na data do pedido; o fim da validade de cada ato no campo fim_validade (AAAA-MM-DD). |
| **Resolução ou escala** | pontos: a posição informada do poço |
| **Unidades** | m³/h (vazão média), m³ (volume anual), m (profundidade e níveis), mg/L (análises), µS/cm (condutividade). |
| **Legenda** | Pontos coloridos pela escolha da janela: a finalidade do uso (o padrão), a situação da outorga (outorgado, uso insignificante, autorizado, indeferido...), a vazão média ou o nitrato, em classes. Sem o nome e o CPF ou CNPJ do usuário. |
| **Cuidados de uso** | Só a análise química de uns 38 mil poços está preenchida, e há valores em unidades trocadas (cloretos na casa dos milhares de mg/L, por exemplo): confira antes de usar. O tipo do ato é texto livre, escrito de muitos jeitos. Minas Gerais, Paraná e São Paulo somam metade dos registros; os estados enviam ao CNARH em ritmos diferentes. Só uns 4 mil poços têm o número do SIAGAS. Na cor por um número, os poços sem o valor ficam em branco. |
| **Licença** | dados abertos da ANA; licença não declarada no serviço. |
| **Citação** | ANA, Cadastro Nacional de Usuários de Recursos Hídricos (CNARH), outorgas estaduais de água subterrânea. |
| **App desktop** | sim |
| **App web** | sim, de uma cópia da ANA em www.snirh.gov.br, que aceita pedidos do navegador (o portal1 do SNIRH, o do app desktop, não aceita); o que muda está na fonte reserva. |
| **Fonte reserva** | se portal1.snirh.gov.br não atende, www.snirh.gov.br: os mesmos campos, mas uma versão mais antiga, com 223.837 poços no país (249.727 na fonte principal). |

[Todas as camadas](README.md)
