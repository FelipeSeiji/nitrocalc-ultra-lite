# Comparação na bateria

Rodada completa de 12 minutos.

|Aplicativo|Modo|Segundos|Potência média do notebook (W)|Energia (Wh)|CPU do app (ms)|PSS mediana (KiB)|
|---|---|---:|---:|---:|---:|---:|
|Ultra|repouso|180|13.049|0.6524|0.952|481|
|Ultra|uso|180|12.080|0.6040|129.086|486.5|
|XCalc|repouso|180|12.306|0.6153|1.989|2144.5|
|XCalc|uso|180|13.074|0.6537|174.724|2117|

A potência vem da tensão e corrente de BAT1, amostradas uma vez por segundo. Ela inclui tela, sistema, servidor gráfico e outros programas. Pequenas diferenças não provam economia de bateria do aplicativo. CPU e PSS referem-se apenas ao processo da calculadora.

Cada bloco dura 90 segundos. Em uso, uma conta por segundo alterna 8−3, 9÷3, 7−9, 5÷2, 12−4 e 12÷4. O teste alterna a ordem dos programas e exclui o tempo de abertura.

## Interpretação

Durante os cálculos, a potência média foi menor com a Ultra nas duas rodadas (12,14 contra 13,38 W e 12,02 contra 12,77 W). Em repouso, a ordem mudou entre as rodadas (14,37 contra 12,62 W e 11,73 contra 11,99 W). A variação do consumo do notebook supera a diferença global. O teste não permite estimar um ganho de autonomia atribuível à calculadora.

A medição de bateria foi realizada com a versão de 42.720 bytes. A otimização posterior de 40.968 bytes foi testada separadamente, sem repetir a medição de energia.
