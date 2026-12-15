---
status: Em andamento
criado: 2026-11-02
modificado: 2026-11-06
autor: ChickRicks
tipo: 
- aprendizado
---
# Ownership

## Resumo
Um valor possui apenas um dono, e pode emprestar a outras variáveis, sem deixar de ser dono.
??? example "Ver UML Ownership"
	```mermaid
	flowchart TD
		A["Código"] --> B["Atribuição"]
		B --> C{"A variável chamada é dona?"}
		C -- Sim --> D{"Possui .clone()?"}
		C -- Não --> E["Erro semântico: domínio não disponível (visto em tempo de compilação)"]
		D -- Sim --> D2["Copia o valor para a atribuição"]
		D2 --> J
		D -- Não -->  F{"Qual tipo é a variável atribuidora?"}
		F -- Simples/Copy --> H["Copia o valor da variável atribuidora"]
		F -- Complexa/Move --> I["Transfere o domínio da variável atribuidora"]
		H --> J["Código"]
		I --> J
	```
## Conteúdo
- Rust foi planejado para manter o uso de memória segura, sem uso de garbage collector de memória.
- Um valor possui um único dono (veja código 1).
- Quando o dono sai de escopo, o valor é descartado e o identificador deixa de ser válido (veja código 1).
- [Existem formas de "emprestar" o valor](10-Borrowing.md#conteudo), mas em geral só existe um dono do valor.
- Variáveis complexas transferem o domínio, variáveis simples copiam seu valor para frente (veja código 2).
	- Variáveis simples(copy): i32,bool,char,&str;
	- Variáveis complexas(move): String, estruturas de dados;
- `.clone()` pode ser usado para copiar valores para outra variável, sem transferir o domínio do valor (veja código 3).

## Descoberta de testes
- `&str` é considerado uma variável simples, enquanto `String` é considerado uma variável complexa (veja código 4).

## Códigos relacionados
Código 1:
```rust hl_lines="3-6" linenums="1"
fn main(){
	let x = "teste".to_string();
	let y = x; // y recebe o domínio de x.
	{
		let z = 12;
	} // Daqui, z deixa de existir na memória.
}
```
Código 2:
```rust hl_lines="3 5" linenums="1"
fn main(){
	let x1 = 10;
	let y1 = x1; // Aqui simplesmente copia o valor.
	let x2 = "teste".to_string();
	let y2 = x2; // Aqui faz a transferência de domínio de x2 para y2.
}
```
Código 3:
```rust hl_lines="2-3" linenums="1"
fn main(){
	let x = "String".to_string();
	let y = x.clone(); // Cria uma cópia de x e faz y ser dono dessa cópia.
	let z = x; // Simplesmente transfere o domínio.
}
```
Código 4:
```rust hl_lines="3 5-7" linenums="1"
fn main(){
	let x1 = "&str";
	let _y1 = x1;
	let x2 = "String".to_string();
	let _y2 = x2;
	println!("{}",x1); // Print possível, x1 continua existindo
	// println!("{}",x2); - Print impossível, x2 deixou de ser dono do conteúdo.
}
```
## Links externos relacionados
- [w3school Ownership](https://www.w3schools.com/rust/rust_ownership.php)

## Links
- 👈 **Anterior:** [Strings](8-Strings.md)
- ➡️ **Próximo:** [Borrowing](10-Borrowing.md)
