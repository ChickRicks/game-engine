---
status: Em andamento
criado: 2026-12-08
modificado: 2026-12-15
autor: ChickRicks
tipo:
  - aprendizado
---
# Options

## Resumo
Possui 2 valores: `None` e `Some(T)`, sendo `<T>` um tipo de valor qualquer. Possui métodos próprios para poder lidar com os valores internos.

## Conteúdo
- Um tipo específico de enum, que possui 2 valores: `None`, e `Some(T)`, sendo `<T>` nesse caso um tipo de valor qualquer (veja código 1).
- É tão comum que não há necessidade de chamar a estrutura inteira de enum ao criar uma instância, apenas `Some(valor)` ou `None` funciona, mas há necessidade de declarar qual tipo em caso de `None`. (veja código 1).
- Apesar do nome sugerir que é algum valor ou não, `Some(T)` não interage diretamente com o valor explícito (mesmo que sejam do mesmo tipo) (veja código 2).
- Alguns métodos úteis de `Option` existentes: 
	- `is_some` e `is_some_and` retornam `true` se o valor que contém `Option` for `Some`, e `false` caso não seja.  `is_some_and` avalia o valor de `Some` com o segundo valor/closure antes de retornar o booleano (veja código 3).
	- `is_none` e `is_none_or` retornam `true` se o valor for `None`, e `false` caso não seja no caso de `is_none`, `is_none_or` avalia o que tiver dentro caso não seja `None` antes de retornar o resultado. `is_none_or` está disponível apenas para versões Rust 1.82+ (veja código 4).
	- `as_mut` para, nas variáveis mutáveis, poder mudar o valor interno da variável (veja código 5).
	- `unwrap` e `unwrap_or` para poder tirar o valor interno do `Option` que contém `Some`. `unwrap` gera panic caso o valor interno seja `None`, enquanto `unwrap_or` faz unwrap ou retorna algum valor (em caso de `None`) (veja código 6).
	- `map` para poder mapear os valores de um `Option` de um para outro `Option`, realizando uma função e depois retorna o valor como um `Option`. Retorna `None` caso fosse inicialmente, ou o resultado da função dentro de um `Some` (veja código 7).
## Descoberta de testes
- Diferente de structs, que não conseguem receber `&str` de forma direta, as `&str` funcionam de forma direta dentro de `Some` (veja código 1).

## Códigos relacionados
Código 1:
```rust hl_lines="2-4" linenums="1"
fn main(){
	let x: Option<i32> = None;
	let y = Some("Teste".to_string());
	let z = Some("Teste 2");
}
```
Código 2:
```rust hl_lines="4" linenums="1"
fn main(){
	let x = 10;
	let y = Some(20);
		// println!("{}",x+y); - Erro: y e x são de tipos diferentes (i32 + Option<i32>).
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
	// As funções dão curto-circuito assim como "&&", caso o primeiro seja falso, não há necessidade de ver se o segundo é verdadeiro.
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
	// As funções dão curto-circuito assim como "||", caso o primeiro seja verdadeiro, não há necessidade de analisar o próximo.
}
```
Código 5:
```rust hl_lines="3-7" linenums="1"
fn main(){
	let mut x = Some(10);
	match x.as_mut(){
	Some(v) => *v = 30,
	None => {},
	} // Nessa função em específico, x recebe 30.
	println!("{:?}", x); // Some(30)
}
```
Código 6:
```rust hl_lines="4-6" linenums="1"
fn main(){
	let x = Some(6.1);
	let y: Option<f64> = None;
	let z = x.unwrap(); // z = 6.1
	// let w = y.unwrap(); - Inválido: gera panic (y contém None).
	let v = y.unwrap_or(10.9); // v = 10.9
}
```
Código 7:
```rust hl_lines="3" linenums="1"
fn main(){
	let x = Some(8);
	let y = x.map(|x| x * 9);
}
```
## Links externos
[Rustbook Option](https://doc.rust-lang.org/stable/book/ch06-01-defining-an-enum.html#the-option-enum)
## Links
- 👈 **Anterior:** [Enums](Enum.md)
- ➡️ **Próximo:** [Impls](../12-Impl.md)
