# NitroCalc Ultra Lite

As instruções de compilação abaixo valem para a branch principal. Os pacotes de versões anteriores podem conter auxiliares antigos.

## Renderização adaptativa em v1.0.3

A calculadora agrupa movimentos do ponteiro e eventos de redimensionamento consecutivos. Cliques e teclas mantêm a ordem de entrada.

## Janela principal

Pressione F6 na calculadora para calcular com inteiros de 64 bits. Digite por exemplo 0xff + 0b10, com espaços, e confira as quatro bases no visor. Enter copia o resultado decimal. Esc retorna ao cálculo anterior. O operador ^ realiza XOR nesse campo. O executável nativo dispensa KDialog para esses cálculos.

Os executáveis desta versão incluem os atalhos descritos acima.


## Auxiliar em Rust

O modo Programador aceita inteiros e operações com dois operandos separados por espaços. Exemplo: `nitrocalc-bases 0xff + 0b10`. Sem argumentos, abre um diálogo do KDialog. Operadores disponíveis: `+ - * // % ^ & | << >>`. Nesse modo, `^` significa XOR.

Depois de instalar o programa principal, execute na raiz do repositório:

```sh
cargo build --release --locked --manifest-path extras/Cargo.toml
cp extras/target/release/nitrocalc-bases .
install -Dm755 nitrocalc-bases "$HOME/.local/bin/nitrocalc-bases"
```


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

Use Rust 1.85 ou mais recente com GCC, GNU ld, libX11.so.6 e glibc no Linux x86-64. Compile com ./build.sh. A compilação de produção usa no_std, aborta em caso de pânico e descarta tabelas de desenrolamento. O acesso Xlib usa o layout de eventos de 64 bits. A janela espera eventos sem temporizadores.

## Licença

[MIT](LICENSE) © 2026 Felipe Seiji.
