# Funcionamento:

Árvore: A árvore é composta por uma estrutura de "nós" ou folhas. Um nó pode conter links para apenas 2 outros nós, que não estejam sendo referenciado por outro nó.
Binária: Cada nó possui, no máximo, dois filhos diretamente abaixo dele.
BST: Um tipo específico de árvore, no qual filhos a esquerda são "Menores" comparado ao valor pai, e filhos a direita são "Maiores" comparado ao valor pai.
Árvore binária de busca rubro negra esquerdista: Uma árvore binária de busca auto balanceável, com as seguintes propriedades em repouso:
1. Nós possuem uma cor: preta ou vermelha.
2. Nós vermelhos são necessariamente filhos de um nó preto, e sempre estão a esquerda. Também possuem filhos exclusivamente pretos.
3. O plano é ser autobalanceável equilibrando nós vermelhos e pretos para preservar a altura negra. Nós vermelhos podem sumir ou serem criados no processo de balanceamento.
4. A altura negra de uma árvore é consistente pela árvore. O balanceamento apenas troca a altura negra caso seja trocado na árvore toda.
5. A raiz é sempre preta (para questões de auto balanceamento). Caso, no fim, o nó raiz tenha se tornado vermelho, ele será pintado de preto.
6. "Nós" nulos (ligações sem um nó) são nós pretos.
Para a árvore ser plausível:
 7. Nós sempre serão colocados como vermelhos, para preservar a altura negra.
 8. Eles se arrumaram recursivamente, verificando se estão corretos ou não, de forma pós-verificada (analisa os filhos da árvore primeiro, depois analisa a si), e depois sobe.
 9. Para questões de simplificação: valores repetidos serão ignorados (busca antes de inserção, não inserindo caso exista).
 10. Terá 3 funções principais:
	 1. Girar a esquerda: Caso o filho a direita seja vermelho e o filho a esquerda preto, a rotação a esquerda resolve o problema localmente.
	 2. Girar a direita: Caso o filho a esquerda seja vermelho, E o filho a esquerda dele também, é realizado uma rotação a direita.
	 3. Subida de cor: Caso os dois filhos sejam vermelhos durante as correções, os filhos viram nós pretos e o pai vira um nó vermelho.
	 4. As funções foram colocadas na ordem que acontece (primeiro rotações a esquerda, depois rotações a direita, e, por fim, a subida de cor).
	 5. As funções existem para que valores possam ser colocados ou removidos nas árvores, então o papel é garantir a altura negra.
11. Remover envolve alguns cenários extras:
	1.  Folha: remove. Impossível ser vermelho e dar problema dado regras da árvore (seus filhos não podem ser nulos se possuir um irmão)
	2. 