
# Busca
```mermaid
flowchart TD
	A["Valor buscado"] --> B{"É o valor buscado?"}
	B -- Sim --> C["Retorna posição"]
	B -- Não --> D{"É folha?"}
	D -- Sim --> E["Retorna erro (um valor fora das capacidades da árvore)"]
	D -- Não --> F{"É maior ou menor que o valor atual?"}
	F -- Menor --> G["Busca a esquerda"]
	F -- Maior --> H["Busca a direita"]
	G --> A
	H --> A
```
# Inserção
```mermaid
flowchart TD
	A["Valor"] --> B{"É folha?"}
	B -- Sim --> C["Insere como um nó vermelho"]
	C --> G["Começa o processo de arrumar a árvore"]
	B -- Não --> D{"É maior ou menor?"}
	D -- Maior --> E["Vai a direita"]
	D -- Menor --> F["Vai a esquerda"]
	E --> B
	F --> B
```
# Arrumar a árvore
```mermaid
flowchart TD
	A["Valor"] --> B{"Filho a esquerda preto e a direita vermelho?"}
	B -- Sim --> C["Rotação a esquerda"]
	B -- Não --> D{"Filho a esquerda vermelho que também possui filho vermelho a esquerda?"}
	C --> D
	D -- Sim --> E["Rotação a direita"]
	D -- Não --> F{"Possui dois filhos vermelhos?"}
	E --> F
	F -- Sim --> G["Sobe a cor"]
	F -- Não --> H{"É raiz?"}
	G --> H
	H -- Sim --> I["Faz a raiz ser preta"]
	H -- Não --> J["Troca a referência para o nó pai"]
	J --> A
```

