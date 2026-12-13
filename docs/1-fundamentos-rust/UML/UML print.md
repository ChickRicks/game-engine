```mermaid
flowchart TD
	A["Código"] --> B["Macro print"]
	B --> C{"Qual macro de print?"}
	C -- println --> D["No fim, insere um caracter de quebra de linha (\n)"]
	C -- print --> E["Escreve o texto normal"]
	D --> F{"Possui placeholder ({})?"}
	E --> F
	F -- Sim --> G["Substitui o valor no placeholder"]
	G --> F
	F -- Não --> I["Printa em stdout o texto"]
	I --> J["Código"]
	K["Nota: para colocar {} no texto, precisa ser 2 deles ({{}})"] ~~~ J
```
