---
status: Em andamento
criado: 2026-11-02
modificado: 2026-11-02
autor: ChickRicks
tipo: 
- aprendizado
---
# Borrowing

## Para conveniência:
Ao usar domínio, traduza para ownership. Ao usar emprestar, traduza para borrowing.

## Resumo
Pode-se passar a referência de valor de um dono para outra variável sem transferir o domínio usando `&`, que também precisa de um `mut` para ser mutável, na estrutura `let mut foo = &mut bar`, sendo `bar` mutável.
??? example "Ver UML - Criação de empréstimo"
	```mermaid
	flowchart TD
		A["Código"] --> B["Criação de empréstimo"]
		B --> C{"Qual tipo de referência?"}
		C -- Imutável --> D{"Possui algum borrowing mutável anterior?"}
		D -- Sim --> D2["Erro semântico: apenas referências imutáveis devem existir (caso tenha)"]
		D -- Não --> F["Passa a referência para a variável"]
		C -- Mutável --> E{"Possui algum borrowing anterior?"}
		E -- Sim --> E2["Erro Semântico: não pode haver outras referências para ter uma referência mutável"]
		E -- Não --> G{"A variável referenciada é mutável?"}
		G -- Sim --> F
		G -- Não --> I["Erro semântico: a variável referenciada precisa ser mutável"]
		F --> J["Código"]
		K["Nota: os erros são de compilação"] ~~~ J
		L["Nota: isso não cobre alguns casos abaixo, bom ler para ter nota"] ~~~ C
	```

## Conteúdo
- Referenciar é olhar o valor sem transferir o domínio.
- Reduz a quantidade de `.clone()`, tornando o código mais rápido.
- Caso queira passar o acesso para outra variável sem passar o domínio, pode-se usar o símbolo `&` para isso (veja código 1).
- Para referências serem mutáveis, elas também têm que ter o `mut` próprio, na estrutura `let foo = &mut bar`, sendo `bar` mutável (veja código 2).
- O valor dono precisa ser mutável para que o valor copiado seja (veja código 2).
- Podem existir, exclusivamente, ou uma referência mutável, ou múltiplas referências imutáveis(veja código 3).

## Descoberta de testes
- Referências podem vir de referências também (veja código 4).
- Uma variável que referencia outra, ao receber um novo valor, não referencia mais a antiga variável (veja código 5).

## Códigos relacionados
Código 1
```rust hl_lines="3" linenums="1"
fn main(){
	let x = "teste".to_string();
	let y = &x; // Empresta x.
}
```
Código 2:
```rust hl_lines="2-5 8-9" linenums="1"
fn main(){
	let mut x = "Str".to_string();
	let y = &mut x;
	y.push('1');
	println!("{}",y); // O empréstimo expira no último uso de y. Printa Str1\n.
	println!("{}",x); // Printa Str1\n.
	let z = "Str2".to_string();
	//let w = &mut z; - Inválido, z não é mutável.
}
```
Código 3:
```rust hl_lines="6-7 9 13-14" linenums="1"
fn main(){
	let mut x = "Str".to_string();
	let y = &mut x;
	y.push('1'); // Muda também x incluindo 1.
	y.push_str("aaaa"); // Muda também x incluindo aaaa.
	//let z = &mut x; - Inválido, y ainda está emprestando mutável.
	//let w = &x; - Inválido, y está emprestando como mutável.
	println!("{}",y); // Printa Str1aaaa\n
	x = "Str".to_string();
	let v = &x;
	let u = &x;
	let t = &x;
	//let s = &mut x; - Inválido, existem referências não mutáveis de x ainda ativas.
	println!("{} {} {}",v,u,t); // Printa Str Str Str\n.
}
```
Código 4:
```rust hl_lines="3" linenums="1"
fn main(){
	let x = "Str".to_string();
	let y = &x;
	let z = &y;
}
```
Código 5:
```rust hl_lines="5-6" linenums="1"
fn main(){
	let mut x = "Str";
	let mut y = &x;
	println!("{} {}",x,y); // Printa Str Str\n
	y = &"Str2";
	x = "Str1";
	println!("{} {}",x,y); // Possível printar, x não está sendo emprestado mais. Printa Str1 Str2\n
	/*y = &x;
	x = "Str2";
	println!("{} {}",x,y); - Impossível, x mudou de valor enquanto é emprestado.
*/
}
```

## Links externos relacionados
- [w3school Borrowing](https://www.w3schools.com/rust/rust_borrowing_references.php)

## Links
- 👈 **Anterior:** [Ownership](9-Ownership.md)
- ➡️ **Próximo:** [Tipos de estruturas de dados](11-Tipos-de-estrutura-de-dados.md)
