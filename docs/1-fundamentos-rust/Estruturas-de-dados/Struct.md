---
status: pendente
criado: 2026-11-12
modificado: 2026-11-18
autor: ChickRicks
tipo:
  - aprendizado
---
# Struct

## Resumo
Para criar uma struct, usa a estrutura `struct NomeStruct {foo1: bar1,foo2: bar2,...}`, para criar uma instância com valores da struct usa `let foo = NomeStruct {foo1: bar1, foo2: bar2,...}`, ou com `mut` incluso para torná-lo mutável.

## Conteúdo
- `struct` é um formato de dado que agrupa múltiplos tipos de dados nomeados, e, similar a `tuples`, podem guardar tipos variados de dados.
- Por questões de warnings, usa-se PascalCase para nomear estruturas.
- Para criar uma `struct`, além da palavra chave, também usa a estrutura `struct Foo{foo1: bar1,foo2: bar2,...}`, sendo `fooN` o nome da variável, e `barN` o [tipo da variável](../2-Variaveis-e-constantes.md) (veja código 1).
- Depois de criada, a struct pode ser chamada na estrutura `let foo = NomeStruct {foo1: bar1, foo2: bar2,...}`, sendo `fooN` o nome da variável, e `barN` o valor que vai receber, respeitando a regra da struct original (veja código 1).
- Assim como variáveis, para mudar valores da instância gerada por uma struct, a instância tem que conter `mut`, estando assim `let mut foo = NomeStruct {foo1: bar1, foo2: bar2,...}` (veja código 2).
- Para extrair os valores da struct que uma variável possui, usa-se a estrutura `struct.fooN`, assim retornando o valor que está em `fooN`(veja código 2).
- Funções podem retornar uma struct, usando a estrutura `fn function() -> struct` (veja código 3).
- Caso queira criar uma nova instância de uma mesma struct, e os valores foram criados anteriormente, tendo a mesma struct, pode se usar `..foo`, sendo `foo` a variável que possua a struct (veja código 4).
- Ao criar uma nova instância usando `..foo` dentro de uma nova struct, valores que passam o domínio vão passar o domínio para a nova struct, [visto em ownership](../9-Ownership.md).

## Descoberta de testes
- Os valores de uma struct não podem ser individualmente mutáveis, sendo um erro sintático, apenas a variável que contém a struct pode ser mutável(veja código 5).

## Códigos relacionados
Código 1:
```rust hl_lines="2-11" linenums="1"
fn main(){
	struct Teste {
		x: i32,
		y: u32,
		z: String
	}
	let w = Teste{
		x: -8,
		y: 32,
		z: "Um texto de teste".to_string()
	};
	// Retorna warning de variável não usada (warning: unused variable)
}
```
Código 2:
```rust hl_lines="7 12 17-18" linenums="1"
fn main(){
	struct Teste2 {
		x: u32,
		y: u64,
		z: f64
	}
	let w = Teste2{
		x: 5,
		y: 10,
		z: 6.9
	};
	let mut u = Teste2{
		x: 10,
		y: 7,
		z: 10.23
	};
	//w.x = 10; - Inválido: w não é uma variável mutável.
	u.y = 80; // Válido, u é mutável.
	// Retorna warning de variável não usada (warning: unused variable)
}
```
Código 3:
```rust hl_lines="7 9" linenums="1"
struct Teste3 {
x: u32,
y: bool,
z: String
}
fn main(){
	let u: Teste3 = retornaStruct();
}
fn retornaStruct() -> Teste3{
	let result = Teste3{
	x: 10,
	y: false,
	z: "Teste".to_string()
	};
	return result;
}
```
Código 4:
```rust hl_lines="" linenums="1"
fn main(){
	struct Teste4 {
	x: i64,
	y: u32,
	z: bool
	}
	let u = Teste4{
	x: 110,
	y: 20,
	z: false	
	};
	let v = Teste4{
	y: 90,
	..u
	};
}
```
Código 5:
```rust hl_lines="8 10 12-16 19" linenums="1"
fn main(){
	struct Teste5 {
		x: i64,
		y: f64,
		z: String
	}
	/*let w = Teste5{
		mut x: 65,
		y: 90.5,
		mut z: "Essa struct não vai funcionar".to_string()
	}; */ // Inválido: os parâmetros x e z estão com mut, não exclusivamente o nome.
	let mut u = Teste5{
		x: 10,
		y: 10.8,
		z: "Essa struct vai funcionar".to_string()
	}; // Válido: não fere a estrutura da struct.
	/* let mut v = Teste5{
		x: 29,
		mut y: 65.1,
		z: "Essa struct vai quebrar também".to_string()
	}; */ //Inválido: o parâmetro y possui mut, não exclusivamente o nome.
	// Retorna warning de variável não usada (warning: unused variable)
}
```
## Links externos relacionados
[w3school structs](https://www.w3schools.com/rust/rust_structs.php)
## Links
- 👈 **Anterior:** [Hashmaps](Hashmap.md)
- ➡️ **Próximo:** [Enums](Enum.md)
