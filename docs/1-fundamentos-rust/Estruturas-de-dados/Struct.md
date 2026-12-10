---
status: Em andamento
criado: 2026-11-12
modificado: 2026-12-04
autor: ChickRicks
tipo:
  - aprendizado
---
# Struct

## Resumo
Para criar uma struct, usa a estrutura `struct NomeStruct {foo1: bar1,foo2: bar2,...}`, para criar uma instância com valores da struct usa `let foo = NomeStruct {foo1: bar1, foo2: bar2,...}`, ou com `mut` incluso para torná-lo mutável. Existe um tipo de struct que usa estrutura similar a tuple, na estrutura `struct NomeStruct(foo1,foo2)`.

## Conteúdo
- `struct` é um formato de dado que agrupa múltiplos tipos de dados nomeados, e, similar a `tuples`, podem guardar tipos variados de dados.
- Por questões de warnings, usa-se PascalCase para nomear estruturas.
- Para criar uma `struct`, além da palavra chave, também usa a estrutura `struct Foo{foo1: bar1,foo2: bar2,...}`, sendo `fooN` o nome da variável, e `barN` o [tipo da variável](../2-Variaveis-e-constantes.md) (veja código 1).
- Depois de criada, a struct pode ser chamada na estrutura `let foo = NomeStruct {foo1: bar1, foo2: bar2,...}`, sendo `fooN` o nome da variável, e `barN` o valor que vai receber, respeitando a regra da struct original (veja código 1).
- Assim como variáveis, para mudar valores da instância gerada por uma struct, a instância tem que conter `mut`, estando assim `let mut foo = NomeStruct {foo1: bar1, foo2: bar2,...}` (veja código 2).
- Para extrair os valores da struct que uma variável possui, usa-se a estrutura `variável.fooN`, assim retornando o valor que está em `fooN`(veja código 2).
- Funções podem retornar uma struct, usando a estrutura `fn function() -> NomeStruct` (veja código 3).
- Caso queira criar uma nova instância de uma mesma struct, e os valores foram criados anteriormente, tendo a mesma struct, pode se usar `..foo`, sendo `foo` a variável que possua a struct (veja código 4).
- Ao criar uma nova instância usando `..foo` dentro de uma nova struct, valores que passam o domínio vão passar o domínio para a nova struct. A struct continua acessível, apenas o valor transferido terá problemas. Veja quais transferem o domínio [em ownership](../9-Ownership.md).
- Existe um tipo de struct que usa uma estrutura similar a tuples, chamada tuple structs.
- Para montar uma tuple struct, usa-se a estrutura `struct nomeStruct(foo1,foo2,...)`, sendo `fooN` tipos de valor (veja código 5).
- Similar a tuples, tuple structs podem ser desmontadas em variáveis diferentes, porém tem que ser chamada com o nome da tuple struct além de usar o parênteses (veja código 5).

## Descoberta de testes
- Os valores de uma struct não podem ser individualmente mutáveis, sendo um erro sintático, apenas a variável que contém a struct pode ser mutável (veja código 6).
- Ao usar a estrutura `..foo` para copiar a struct, não tem forma de usar `.clone()` logo após para clonar os campos transferíveis sem usar um derive (`#[derive(Clone)]`)  (veja código 7).
- Sem nenhuma interferência de traits, o valor de uma struct não pode conter um valor base (veja código 8).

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
	// Retorna warning de variável não usada (warning: unused_variables)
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
	// Retorna warning de variável não usada (warning: unused_variables)
}
```
Código 3:
```rust hl_lines="7 9 15" linenums="1"
struct Teste3 {
	x: u32,
	y: bool,
	z: String
}
fn main(){
	let u = retorna_struct();
}
fn retorna_struct() -> Teste3{
	let result = Teste3{
		x: 10,
		y: false,
		z: "Teste".to_string()
	};
	return result;
}
```
Código 4:
```rust hl_lines="14" linenums="1"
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
```rust hl_lines="2-4" linenums="1"
fn main(){
	struct Teste5(u32,f64,bool);
	let x = Teste5(10, -32.98, false);
	let Teste5(y, z, w) = x;
}
```
Código 6:
```rust hl_lines="8 10 12-16 19" linenums="1"
fn main(){
	struct Teste6 {
		x: i64,
		y: f64,
		z: String
	}
	/*let w = Teste6{
		mut x: 65,
		y: 90.5,
		mut z: "Essa struct não vai funcionar".to_string()
	}; */ // Inválido: os parâmetros x e z estão com mut, não exclusivamente o nome.
	let mut u = Teste6{
		x: 10,
		y: 10.8,
		z: "Essa struct vai funcionar".to_string()
	}; // Válido: não fere a estrutura da struct.
	/* let mut v = Teste6{
		x: 29,
		mut y: 65.1,
		z: "Essa struct vai quebrar também".to_string()
	}; */ //Inválido: o parâmetro y possui mut, não exclusivamente o nome.
	// Retorna warning de variável não usada (warning: unused_variables)
}
```
Código 7:
```rust hl_lines="12-15 16-19" linenums="1"
fn main(){
	struct Teste7 {
		x: i64,
		y: bool,
		z: String
	}
	let w = Teste7 {
		x: -10,
		y: true,
		z: "Não vou copiar".to_string()
	};
	let u = Teste7 {
		z: "String para não copiar".to_string(),
		..w
	};
	// depois daqui, tanto w quanto u são usáveis (i64 e bool são copiáveis, u cria sua própria string)
	/*let v = Teste7 {
		y: false,
		..w.clone()
	};
	não funciona tentar clonar sem usar #[derive(Clone)]*/
}
```
Código 8:
```rust hl_lines="7-12" linenums="1"
fn main(){
	struct Teste8{
		x: i64,
		y: u32,
		z: bool
	}
	// Ao criar uma variável com a struct acima, nenhum valor é assumido.
	/*let w = Teste8{
		x: 10,
		y: 90,
	};
	Inválido: valor de z não declarado (não possui um valor). */
}
```
## Links externos relacionados
- [w3school structs](https://www.w3schools.com/rust/rust_structs.php)
- [Rust book Cap 5](https://doc.rust-lang.org/stable/book/ch05-01-defining-structs.html)
## Links
- 👈 **Anterior:** [Hashmaps](Hashmap.md)
- ➡️ **Próximo:** [Enums](Enum.md)
