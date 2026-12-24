# NitroCalc Ultra Lite

Calculadora científica em Rust para Linux x86-64, inspirada no XCalc. Funciona em X11 e XWayland, sem GTK ou Qt. Inclui modos algébrico e RPN, histórico local, memória, temas e atalhos configuráveis.

## Primeiros passos

Com Git, Rust 1.85, GCC, GNU binutils com suporte a `--strip-section-headers`, glibc e libX11 instalados, execute no terminal de uma sessão gráfica

```sh
git clone https://github.com/FelipeSeiji/nitrocalc-ultra-lite.git
cd nitrocalc-ultra-lite
./build.sh
./nitro-ultra
```

Para adicionar ao menu de aplicativos, execute `./instalar.sh` sem sudo. O instalador preserva as configurações existentes. O binário incluído foi compilado no Debian para x86-64.

## Uso

- F2 alterna ALG e RPN. F3 alterna DEG, RAD e GRAD. F4 mostra as últimas 5 de 20 operações da sessão. F5 copia a entrada ou resultado. A seleção X11 é fornecida enquanto o programa estiver aberto.
- Escape limpa entrada e pilha. Backspace apaga um caractere. Ponto e vírgula decimal são aceitos. Use multiplicação explícita, como 2*pi. E indica expoente decimal. % divide por 100. O fatorial aceita inteiros de 0 a 170. O motor usa f64 e exibe até 15 algarismos significativos. Copiar preserva a precisão interna do resultado.
- No modo RPN, digite 2, Enter, 3 e +. Enter sem entrada duplica o topo. swap troca os dois últimos, drop remove e dup duplica. A pilha aceita 32 valores. Use ± para números negativos.
- MS grava, MR insere, M+ acumula e MC apaga a memória. Alternar modos descarta a entrada pendente. O histórico e a memória desaparecem ao fechar.

## Aparência e atalhos

Edite ~/.config/nitro-ultra/theme.css ou keys.conf e reabra. O instalador importa os dois arquivos da NitroCalc na primeira instalação. A partir daí, cada versão tem arquivos independentes.

O leitor reconhece um subconjunto de CSS. Use as variáveis de cor do modelo, cores #RRGGBB, background, color, font, font-size e border-radius. Em button, ajuste min-width, min-height, margin e padding em px. Grupos disponíveis incluem #tool, #fn, #digit, #op, #clear e #equals. O visor usa #result. A fonte depende do servidor X. Sans, Serif e Monospace correspondem a Helvetica, Times e Courier. Use nomes de família sem espaços. Fontes indisponíveis usam fixed. Não há animações, sombras ou suporte geral a CSS do GTK.

Em keys.conf, use mode=ALG ou RPN, angle=DEG, RAD ou GRAD. Exemplo de atalho adicional em linha própria, F6=log. Os nomes das ações estão em ROWS em main.rs. Para restaurar os padrões, copie os dois arquivos desta pasta para ~/.config/nitro-ultra/.

## Desenvolvimento

Use Rust 1.85 ou mais recente com GCC, GNU ld, libX11.so.6 e glibc no Linux x86-64. Compile com ./build.sh. Rode os testes com rustc --edition=2021 --test main.rs -o testes && ./testes. A compilação de produção usa no_std, aborta em caso de pânico e descarta tabelas de desenrolamento. O acesso Xlib usa o layout de eventos de 64 bits. A janela espera eventos sem temporizadores.

## Comparação de desempenho

A versão otimizada desenha diretamente na janela, compartilha fontes iguais e limita o redesenho durante a digitação. O arquivo comparativo-cpu.csv registra duas rodadas de 12 segundos por aplicativo em repouso e em uso (8 menos 3, uma vez por segundo). Antes representa a Ultra anterior. O campo cpu_ms é cumulativo dentro de cada bloco. As medições foram feitas com carregador, sem inferir consumo de bateria.

Para repetir a comparação na bateria com os aplicativos instalados neste notebook, use `python3 teste-bateria.py 90 medicoes.csv` na pasta do projeto. A execução abre e fecha janelas de teste. O arquivo de saída é substituído. O roteiro usa BAT1, Python 3, X11 e xwininfo. Inicie com carga suficiente e o carregador desconectado. Mantenha a tela ativa, o brilho fixo e os outros aplicativos estáveis. O teste para se detectar recarga ou menos de 305 mAh. O relatório bateria.md é produzido ao final, na pasta das medições.

## Otimização posterior à medição de bateria

O arquivo velocidade.csv compara a versão medida na bateria (current) com a instalada depois (fast). Cada rodada executou 600 subtrações curtas (contas) ou 18 expressões de 141 caracteres (longas), com eventos de teclado enviados em sequência. cpu_ms é o tempo de CPU do processo por lote, sem incluir o servidor X. Foram feitas quatro rodadas de cada tipo por versão. O arquivo comparativo-cpu.csv é de uma etapa anterior. A compilação atual requer GNU strip com suporte a --strip-section-headers.

## Revisão de memória e desenho

Nos arquivos uso-normal.csv e economia.csv, fast identifica a versão anterior de 40.968 bytes e eco a revisão instalada de mesmo tamanho. A revisão usa tabelas de largura por fonte, consulta o teclado via XKB e agrupa redesenhos pendentes em lotes limitados. Em uso normal cada rodada mede 15 cálculos em 15 segundos, seguidos de três segundos em repouso. Em economia.csv, cada lote contém 600 subtrações ou 18 expressões de 141 caracteres em sequência rápida. CPU em milissegundos por lote. A comparação de energia em bateria.md é anterior a esta revisão.

## Licença

[MIT](LICENSE) © 2026 Felipe Seiji.
