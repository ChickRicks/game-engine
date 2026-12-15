---
status: Em andamento
criado: 2026-12-08
modificado: 2026-12-13
autor: ChickRicks
tipo:
  - aprendizado
---
# Options

## Resumo
Possui 2 valores: `None` e `Some<T>`, sendo `<T>` um tipo de valor qualquer. Possui funções próprias para poder lidar com os valores internos.

## Conteúdo
- Um tipo específico de enum, no qual possui 2 valores: `None`, e `Some(T)`, sendo `<T>` nesse caso um tipo de valor qualquer (veja código 1).
- É tão comum que não há necessidade de chamar a estrutura inteira de enum quando chamar seu valor, apenas `Some(valor)` ou `None` funciona, mas há necessidade de declarar qual tipo em caso de `None`. (veja código 1).
- Apesar do nome sugerir que é algum valor ou não, `some(T)` não interage diretamente com o valor explícito (mesmo que sejam do mesmo tipo) (veja código 2).
- Algumas funções úteis de `option` montadas: 
	- `is_some` e `is_some_and` retornam algo se o valor que contém `option` for `some`, sendo `is_some_and` uma equação com o valor interno de `some` (veja código 3).
	- `is_none` e `is_none_or` retornam algo se o valor for `None`, sendo que `is_none_or` pode avaliar a função caso não seja `None`. `is_none_or` está disponível apenas para versões Rust 1.82+ (veja código 4).
	- `as_mut` para, nas variáveis mutáveis, poder mudar o valor interno da variável (veja código 5).
	- 
## Descoberta de testes

## Códigos relacionados
Código 1:
```rust hl_lines="2-3" linenums="1"
fn main(){
	let x: Option<i32> = None;
	let y = Some("Teste".to_string());
}
```
Código 2:
```rust hl_lines="4" linenums="1"
fn main(){
	let x = 10;
	let y = Some(20);
		// println!("{}",x+y); - Erro: y e x são de tipos diferentes (i32 + some<i32>).
}
```
Código 3:
```rust hl_lines="4-8" linenums="1"
fn main(){
	let x: Option<i32> = None;
	let y = Some(10);
	x.is_some(); // Retorna false: x é None.
	y.is_some(); // Retorna true: y é Some(10).
	y.is_some_and(|y| y < 10); // Retorna false: y é Some, porém o valor interno não é menor que 10.
	y.is_some_and(|y| y > 5); // Retorna true: y é Some, e o valor interno é maior que 5.
	x.is_some_and(|x| x != 10); // Retorna false: x é None.
	// As funções dão curto circuito assim como "&&", caso do primeiro ser falso, não há necessidade de ver se o segundo é verdadeiro.
}
```
Código 4:
```rust hl_lines="4-8" linenums="1"
fn main(){
	let x: Option<i32> = None;
	let y = Some(10);
	x.is_none(); // Retorna true: x é None
	y.is_none(); // Retorna false: y é Some(10).
	x.is_none_or(|x| x < 10); // Retorna true: x é None
	y.is_none_or(|y| y < 10); // Retorna false: y não é None e seu valor interno não é menor que 10.
	y.is_none_or(|y| y > 5); // Retorna true: y não é None, porém seu valor interno é maior que 5.
	// As funções dão curto circuito assim como "||", caso o primeiro seja verdadeiro, não há necessidade de analisar o próximo.
}
```
Código 5:
```rust hl_lines="3-5" linenums="1"
fn main(){
	let mut x = Some(10);
	match x.as_mut(){
	Some(v) => *v = 30,
	None => {},
	}
}
```
## Links
- 👈 **Anterior:** [Enums](Enum.md)
- ➡️ **Próximo:** [Impls](../12-Impl.md)
